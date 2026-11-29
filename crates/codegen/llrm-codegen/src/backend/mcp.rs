//! LLVM's `MachineCopyPropagation` over one block, generic over the
//! instructions a target gives it ([`Block`]).
//!
//! # How it works
//! Each block is walked twice and alone, backward then forward, with a
//! tracker keyed by register units (a set of units is a [`Mask`]). The tracker
//! knows, per unit, the copy that last defined it, whether that copy is still
//! available (neither side written since), the units it defines, and the
//! instructions that read a copy's source (`src_users`).
//!
//! Forward (`forwardCopyPropagateBlock`): a copy that repeats an available one
//! (`ax = bx ... bx = ax` too) is dropped; a read of a copy's destination
//! reads its source instead; a copy whose destination is read by nothing
//! before the block ends and is not live out is dead and erased.
//! Backward (`backwardCopyPropagateBlock`): a copy whose source dies there
//! (`Y = op ...; Z = Y`) moves into the producer: the producer writes Z, and
//! the reads of Y between them read Z.
//!
//! A target answers what each instruction reads and writes, which operands
//! name which register, and whether a renamed instruction is still one; the
//! walks are the same for every target.
//!
//! # Example
//! ```text
//!   forward:  mov x9, x0; ldrb w8, [x9]   ==>  ldrb w8, [x0]   (x9 read by nothing else)
//!   backward: add x9, x1, x2; mov x0, x9  ==>  add x0, x1, x2  (x9 dies at the copy)
//! ```
//!
//! # See also
//! LLVM [`MachineCopyPropagation`]
//! (https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineCopyPropagation.cpp)

/// A set of register units.
pub type Mask = u128;

thread_local! {
    static STEPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many units this thread's tracker has visited, for the slope test.
pub fn steps() -> usize {
    STEPS.with(std::cell::Cell::get)
}

/// The units of a mask, lowest first.
pub fn units_of(mut mask: Mask) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        (mask != 0).then(|| {
            STEPS.with(|steps| steps.set(steps.get() + 1));
            let unit = mask.trailing_zeros() as usize;
            mask &= mask - 1;
            unit
        })
    })
}

/// A register-to-register copy, as unit pairs.
#[derive(Clone, Debug)]
pub struct Copy {
    /// `(destination unit, source unit)` per unit.
    pub pairs: Vec<(usize, usize)>,
    pub dst: Mask,
    pub src: Mask,
    /// Only ever dropped as a repeat: nothing is forwarded from it, it is
    /// never dead and never moved backward.
    pub repeat_only: bool,
}

impl Copy {
    /// The copy of `dst` from `src`, unit by unit.
    pub fn new(
        pairs: Vec<(usize, usize)>,
        repeat_only: bool,
    ) -> Self {
        let (dst, src) = pairs.iter().fold((0 as Mask, 0 as Mask), |(dst, src), (d, s)| (dst | 1 << d, src | 1 << s));
        Self { pairs, dst, src, repeat_only }
    }

    fn source_of(
        &self,
        unit: usize,
    ) -> Option<usize> {
        self.pairs.iter().find(|(dst, _)| *dst == unit).map(|(_, src)| *src)
    }

    /// `other` moves every unit this one does.
    pub fn repeats(
        &self,
        other: &Copy,
    ) -> bool {
        other.pairs.iter().all(|pair| self.pairs.contains(pair))
    }
}

/// How an operand uses its register.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Read,
    Write,
    /// Read and written in place (a tied operand): never renamed.
    Tied,
}

/// A register operand of an instruction.
#[derive(Clone, Copy, Debug)]
pub struct Operand<P, R> {
    pub place: P,
    pub reg: R,
    pub kind: Kind,
}

/// Which side of an instruction a rename moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Read,
    Write,
    /// Every operand of the register, read or written.
    Both,
}

/// One block of a target's instructions, as the walks see it.
pub trait Block {
    type Reg: std::marker::Copy + Eq;
    type Place: std::marker::Copy + Eq;
    /// An instruction being rewritten.
    type Insn: Clone;
    /// What is live at a point.
    type Live: Clone;

