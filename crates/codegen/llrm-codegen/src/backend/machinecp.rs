//! Forward and backward copy propagation inside a block, and dead-copy
//! removal: LLVM's `MachineCopyPropagation` ([`crate::backend::mcp`]) over the
//! shared LIR.
//!
//! # How it works
//! Registers are chosen. Each block is walked twice and alone, backward then
//! forward, by [`crate::backend::mcp`], with units the byte lanes of the
//! general registers (87 of them with the segment registers, LLVM's register
//! units: a root's four bytes and, for a 64-bit view, the upper half as one
//! lane).
//!
//! Forward (`forwardCopyPropagateBlock`): a copy that repeats an available one
//! (`ax = bx ... bx = ax` too) is dropped; a read of a copy's destination
//! reads its source instead; a copy whose destination is read by nothing
//! before the block ends and is not live out is dead and removed.
//! Backward (`backwardCopyPropagateBlock`): a copy whose source dies there
//! (`Y = op ...; Z = Y`) moves into the producer: the producer writes Z, and
//! the reads of Y between them read Z.
//!
//! ```text
//!   mov bx, ax                 mov bx, ax      <- dead when bx is not read
//!   add cx, bx          =>     add cx, ax         again and is not live out
//!   mov bx, ax                 (dropped)       <- bx == ax already
//! ```
//!
//! A removed copy becomes an anchor (`lir::anchor`), as in `machinedce`. A
//! rewrite is kept only when the new spelling still selects and the decoded
//! effects are the old ones with the renamed lanes replaced.
//!
//! DEVIATE 1: LLVM asks a machine operand whether it is `renamable` and
//! whether `getRegClassConstraint` admits the new register; llrm has neither
//! flag, so the check is `select::priced_in` plus the effects test above.
//! Exit: none needed; the flags exist only because LLVM's operands carry
//! constraints llrm's instructions state in their semantics.
//!
//! DEVIATE 2: an instruction with unknown effects, or a contract of requires,
//! delivers, clobbers, a spread or a group, is never rewritten and ends every
//! tracked copy (LLVM sees a regmask and the operands themselves).
//!
//! # Example
//! No honest example: it runs inside the peephole phase, whose dump mixes it
//! with every other rewrite. The tests build the bodies.
//!
//! # Runs
//! In the peephole phase, where `copyprop` ran (it and `regthrash`'s rename
//! are gone from the pipeline). Skipped when the body holds no register copy
//! (`needs::COPY`); again after the zero-extension rewrite on targets that
//! have one.
//!
//! # See also
//! LLVM [`MachineCopyPropagation`]
//! (https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineCopyPropagation.cpp);
//! [`crate::backend`]

use std::sync::Arc;

use llrm_lir::registers::{RegId, Regs};

use crate::backend::lanes::Lanes;
use crate::backend::liveness::{self, Effect};
use crate::backend::mcp::{self, Copy, Kind, Mask, Operand, Side, units_of};
use crate::backend::peephole::{_lanes, _register_effects_of_what, Lane, is_frame_base};
use crate::backend::select;
use crate::model::ir::{self, Loc, Operation, Reg, Semantics};
use crate::model::lir::{self, Block, Insn, LirBody};
use crate::support::hash::IndexMap;

/// The lanes of the general registers (the fifteen roots, each of four bytes
/// and the upper half a 64-bit view adds as one lane: `lanes::UPPER`), then of
/// the six segment registers. A segment register is tracked as the source of a
/// copy, never as its destination: a string instruction reads `es`, which its
/// effect does not say, so a dead-looking `mov es, bx` must stay.
const UNITS: usize = 87;

/// The units of the general registers.
const GENERAL: usize = 75;

/// The lanes of a root: its four bytes and the upper half.
const ROOT_LANES: usize = 5;

/// The lanes a register of `width` bytes holds: one for each of the first four
/// bytes, and the one the rest share.
fn lanes_of_width(width: u32) -> usize {
    if width > 4 { ROOT_LANES } else { width as usize }
}