    /// `R = op R; D = R` with `D = R` available before the op folds into the
    /// op working on `D` (not LLVM's; a two-address target's).
    const FOLD_TIED: bool = false;

    fn len(&self) -> usize;
    fn copy_of(
        &self,
        at: usize,
    ) -> Option<Copy>;
    /// The units `at` reads and writes; None where its effect is unknown.
    fn masks(
        &self,
        at: usize,
    ) -> Option<(Mask, Mask)>;
    /// `at` is never rewritten.
    fn opaque(
        &self,
        at: usize,
    ) -> bool;
    /// `at` for rewriting; None when its operands are not known.
    fn insn(
        &self,
        at: usize,
    ) -> Option<Self::Insn>;
    fn operands(
        &self,
        insn: &Self::Insn,
    ) -> Vec<Operand<Self::Place, Self::Reg>>;
    /// The units of `reg`; None when they are not all tracked.
    fn units(
        &self,
        reg: Self::Reg,
    ) -> Option<Mask>;
    /// The register that holds exactly `mask`.
    fn register_for(
        &self,
        mask: Mask,
    ) -> Option<Self::Reg>;
    /// `insn` with `from` at `places` named `to`, when it is still an
    /// instruction and its effects are the old ones with `from` swapped for
    /// `to` on `side`. `places[0]` is the operand that asked.
    fn renamed(
        &self,
        insn: &Self::Insn,
        places: &[Self::Place],
        from: Self::Reg,
        to: Self::Reg,
        side: Side,
    ) -> Option<Self::Insn>;
    /// `insn` now reads the source of the copy at `copy` where it read its
    /// destination.
    fn forwarded(
        &self,
        _insn: &mut Self::Insn,
        _copy: usize,
    ) {
    }
    fn put(
        &mut self,
        at: usize,
        insn: Self::Insn,
    );
    fn erase(
        &mut self,
        at: usize,
    );
    /// What is live before `at`, given what is live after it.
    fn live_before(
        &self,
        at: usize,
        live: &Self::Live,
    ) -> Self::Live;
    /// Whether any unit of `mask` is live.
    fn live_has(
        &self,
        live: &Self::Live,
        mask: Mask,
    ) -> bool;
    /// The units that are live.
    fn live_units(
        &self,
        live: &Self::Live,
    ) -> Mask;
    /// `live` with the units `from` dead and `to` live.
    fn live_moved(
        &self,
        live: &Self::Live,
        from: Mask,
        to: Mask,
    ) -> Self::Live;
}

/// What the tracker knows about one unit (LLVM's `CopyInfo`).
#[derive(Clone, Debug, Default)]
struct Info {
    /// The copy that defined the unit.
    copy: Option<usize>,
    /// The last copy that read the unit as its source.
    last_use_in_copy: Option<usize>,
    /// Instructions that read this unit as a copy's source (backward only).
    src_users: Vec<usize>,
    /// The units the copies from this one defined.
    defs: Mask,
    avail: bool,
}

/// The units a tracker has room for.
const UNITS: usize = 128;

/// LLVM's `CopyTracker`: a copy's index is its place in the block.
struct Tracker {
    units: Vec<Option<Info>>,
    any: bool,
}

impl Tracker {
    fn new() -> Self {
        Self { units: vec![None; UNITS], any: false }
    }

    fn clear(&mut self) {
        if self.any {
            self.units.iter_mut().for_each(|unit| *unit = None);
            self.any = false;
        }
    }

    /// `markRegsUnavailable`.
    fn mark_unavailable(
        &mut self,
        mask: Mask,
    ) {
        for unit in units_of(mask) {
            if let Some(info) = &mut self.units[unit] {
                info.avail = false;
            }
        }
    }

    /// `invalidateRegister`: the register and what the copies naming it
    /// defined.
    fn invalidate(
        &mut self,
        mask: Mask,
        copies: &[Option<Copy>],
    ) {
        if !self.any {
            return;
        }
        let mut doomed = 0 as Mask;
        for unit in units_of(mask) {
            if let Some(info) = &self.units[unit] {
                for copy in [info.copy, info.last_use_in_copy].into_iter().flatten() {
                    let rec = copies[copy].as_ref().expect("a tracked copy is a copy");
                    doomed |= rec.dst | rec.src;
                }
            }
        }
        for unit in units_of(doomed) {
            self.units[unit] = None;
        }
    }

    /// `clobberRegUnit`.
    fn clobber_unit(
        &mut self,
        unit: usize,
        copies: &[Option<Copy>],
    ) {
        let Some(info) = &self.units[unit] else {
            return;
        };
        // Clobbering a source: what it defined is no longer a copy of it.
        let (defs, copy) = (info.defs, info.copy);
        self.mark_unavailable(defs);
        if let Some(copy) = copy {
            let rec = copies[copy].as_ref().expect("a tracked copy is a copy");
            self.mark_unavailable(rec.dst);
            for source in units_of(rec.src) {
                if let Some(entry) = &mut self.units[source] {
                    if entry.last_use_in_copy.is_some() && entry.defs & rec.dst != 0 {
                        entry.defs &= !rec.dst;
                        if entry.defs == 0 && entry.copy.is_none() {
                            self.units[source] = None;
                        }
                    }
                }
            }
        }
        self.units[unit] = None;
    }

    fn clobber(
        &mut self,
        mask: Mask,
        copies: &[Option<Copy>],
    ) {
        if !self.any {
            return;
        }
        for unit in units_of(mask) {
            self.clobber_unit(unit, copies);
        }
    }

    /// `trackCopy`.
    fn track(
        &mut self,
        at: usize,
        copy: &Copy,
    ) {
        self.any = true;
        for unit in units_of(copy.dst) {
            self.units[unit] = Some(Info { copy: Some(at), avail: true, ..Info::default() });
        }
        for unit in units_of(copy.src) {
            let info = self.units[unit].get_or_insert_with(Info::default);
            info.defs |= copy.dst;
            info.last_use_in_copy = Some(at);
        }
    }

    /// `findCopyForUnit`.
    fn copy_for(
        &self,
        unit: usize,
        must_be_available: bool,
    ) -> Option<usize> {
        let info = self.units[unit].as_ref()?;
        if must_be_available && !info.avail {
            return None;
        }
        info.copy
    }

    /// `findCopyDefViaUnit`: the copy that defined the one register this unit
    /// was copied to.
    fn copy_def_via(
        &self,
        unit: usize,
        copies: &[Option<Copy>],
    ) -> Option<usize> {
        let info = self.units[unit].as_ref()?;
        if info.defs == 0 {
            return None;
        }
        let copy = self.copy_for(info.defs.trailing_zeros() as usize, true)?;
        (copies[copy].as_ref()?.dst == info.defs).then_some(copy)
    }

    /// `findAvailCopy`: the available copy whose destination holds the
    /// register.
    fn avail_copy(
        &self,
        mask: Mask,
        copies: &[Option<Copy>],
    ) -> Option<usize> {
        if !self.any {
            return None;
        }
        let copy = self.copy_for(mask.trailing_zeros() as usize, true)?;
        (mask & !copies[copy].as_ref()?.dst == 0).then_some(copy)
    }

    /// `findAvailBackwardCopy`: the copy whose source is the register.
    fn avail_backward_copy(
        &self,
        mask: Mask,
        copies: &[Option<Copy>],
    ) -> Option<usize> {
        if !self.any {
            return None;
        }
        let copy = self.copy_def_via(mask.trailing_zeros() as usize, copies)?;
        (mask & !copies[copy].as_ref()?.src == 0).then_some(copy)
    }

    /// `trackSrcUsers`.
    fn track_src_users(
        &mut self,
        mask: Mask,
        user: usize,
        copies: &[Option<Copy>],
    ) -> bool {
        let unit = mask.trailing_zeros() as usize;
        let Some(copy) = self.copy_def_via(unit, copies) else {
            return false;
        };
        if copies[copy].as_ref().is_none_or(|rec| rec.src != mask) {
            return false;
        }
        self.units[unit]
            .as_mut()
            .is_some_and(
                |info| {
                    info.src_users.push(user);
                    true
                },
            )
    }