thread_local! {
    static WALKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

thread_local! {
    static RUNS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

thread_local! {
    static MASKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

thread_local! {
    static COPY_OFS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many instructions this thread has been asked the copy of, for a test
/// that a walked block's are asked once.
pub fn copy_ofs() -> usize {
    COPY_OFS.with(std::cell::Cell::get)
}

thread_local! {
    static REGISTER_MASKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times this thread has worked out an instruction's read and write
/// masks, for a test that a walk does it once for each instruction.
pub fn masks_made() -> usize {
    MASKS.with(std::cell::Cell::get)
}

/// How many times this thread has worked out a register's units, for a test
/// that a body does it once for each register.
pub fn register_masks_made() -> usize {
    REGISTER_MASKS.with(std::cell::Cell::get)
}

/// How many times this thread has run copy propagation, for a test that a body
/// with no copy is not given to it.
pub fn runs() -> usize {
    RUNS.with(std::cell::Cell::get)
}

/// How many blocks this thread has walked, for a test that a block with no copy
/// is not.
pub fn walks() -> usize {
    WALKS.with(std::cell::Cell::get)
}

pub use crate::backend::mcp::steps;

/// Where a register sits in an instruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Source(usize),
    Dest(usize),
    /// An address register of source or destination `index`: base or index.
    Address {
        dest: bool,
        index: usize,
        through: bool,
    },
}

/// The tables of one body: lanes to units and back, and the register that
/// holds a set of lanes.
struct Machine {
    regs: Regs,
    bits: u32,
    places: Vec<[u8; ROOT_LANES]>,
    lanes: Vec<Lane>,
    register_for: IndexMap<Vec<Lane>, RegId>,
    /// Every lane: what an instruction of unknown effect may read.
    universe: Lanes,
    /// `register_mask` of each register asked, by index.
    register_masks: std::cell::RefCell<Vec<Option<Option<Mask>>>>,
    /// The unit of each lane bit (`u8::MAX` for one that is no general lane).
    bit_units: [u8; 128],
}

impl Machine {
    fn new(body: &LirBody) -> Self {
        let regs = body.regs();
        // The target's segment registers, in the register file's order.
        let segments: Vec<RegId> = RegId::values().filter(|one| regs.is_segment(*one)).collect();
        let lanes: Vec<Lane> = if crate::backend::lanes::is_x86(regs) {
            // The long-mode roots are units in every body so a segment register
            // keeps its unit; a body without them never names these lanes.
            let roots = llrm_x86::registers::ROOTS.into_iter().chain(llrm_x86::registers::ROOTS64);
            let lanes: Vec<Lane> = roots
                .flat_map(|one| (0..ROOT_LANES as u32).map(move |byte| (one, byte)))
                .chain(segments.iter().copied().flat_map(|one| _lanes(regs, one)))
                .collect();
            assert_eq!(lanes.len(), UNITS, "the general registers' byte lanes");
            lanes
        } else {
            // Another file: the lanes its table gives each general root, in
            // the file's order (arm64: one per `x` register).
            let roots = regs.entries().filter(|(id, one)| one.root == *id).map(|(id, _)| id);
            let lanes: Vec<Lane> = roots
                .flat_map(|one| _lanes(regs, one))
                .chain(segments.iter().copied().flat_map(|one| _lanes(regs, one)))
                .collect();
            assert!(lanes.len() <= UNITS, "{} lanes of a register file are more than the {UNITS} units", lanes.len());
            lanes
        };
        let mut places = vec![[u8::MAX; ROOT_LANES]; 512];
        for (unit, (register, byte)) in lanes.iter().enumerate() {
            places[register.index()][*byte as usize] = unit as u8;
        }
        let mut register_for = IndexMap::default();
        // `integer_registers` leaves out the target's widest integer registers
        // when they are wider than the ones it lists: name them too, or no copy
        // of one is ever forwarded.
        let listed = regs.integer_registers();
        let narrow = listed.iter().filter_map(|&register| regs.get(register)).map(|one| one.bits).max().unwrap_or(0);
        let wide: Vec<RegId> = regs
            .entries()
            .filter(|(_, one)| one.classes & llrm_lir::registers::class::INT != 0 && one.bits > narrow)
            .map(|(register, _)| register)
            .collect();
        for &register in listed.iter().chain(&wide).chain(&segments) {
            let held: Vec<Lane> = _lanes(regs, register).into_iter().collect();
            if !held.is_empty() && !regs.is_stack(register) {
                register_for.insert(held, register);
            }
        }
        let mut bit_units = [u8::MAX; 128];
        for (bit, slot) in bit_units.iter_mut().enumerate().take(Lanes::count()) {
            *slot = Lanes::from_mask(1 << bit)
                .iter()
                .next()
                .and_then(|lane| places.get(lane.0.index())?.get(lane.1 as usize).copied())
                .unwrap_or(u8::MAX);
        }
        Self {
            regs,
            bits: body.bits,
            bit_units,
            places,
            lanes,
            register_for,
            universe: liveness::_universe(regs),
            register_masks: std::cell::RefCell::new(vec![None; 512]),
        }
    }

    fn unit(
        &self,
        lane: &Lane,
    ) -> Option<usize> {
        let place = *self.places.get(lane.0.index())?.get(lane.1 as usize)?;
        (place != u8::MAX).then_some(place as usize)
    }

    /// What `one` writes, or writes if it runs: a repeated string store's
    /// pointers are written only when the count is not zero, which ends a
    /// copy of them as a write does.
    fn written(
        &self,
        one: &Insn,
        effect: &crate::backend::liveness::Effect,
    ) -> Mask {
        MASKS.with(|made| made.set(made.get() + 1));
        let maybe = crate::backend::peephole::_register_effects(self.regs, self.bits, one, true, false)
            .map_or(0, |(_, writes)| self.mask(&writes));
        self.mask(&effect.writes) | maybe
    }

    /// The units `one` reads and writes, None where its effect is unknown.
    fn masks_of(
        &self,
        one: &Insn,
        effect: &Option<crate::backend::liveness::Effect>,
    ) -> Option<(Mask, Mask)> {
        let effect = effect.as_ref()?;
        Some((self.mask(&effect.all_reads()), self.written(one, effect)))
    }

    /// The general-register units among `lanes`.
    fn mask(
        &self,
        lanes: &Lanes,
    ) -> Mask {
        let mut bits = lanes.mask();
        let mut mask = 0;
        while bits != 0 {
            let unit = self.bit_units[bits.trailing_zeros() as usize];
            bits &= bits - 1;
            if unit != u8::MAX {
                mask |= 1 << unit;
            }
        }
        mask
    }

    /// The units of one register, None when it is not wholly general.
    fn register_mask(
        &self,
        register: RegId,
    ) -> Option<Mask> {
        let at = register.index();
        if let Some(Some(known)) = self.register_masks.borrow().get(at) {
            return *known;
        }
        REGISTER_MASKS.with(|made| made.set(made.get() + 1));
        let found = self.register_units(register);
        if let Some(slot) = self.register_masks.borrow_mut().get_mut(at) {
            *slot = Some(found);
        }
        found
    }

    fn register_units(
        &self,
        register: RegId,
    ) -> Option<Mask> {
        let held: Vec<Lane> = _lanes(self.regs, register).into_iter().collect();
        if held.is_empty() {
            return None;
        }
        held.iter().try_fold(0, |mask, lane| Some(mask | 1 << self.unit(lane)?))
    }

    /// `one` as a copy LLVM would track: a plain `mov` between registers of
    /// one width, bytes to bytes, that says nothing more than that.
    fn copy_of(
        &self,
        one: &Insn,
    ) -> Option<Copy> {
        COPY_OFS.with(|asked| asked.set(asked.get() + 1));
        let what = one.what.as_ref()?;
        let (Operation::Move, Some("mov"), [Loc::Reg(dest)], [Loc::Reg(source)]) =
            (what.op, what.name.as_deref(), what.dests.as_slice(), what.sources.as_slice())
        else {
            return None;
        };
        if dest.width != source.width
            || !one.requires.is_empty()
            || !one.delivers.is_empty()
            || !one.clobbers.is_empty()
            || !one.clobbers_high.is_empty()
            || !one.spread.is_empty()
            || one.group.is_some()
            || one.symbol == Some(true)
        {
            return None;
        }
        let (destinations, sources): (Vec<Lane>, Vec<Lane>) = (
            _lanes(self.regs, dest.register).into_iter().collect(),
            _lanes(self.regs, source.register).into_iter().collect(),
        );
        if destinations.len() != lanes_of_width(dest.width) || sources.len() != destinations.len() {
            return None;
        }
        let pairs = destinations
            .iter()
            .zip(&sources)
            .map(|(dst, src)| Some((self.unit(dst)?, self.unit(src)?)))
            .collect::<Option<Vec<_>>>()?;
        let copy = Copy::new(pairs, false);
        let segment = copy.dst >> GENERAL != 0;
        (copy.dst & copy.src == 0 && (!segment || copy.dst & (1 << GENERAL) - 1 == 0))
            .then_some(Copy { repeat_only: segment, ..copy })
    }

    /// Every register `what` names, with where it sits: explicit operands and
    /// the registers of addresses, but not the frame base the frame layout
    /// resolves.
    fn registers(
        &self,
        what: &Semantics,
    ) -> Vec<(Place, RegId, i64)> {
        let mut out = Vec::new();
        for (dest, locs) in [(true, &what.dests), (false, &what.sources)] {
            for (index, loc) in locs.iter().enumerate() {
                if let Loc::Reg(reg) = loc {
                    out.push((if dest { Place::Dest(index) } else { Place::Source(index) }, reg.register, 0));
                }
                let Some(at) = loc.address() else { continue };
                for through in [true, false] {
                    let register = if through { at.through } else { at.index_through };
                    if register == RegId::None || (through && is_frame_base(self.regs, at.addr, register)) {
                        continue;
                    }
                    out.push((
                        Place::Address { dest, index, through },
                        register,
                        self.regs.width_of(register).unwrap_or(0),
                    ));
                }
            }
        }
        out
    }

    /// `what` with the register at `place` named `replacement`.
    fn renamed(
        &self,
        what: &Semantics,
        place: Place,
        replacement: RegId,
    ) -> Semantics {
        let mut out = what.clone();
        match place {
            Place::Source(index) => {
                if let Loc::Reg(reg) = out.sources[index] {
                    out.sources[index] = Loc::Reg(Reg { register: replacement, width: reg.width });
                }
            }
            Place::Dest(index) => {
                if let Loc::Reg(reg) = out.dests[index] {
                    out.dests[index] = Loc::Reg(Reg { register: replacement, width: reg.width });
                }
            }
            Place::Address { dest, index, through } => {
                let locs = if dest { &mut out.dests } else { &mut out.sources };
                locs[index] = locs[index].map_address(|at| {
                    if through {
                        ir::AddressRef { through: replacement, ..at }
                    } else {
                        ir::AddressRef { index_through: replacement, ..at }
                    }
                });
            }
        }
        out
    }

    /// Whether naming another register in `after` changes the bytes of
    /// `before`: an implicit operand (the `rdi` of `rep movsq`) is in the
    /// semantics but not in the encoding, and LLVM's pass never renames one
    /// (`isImplicit`).
    fn encodes_the_rename(
        &self,
        before: &Semantics,
        after: &Semantics,
    ) -> bool {
        let old = select::priced_in(self.bits, before, 0, None, false, false, None);
        let new = select::priced_in(self.bits, after, 0, None, false, false, None);
        match (old, new) {
            (Some(old), Some(new)) => old.code != new.code,
            _ => true,
        }
    }

    /// `after` is `before` with every use of the lanes `from` renamed `to`, on
    /// both sides, and nothing else: it selects, and its reads and writes are
    /// the old ones with `from` swapped for `to`, which `before` did not touch.
    fn same_renamed(
        &self,
        before: &Semantics,
        after: &Semantics,
        (from, to): (&Lanes, &Lanes),
    ) -> bool {
        let Some(old) = _register_effects_of_what(self.regs, self.bits, before, true, false) else {
            return false;
        };
        if select::priced_in(self.bits, after, 0, None, false, false, None).is_none() {
            return false;
        }
        let Some(new) = _register_effects_of_what(self.regs, self.bits, after, true, false) else {
            return false;
        };
        let swap =
            |lanes: &Lanes| -> Lanes { lanes.iter().filter(|lane| !from.contains(lane)).chain(to.iter()).collect() };
        to.is_disjoint(&old.0)
            && to.is_disjoint(&old.1)
            && new.0 == swap(&old.0)
            && new.1 == swap(&old.1)
            && self.encodes_the_rename(before, after)
    }

    /// `after` is `before` with the lanes `from` named `to` and nothing else:
    /// it selects, writes what `before` wrote and reads what it read, the one
    /// side swapped. `write` says which side `from` was on.
    fn same_but(
        &self,
        before: &Semantics,
        after: &Semantics,
        (from, to): (&Lanes, &Lanes),
        write: bool,
    ) -> bool {
        let Some(old) = _register_effects_of_what(self.regs, self.bits, before, true, false) else {
            return false;
        };
        if select::priced_in(self.bits, after, 0, None, false, false, None).is_none() {
            return false;
        }
        let Some(new) = _register_effects_of_what(self.regs, self.bits, after, true, false) else {
            return false;
        };
        let (kept, moved) = if write { (&old.0, &old.1) } else { (&old.1, &old.0) };
        // The register it is moved to is not touched by the other side.
        if !to.is_disjoint(kept) || write && !to.is_disjoint(moved) {
            return false;
        }
        let swapped: Lanes = moved.iter().filter(|lane| !from.contains(lane)).chain(to.iter()).collect();
        let (new_kept, new_moved) = if write { (&new.0, &new.1) } else { (&new.1, &new.0) };
        new_kept == kept && *new_moved == swapped && self.encodes_the_rename(before, after)
    }
}

impl Machine {
    /// The lanes of the units in `mask`.
    fn lanes_of(
        &self,
        mask: Mask,
    ) -> Lanes {
        units_of(mask).map(|unit| self.lanes[unit]).collect()
    }

    /// The register that holds exactly the units of `mask`.
    fn register_for_mask(
        &self,
        mask: Mask,
    ) -> Option<RegId> {
        let mut held: Vec<Lane> = units_of(mask).map(|unit| self.lanes[unit]).collect();
        held.sort();
        self.register_for.get(&held).copied()
    }
}

/// One block of the shared LIR, as [`mcp`] walks it.
struct X86Block<'a> {
    machine: &'a Machine,
    insns: Vec<Arc<Insn>>,
    effects: Vec<Option<Effect>>,
}

/// An instruction with a contract the walks never rewrite (LLVM sees a
/// regmask and the operands themselves).
fn contracted(one: &Insn) -> bool {
    !one.clobbers.is_empty()
        || !one.clobbers_high.is_empty()
        || !one.requires.is_empty()
        || !one.delivers.is_empty()
        || !one.spread.is_empty()
        || one.group.is_some()
        || one.symbol == Some(true)
}

impl mcp::Block for X86Block<'_> {
    type Insn = Arc<Insn>;
    type Live = Lanes;
    /// Where the register sits and, for an address register, its width.
    type Place = (Place, i64);
    type Reg = RegId;

    const FOLD_TIED: bool = true;

    fn len(&self) -> usize {
        self.insns.len()
    }

    fn copy_of(
        &self,
        at: usize,
    ) -> Option<Copy> {
        self.machine.copy_of(&self.insns[at])
    }

    fn masks(
        &self,
        at: usize,
    ) -> Option<(Mask, Mask)> {
        self.machine.masks_of(&self.insns[at], &self.effects[at])
    }

    fn opaque(
        &self,
        at: usize,
    ) -> bool {
        contracted(&self.insns[at])
    }

    fn insn(
        &self,
        at: usize,
    ) -> Option<Arc<Insn>> {
        self.insns[at].what.is_some().then(|| Arc::clone(&self.insns[at]))
    }

    fn operands(
        &self,
        insn: &Arc<Insn>,
    ) -> Vec<Operand<(Place, i64), RegId>> {
        let Some(what) = &insn.what else {
            return Vec::new();
        };
        self.machine
            .registers(what)
            .into_iter()
            .map(|(place, reg, width)| Operand {
                place: (place, width),
                reg,
                kind: if matches!(place, Place::Dest(_)) { Kind::Write } else { Kind::Read },
            })
            .collect()
    }

    fn units(
        &self,
        reg: RegId,
    ) -> Option<Mask> {
        self.machine.register_mask(reg)
    }

    fn register_for(
        &self,
        mask: Mask,
    ) -> Option<RegId> {
        self.machine.register_for_mask(mask)
    }

    /// DEVIATE 1 (see the module): the check is `select::priced_in` plus the
    /// decoded effects.
    fn renamed(
        &self,
        insn: &Arc<Insn>,
        places: &[(Place, i64)],
        from: RegId,
        to: RegId,
        side: Side,
    ) -> Option<Arc<Insn>> {
        let machine = self.machine;
        let what = insn.what.as_ref()?;
        let width = places.first().map_or(0, |(_, width)| *width);
        if side == Side::Read && width != 0 && machine.regs.width_of(to) != Some(width) {
            return None;
        }
        let proposed = places.iter().fold(what.clone(), |current, (place, _)| machine.renamed(&current, *place, to));
        let lanes = (&_lanes(machine.regs, from), &_lanes(machine.regs, to));
        let same = match side {
            Side::Read => machine.same_but(what, &proposed, lanes, false),
            Side::Write => machine.same_but(what, &proposed, lanes, true),
            Side::Both => machine.same_renamed(what, &proposed, lanes),
        };
        same.then(|| Arc::new(Insn { what: Some(proposed), ..(**insn).clone() }))
    }

    /// The read names the value the copy read, not the one it defined.
    fn forwarded(
        &self,
        insn: &mut Arc<Insn>,
        copy: usize,
    ) {
        let one = &self.insns[copy];
        if let (&[defined], &[read]) = (one.defines.as_slice(), one.uses.as_slice()) {
            Arc::make_mut(insn).uses.iter_mut().filter(|value| **value == defined).for_each(|value| *value = read);
        }
    }

    fn put(
        &mut self,
        at: usize,
        insn: Arc<Insn>,
    ) {
        self.effects[at] = liveness::effect(self.machine.regs, self.machine.bits, &insn);
        self.insns[at] = insn;
    }

    /// An anchor with no effect and no copy, as in `machinedce`.
    fn erase(
        &mut self,
        at: usize,
    ) {
        self.insns[at] = lir::anchor(Arc::clone(&self.insns[at]));
        self.effects[at] = liveness::effect(self.machine.regs, self.machine.bits, &self.insns[at]);
    }

    fn live_before(
        &self,
        at: usize,
        live: &Lanes,
    ) -> Lanes {
        self.effects[at].as_ref().map_or(self.machine.universe, |effect| effect.live_before(live))
    }

    fn live_has(
        &self,
        live: &Lanes,
        mask: Mask,
    ) -> bool {
        self.machine.lanes_of(mask).iter().any(|lane| live.contains(lane))
    }

    fn live_units(
        &self,
        live: &Lanes,
    ) -> Mask {
        self.machine.mask(live)
    }

    fn live_moved(
        &self,
        live: &Lanes,
        from: Mask,
        to: Mask,
    ) -> Lanes {
        live.minus(&self.machine.lanes_of(from)).or(&self.machine.lanes_of(to))
    }
}

/// `body` with each block's copies propagated and its dead copies removed.
pub fn propagated(body: &LirBody) -> LirBody {
    RUNS.with(|runs| runs.set(runs.get() + 1));
    if body.blocks.iter().any(|block| !block.phis.is_empty()) {
        return body.clone();
    }
    let machine = Machine::new(body);
    let dead = liveness::dead_at_exit(body);
    let universe = liveness::_universe(machine.regs);
    let blocks: Vec<Block> = body
        .blocks
        .iter()
        .map(|block| {
            // Both walks start from a copy: a block with none is as it was.
            let copies: Vec<Option<Copy>> = block.insns.iter().map(|one| machine.copy_of(one)).collect();
            if copies.iter().all(Option::is_none) {
                return block.clone();
            }
            WALKS.with(|walks| walks.set(walks.get() + 1));
            let live_out = dead.get(&block.at).map_or(universe, |dead| universe.minus(dead));
            let insns: Vec<Arc<Insn>> = block.insns.iter().cloned().collect();
            let effects = insns.iter().map(|one| liveness::effect(machine.regs, machine.bits, one)).collect();
            let mut walked = X86Block { machine: &machine, insns, effects };
            if mcp::propagate(&mut walked, copies, live_out) { block.with_insns(walked.insns) } else { block.clone() }
        })
        .collect();
    body.with_blocks(blocks)
}

#[cfg(test)]
#[path = "machinecp_tests.rs"]
mod tests;

/// `MachineCopyPropagation` as a phase of its own: the pin runs it a second
/// time after tail duplication and block placement (`-disable-copyprop` costs
/// it 122 instructions at -O2 on the QCport modules), the first being the
/// `peephole`'s.
pub struct CopyPropagation;

impl crate::model::passes::LIRTransform for CopyPropagation {
    fn class_name(&self) -> &'static str {
        "CopyPropagation"
    }

    fn name(&self) -> &str {
        "machinecp"
    }

    fn transform(
        &mut self,
        body: LirBody,
    ) -> Result<LirBody, String> {
        Ok(propagated(&body))
    }
}