    fn src_users(
        &self,
        mask: Mask,
    ) -> Vec<usize> {
        self.units[mask.trailing_zeros() as usize].as_ref().map_or_else(Vec::new, |info| info.src_users.clone())
    }
}

/// The walks of one block.
struct Walk<'a, B: Block> {
    body: &'a mut B,
    /// Per instruction, the units it reads and writes.
    masks: Vec<Option<(Mask, Mask)>>,
    copies: Vec<Option<Copy>>,
    tracker: Tracker,
    /// Candidates for removal: a copy's place, while nothing has read it.
    maybe_dead: Vec<usize>,
    dead: Vec<bool>,
    changed: bool,
    /// Per unit, the last instruction that wrote it and the last that read it
    /// (`usize::MAX` for one that did either to everything).
    writer: Vec<Option<usize>>,
    reader: Vec<Option<usize>>,
    /// Per instruction, the available copy `D = R` it found when it wrote `R`
    /// and read it (a two-address producer).
    twin: Vec<Option<usize>>,
}

/// Runs both walks over `body`, whose copies are `copies` (each instruction's
/// [`Block::copy_of`]), with `live_out` live after its last instruction.
/// Returns whether anything changed.
pub fn propagate<B: Block>(
    body: &mut B,
    copies: Vec<Option<Copy>>,
    live_out: B::Live,
) -> bool {
    let masks = (0..body.len()).map(|at| body.masks(at)).collect();
    let count = body.len();
    let mut walk = Walk {
        body,
        masks,
        copies,
        tracker: Tracker::new(),
        maybe_dead: Vec::new(),
        dead: vec![false; count],
        changed: false,
        writer: vec![None; UNITS],
        reader: vec![None; UNITS],
        twin: vec![None; count],
    };
    walk.backward(live_out.clone());
    walk.forward(&live_out);
    walk.changed
}

impl<B: Block> Walk<'_, B> {
    /// `at` replaced by `insn`, its masks and copy worked out again.
    fn put(
        &mut self,
        at: usize,
        insn: B::Insn,
    ) {
        self.body.put(at, insn);
        self.masks[at] = self.body.masks(at);
        self.copies[at] = self.body.copy_of(at);
        self.changed = true;
    }

    /// `at` erased.
    fn remove(
        &mut self,
        at: usize,
    ) {
        self.body.erase(at);
        self.masks[at] = self.body.masks(at);
        self.copies[at] = None;
        self.dead[at] = false;
        self.changed = true;
    }

    /// `readRegister`: a copy whose destination is read is not dead.
    fn read(
        &mut self,
        mask: Mask,
    ) {
        for unit in units_of(mask) {
            if let Some(copy) = self.tracker.copy_for(unit, false) {
                self.dead[copy] = false;
            }
        }
    }

    /// `eraseIfRedundant`: `at` copies what an available copy already did.
    fn erase_if_redundant(
        &mut self,
        at: usize,
        reversed: bool,
    ) -> bool {
        let copy = self.copies[at].clone().expect("a copy");
        let (look, pairs): (Mask, Vec<(usize, usize)>) = if reversed {
            (copy.src, copy.pairs.iter().map(|(dst, src)| (*src, *dst)).collect())
        } else {
            (copy.dst, copy.pairs.clone())
        };
        let Some(previous) = self.tracker.avail_copy(look, &self.copies) else {
            return false;
        };
        let wanted = Copy { pairs, dst: 0, src: 0, repeat_only: false };
        if !self.copies[previous].as_ref().is_some_and(|prior| prior.repeats(&wanted)) {
            return false;
        }
        self.remove(at);
        true
    }

    /// `forwardUses`: reads of a copy's destination read its source.
    fn forward_uses(
        &mut self,
        at: usize,
    ) {
        if !self.tracker.any || self.body.opaque(at) {
            return;
        }
        let Some(original) = self.body.insn(at) else {
            return;
        };
        let operands = self.body.operands(&original);
        let mut current = original;
        let mut touched = false;
        let mut done: Vec<B::Reg> = Vec::new();
        for operand in &operands {
            if operand.kind != Kind::Read || done.contains(&operand.reg) {
                continue;
            }
            let Some(mask) = self.body.units(operand.reg) else {
                continue;
            };
            let Some(copy) = self.tracker.avail_copy(mask, &self.copies) else {
                continue;
            };
            let rec = self.copies[copy].as_ref().expect("a tracked copy");
            if rec.repeat_only {
                continue;
            }
            let mut sources = 0 as Mask;
            for unit in units_of(mask) {
                let Some(source) = rec.source_of(unit) else {
                    sources = 0;
                    break;
                };
                sources |= 1 << source;
            }
            let Some(candidate) = (sources != 0).then(|| self.body.register_for(sources)).flatten() else {
                continue;
            };
            if candidate == operand.reg {
                continue;
            }
            // Every read of the register moves together: `test bx, bx` renamed
            // in one operand is another instruction.
            if operands.iter().any(|other| other.reg == operand.reg && other.kind == Kind::Tied) {
                continue;
            }
            let places: Vec<B::Place> = std::iter::once(operand.place)
                .chain(
                    operands
                        .iter()
                        .filter(|other| other.place != operand.place && other.reg == operand.reg)
                        .filter(|other| other.kind == Kind::Read)
                        .map(|other| other.place),
                )
                .collect();
            if let Some(mut next) = self.body.renamed(&current, &places, operand.reg, candidate, Side::Read) {
                // The copy dies once nothing reads it.
                self.body.forwarded(&mut next, copy);
                current = next;
                touched = true;
                done.push(operand.reg);
            }
        }
        if touched {
            self.put(at, current);
        }
    }

    /// `forwardCopyPropagateBlock`.
    fn forward(
        &mut self,
        live_out: &B::Live,
    ) {
        let live_after = if B::FOLD_TIED { self.live_after(live_out) } else { Vec::new() };
        for at in 0..self.body.len() {
            if self.copies[at].is_some() && (self.erase_if_redundant(at, false) || self.erase_if_redundant(at, true)) {
                continue;
            }
            if B::FOLD_TIED
                && self.copies[at].as_ref().is_some_and(|copy| !copy.repeat_only)
                && self.fold_tied(at, &live_after[at])
            {
                continue;
            }
            self.forward_uses(at);
            if self.copies[at].as_ref().is_some_and(|copy| !copy.repeat_only) {
                self.maybe_dead.push(at);
                self.dead[at] = true;
            }
            match self.masks[at] {
                // Unknown: it may read any register and write any.
                None => {
                    // A copy whose destination still holds it is read. One
                    // already overwritten is dead: the value it made is gone.
                    for copy in std::mem::take(&mut self.maybe_dead) {
                        if self.holds(copy) {
                            self.dead[copy] = false;
                        } else {
                            self.maybe_dead.push(copy);
                        }
                    }
                    self.tracker.clear();
                    self.writer.iter_mut().for_each(|one| *one = Some(usize::MAX));
                    self.reader.iter_mut().for_each(|one| *one = Some(usize::MAX));
                }
                Some((reads, writes)) => {
                    if B::FOLD_TIED {
                        self.note_tied(at, reads);
                    }
                    for unit in units_of(reads) {
                        self.reader[unit] = Some(at);
                    }
                    for unit in units_of(writes) {
                        self.writer[unit] = Some(at);
                    }
                    self.read(reads);
                    self.tracker.clobber(writes, &self.copies);
                    if let Some(copy) = self.copies[at].clone() {
                        self.tracker.track(at, &copy);
                    }
                }
            }
        }
        // `readSuccessorLiveIns`: a copy whose destination is live out is not
        // dead. The tracker holds the copies that still define their units.
        for unit in units_of(self.body.live_units(live_out)) {
            if let Some(copy) = self.tracker.copy_for(unit, false) {
                self.dead[copy] = false;
            }
        }
        for copy in std::mem::take(&mut self.maybe_dead) {
            if self.dead[copy] {
                self.remove(copy);
            }
        }
        self.tracker.clear();
    }

    /// Whether the tracker still has `copy` defining one of its destination
    /// units (nothing has overwritten them all since).
    fn holds(
        &self,
        copy: usize,
    ) -> bool {
        let Some(rec) = &self.copies[copy] else {
            return false;
        };
        units_of(rec.dst).any(|unit| self.tracker.copy_for(unit, false) == Some(copy))
    }

    /// What is live after each instruction, given what is live out.
    fn live_after(
        &self,
        live_out: &B::Live,
    ) -> Vec<B::Live> {
        let mut live = live_out.clone();
        let mut out = vec![live.clone(); self.body.len()];
        for at in (0..self.body.len()).rev() {
            out[at] = live.clone();
            live = self.body.live_before(at, &live);
        }
        out
    }

    /// A two-address producer of `R` while a copy `D = R` is available: `D`
    /// holds `R`'s value, so the producer could work on `D` instead.
    fn note_tied(
        &mut self,
        at: usize,
        reads: Mask,
    ) {
        if !self.tracker.any {
            return;
        }
        let Some(insn) = self.body.insn(at) else {
            return;
        };
        for operand in self.body.operands(&insn) {
            if operand.kind != Kind::Write {
                continue;
            }
            let Some(mask) = self.body.units(operand.reg) else { continue };
            if mask & reads == 0 {
                continue;
            }
            if let Some(copy) = self.tracker.copy_def_via(mask.trailing_zeros() as usize, &self.copies) {
                if self.copies[copy].as_ref().is_some_and(|rec| rec.src == mask) {
                    self.twin[at] = Some(copy);
                    return;
                }
            }
        }
    }

    /// `R = op R; D = R` where `D = R` held before the op and `R` dies at the
    /// second copy: the op works on `D` and the copy goes. (`propagateDefs`
    /// declines a tied definition; the copy before it is what lets this one.)
    fn fold_tied(
        &mut self,
        k: usize,
        live_after: &B::Live,
    ) -> bool {
        let copy = self.copies[k].clone().expect("a copy");
        let Some(&Some(j)) = self.writer.get(copy.src.trailing_zeros() as usize) else {
            return false;
        };
        if j == usize::MAX
            || units_of(copy.src).any(|unit| self.writer[unit] != Some(j))
            || self.reader.iter().enumerate().any(|(unit, reader)| {
                // Nothing reads the source after the op but this copy, and
                // nothing reads the destination between the op and the copy.
                let after = reader.is_some_and(|reader| reader > j);
                (copy.src >> unit & 1 == 1 || copy.dst >> unit & 1 == 1) && after
            })
        {
            return false;
        }
        let Some(prior) = self.twin[j] else {
            return false;
        };
        let held = self.copies[prior].as_ref().is_some_and(|rec| rec.repeats(&copy) && copy.repeats(rec));
        if !held || units_of(copy.dst).any(|unit| self.writer[unit] != Some(prior)) {
            return false;
        }
        if self.body.live_has(live_after, copy.src) {
            return false;
        }
        let (Some(from), Some(to)) = (self.body.register_for(copy.src), self.body.register_for(copy.dst)) else {
            return false;
        };
        if self.body.opaque(j) {
            return false;
        }
        let Some(insn) = self.body.insn(j) else {
            return false;
        };
        let places: Vec<B::Place> =
            self.body.operands(&insn).into_iter().filter(|operand| operand.reg == from).map(|one| one.place).collect();
        let Some(proposed) = self.body.renamed(&insn, &places, from, to, Side::Both) else {
            return false;
        };
        // The destination is read by the op now, so its earlier copy is not
        // dead.
        self.read(copy.dst);
        self.put(j, proposed);
        self.remove(k);
        self.tracker.clobber(copy.dst, &self.copies);
        for unit in units_of(copy.dst) {
            self.writer[unit] = Some(j);
        }
        for unit in units_of(copy.src) {
            self.writer[unit] = Some(usize::MAX);
        }
        true
    }

    /// `propagateDefs`: the producer of a copy's source writes the destination.
    fn propagate_defs(
        &mut self,
        at: usize,
    ) -> Option<Copy> {
        if !self.tracker.any || self.body.opaque(at) {
            return None;
        }
        let insn = self.body.insn(at)?;
        let reads = self.masks[at].map_or(0, |(reads, _)| reads);
        for operand in self.body.operands(&insn) {
            if operand.kind != Kind::Write {
                continue;
            }
            let Some(mask) = self.body.units(operand.reg) else {
                continue;
            };
            // A tied definition is read too.
            if mask & reads != 0 {
                continue;
            }
            let Some(copy) = self.tracker.avail_backward_copy(mask, &self.copies) else {
                continue;
            };
            let rec = self.copies[copy].clone().expect("a tracked copy");
            if rec.src != mask {
                continue;
            }
            let Some(destination) = self.body.register_for(rec.dst) else {
                continue;
            };
            let Some(proposed) = self.body.renamed(&insn, &[operand.place], operand.reg, destination, Side::Write)
            else {
                continue;
            };
            // `canUpdateSrcUsers`: every reader of the source can read the
            // destination.
            let mut updated = Vec::new();
            let mut fits = true;
            for user in self.tracker.src_users(mask) {
                let Some(original) = self.body.insn(user) else {
                    fits = false;
                    break;
                };
                let mut current = original.clone();
                for used in self.body.operands(&original) {
                    if used.kind == Kind::Write || used.reg != operand.reg {
                        continue;
                    }
                    let next = (used.kind == Kind::Read)
                        .then(|| self.body.renamed(&current, &[used.place], operand.reg, destination, Side::Read))
                        .flatten();
                    let Some(next) = next else {
                        fits = false;
                        break;
                    };
                    current = next;
                }
                if !fits {
                    break;
                }
                updated.push((user, current));
            }
            if !fits {
                continue;
            }
            for (user, replaced) in updated {
                self.put(user, replaced);
            }
            self.put(at, proposed);
            self.dead[copy] = true;
            self.maybe_dead.push(copy);
            return Some(rec);
        }
        None
    }

    /// `backwardCopyPropagateBlock`. `live` is what is live after the last
    /// instruction.
    fn backward(
        &mut self,
        mut live: B::Live,
    ) {
        for at in (0..self.body.len()).rev() {
            if let Some(copy) = self.copies[at].clone().filter(|copy| !copy.repeat_only) {
                // `isBackwardPropagatableCopy`: its source dies here.
                if !self.body.live_has(&live, copy.src) {
                    self.tracker.invalidate(copy.src, &self.copies);
                    self.tracker.invalidate(copy.dst, &self.copies);
                    self.tracker.track(at, &copy);
                    live = self.body.live_before(at, &live);
                    continue;
                }
            }
            if let Some(copy) = self.propagate_defs(at) {
                // The destination is live from here, where the source was.
                live = self.body.live_moved(&live, copy.src, copy.dst);
            }
            match (self.body.insn(at), self.masks[at]) {
                (Some(insn), Some((reads, writes))) => {
                    let (mut seen_reads, mut seen_writes) = (0 as Mask, 0 as Mask);
                    for operand in self.body.operands(&insn) {
                        let Some(mask) = self.body.units(operand.reg) else {
                            continue;
                        };
                        if operand.kind == Kind::Read {
                            seen_reads |= mask;
                            if !self.tracker.track_src_users(mask, at, &self.copies) {
                                self.tracker.invalidate(mask, &self.copies);
                            }
                        } else {
                            seen_writes |= mask;
                            seen_reads |= if operand.kind == Kind::Tied { mask } else { 0 };
                            self.tracker.invalidate(mask, &self.copies);
                        }
                    }
                    // What the instruction does that no operand says.
                    self.tracker.invalidate((reads & !seen_reads) | (writes & !seen_writes), &self.copies);
                }
                _ => self.tracker.clear(),
            }
            live = self.body.live_before(at, &live);
        }
        for copy in std::mem::take(&mut self.maybe_dead) {
            if self.dead[copy] {
                self.remove(copy);
            }
        }
        self.tracker.clear();
    }
}
