//! `InlineSpiller`: spills a live range by rewriting each instruction that
//! names it through the stack, inside the allocation in progress. Translated
//! from llvm/lib/CodeGen/InlineSpiller.cpp (`spill`, `spillAll`,
//! `spillAroundUses`, `insertReload`, `insertSpill`) at d1106deb71cc.
//!
//! # How it works
//! `spill(reg)` takes every instruction that names `reg` (a parallel copy is
//! one unit). `foldMemoryOperand` (`tii`) puts the stack cell in place of
//! `reg` where the form exists; otherwise a register made from `reg` with
//! `LiveRangeEdit::create_from` replaces it in the unit, with a reload before
//! where the unit reads and a store after where it writes. The unit is
//! rewritten in place (`LiveIntervals::rewrite_instr`: it keeps its slot, so a
//! call keeps its register mask) and the reload and store take new slots
//! between its neighbours (`insert_instr_before/after`): no other register's
//! interval changes. Each register made gets its interval and weight and is
//! returned for the queue; the interval of `reg` is erased.
//!
//! `collectRegsToSpill`: a sibling's tiny copy of the register (one block, at
//! most two values, copies to or from it and one other instruction) is spilled
//! with it, and its copies are deleted at the end.
//!
//! DEVIATE D-B2: a load or store of the snippet's stack slot counts as its one
//! other instruction (the pin accepts them without counting), and on the
//! remat path only a snippet that copies from the register is made again (the
//! pin also skips copies into it and deletes them if they are dead). Exit:
//! the stack accesses recognised, the remat path given every snippet copy.
//!
//! `hoistAllSpills`
//! (`HoistSpillHelper`: spills of one value in several blocks merged up the
//! dominator tree, `greedy/hoistspill.rs` for the decision) runs after the
//! allocation; `hoistSpillInsideBB`, `eliminateRedundantSpills` and
//! `coalesceStackAccess` are translated, and `StackSlotColoring::
//! RemoveDeadStores` in `spiller::_identities_dropped`.
//!
//! DEVIATE D-G: a spilled phi value is not read from its home cell
//! (`storedhomes`); it is stored and reloaded. Exit: the homes worked out
//! once over the edited function. Costs memory operands where a home held.
//!
//! DEVIATE D-C: a spill slot is a `Frame` cell per spilled register (one for
//! the siblings of an original, D-F2), shared
//! afterwards by `slots_colored`, over the homes' ranges this spiller merges
//! as it spills (`LiveStacks`, `Frame::stacks`). LLVM's `StackSlotColoring`
//! gives a slot its weight and order from the same ranges; ours keeps the
//! colouring `slots_colored` has (copy partners, loop widths, four orders).
//! Exit: those rules rewritten as `StackSlotColoring`'s `ColorSlot`.
//!
//! DEVIATE SPILL-ZEXT (owner x86-m64, exit 2027-03-10, row SPILL-ZEXT): a value
//! every definition of which is a plain write the target extends
//! (`TargetInstrInfo::write_zero_extends`: x86-64 `add eax, 1` zeroes bits
//! 32..64) spills in a cell of the written width, 4 bytes, and its
//! reload is the zero-extending load of them. The pin spills the whole
//! register; gcc spills a pseudo in the mode it was set in. A read of the
//! whole value is no longer folded from the cell. `widths::_zero_extended`
//! finds the values; jpeg_single -Os spilled 19 of 25 slots at 8 bytes.
//!
//! # Example
//! `%7` read at 48 and written at 64 becomes two registers, `[reload, 48r)` and
//! `[64r, store)`, with a frame cell between them; `%7` has no interval.
//!
//! # Used by
//! `shadow::decide_inline`.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use llrm_lir::registers::{RegId, Regs};

use super::greedy::{SpillContext, Spiller};
use super::liverangeedit::{LiveRangeEdit, NoDelegate};
use super::matrix::LiveRegMatrix;
use super::tii::TargetInstrInfo;
use crate::backend::frame::FrameInfo;
use crate::liveness::liveintervals::LiveIntervals;
use crate::liveness::liverange::{LiveRange, Vn};
use crate::liveness::slotindex::InstrKey;
use crate::model::ir::{Held, Loc, Mem, Operation, Semantics};
use crate::model::lir::{Insn, LirBody};
use crate::support::hash::HashMap;

/// What the allocator keeps per register and the spiller must extend for the
/// registers it makes: the allocation order and the widest access.
#[derive(Default)]
pub struct Tables {
    pub orders: RefCell<HashMap<u32, Vec<RegId>>>,
    pub widths: RefCell<HashMap<u32, u32>>,
    /// The widest each value is read by an instruction that is not a copy: the
    /// register class its instructions give it. A copy asks no class of its
    /// operand (`COPY` has none), so its width, which the lowering widens for
    /// encoding (`xor esi, esi` for a 16-bit zero), says nothing of the value.
    pub natural: RefCell<HashMap<u32, u32>>,
    /// The bytes of each x87 value's float type: its spill cell's width.
    pub float_bytes: RefCell<HashMap<u32, u32>>,
    /// The registers whose one definition can be made again where they are
    /// read (`isTriviallyReMaterializable`).
    pub remat: RefCell<crate::support::hash::HashSet<u32>>,
    /// The definition of each such register as the body had it: what a split
    /// copy of the register leads back to (`scanRemattable`'s original value).
    pub remat_roots: RefCell<HashMap<u32, Arc<Insn>>>,
    /// The immutable argument cells nothing writes: a load of one that defines
    /// a register other instructions define too is a value number a split copy
    /// leads back to and can remake (`scanRemattable`).
    pub remat_cells: RefCell<crate::support::hash::HashSet<(i64, u32)>>,
    /// The family each value of the body belongs to (a clone of a value is of
    /// its family) and the wide reads (more than 2 bytes) of each family, by
    /// (slot, block): a call loses a family member's high half only where a
    /// wide read can follow (`CallMasks`). A value in no family is wide.
    pub family: RefCell<HashMap<u32, u32>>,
    /// The value each clone was made from, for a caller whose classes the
    /// clone inherits (`cloneVirtualRegister`).
    pub parents: RefCell<HashMap<u32, u32>>,
    pub wide_reads: RefCell<HashMap<u32, Vec<(crate::liveness::slotindex::SlotIndex, usize)>>>,
    /// DEVIATE SPILL-ZEXT: the values whose upper bytes are zero because every
    /// definition is a write the target extends (`write_zero_extends`); a clone
    /// of one is one. They spill in a cell of the written width.
    pub zero_extended: RefCell<crate::support::hash::HashSet<u32>>,
}

impl Tables {
    /// `new` is a clone of `from`: of its family, if it has one.
    pub fn derive_family(
        &self,
        new: u32,
        from: u32,
    ) {
        self.parents.borrow_mut().insert(new, from);
        let natural = self.natural.borrow().get(&from).copied();
        if let Some(natural) = natural {
            self.natural.borrow_mut().insert(new, natural);
        }
        let root = self.family.borrow().get(&from).copied();
        if let Some(root) = root {
            self.family.borrow_mut().insert(new, root);
        }
        if self.zero_extended.borrow().contains(&from) {
            self.zero_extended.borrow_mut().insert(new);
        }
    }
}

// DEVIATE D-I: `isTriviallyReMaterializable` is answered by the spiller's own
// facts (`spiller::remade_values`): a literal, a frame or symbol address, or a
// load of a cell nothing writes while the value lives. The fact: LLVM takes a
// load only when its memory operand is a dereferenceable invariant load; llrm
// proves the same per live range (`_stable_loads_by`), which covers the m16
// descriptor loads (`mov es, [d+2]`). Exit: X86InstrInfo's rules translated
// with an invariant-load flag set from those facts (the flag is read since
// `flagged_loads`; the facts stay until the producers cover the rows).
//
// DEVIATE D-RFP4 (w-4, 2026-10-30): an x87 load (`fld`) of a global or of an
// incoming argument's cell, which nothing writes while the value lives, is made
// again where it is read. The fact: X86InstrInfo takes a load only when it is
// invariant (an immutable stack argument is; the integer loads of D-I are the
// same proof, `_stable_loads_from`), but the x87 loads were never offered to
// it, so the RFP route stored and reloaded them: corpus module -Os 520 fld,
// 461 fstp, 161 fxch against 462, 392, 144 with it. A local cell is left out
// (the cell `fild` reads is written again between two loads). Exit: retire
// when the pin's foldMemoryOperand/rematerialisation for x87 reaches the same
// bytes, or with D-I.

/// Whether `one` is a definition `isTriviallyReMaterializable` takes: one
/// register written by a plain move or address, nothing pinned or destroyed.
pub fn remat_shape(one: &Insn) -> bool {
    one.defines.len() == 1
        && one.group.is_none()
        && one.requires.is_empty()
        && one.delivers.is_empty()
        && one.clobbers.is_empty()
        && one.clobbers_high.is_empty()
        && one.symbol != Some(true)
        && one.what.as_ref().is_some_and(|w| {
            let plain = matches!(
                w.op,
                Operation::Move | Operation::Address | Operation::FloatLoad
            )
                && (w.sources.len() == 1
                    // a cheap operation on registers: the registers it reads,
                    // then the identity of the operation (`isReMaterializable`
                    // with `allUsesAvailableAt`)
                    || (w.op == Operation::Move
                        && matches!(
                            w.sources.split_last(),
                            Some((Loc::Imm(_), reads)) if reads.iter().all(|loc| matches!(loc, Loc::Held(_)))
                        ))
                    || (w.op == Operation::FloatLoad
                        && w.sources.is_empty()
                        && matches!(w.name.as_deref(), Some("fld1" | "fldz"))));
            // the idioms `xorps r, r` (`V_SET0`) and `pcmpeqd r, r`
            // (`V_SETALLONES`): each names only its own result, so reads
            // nothing
            let zero = w.op == Operation::Binary
                && matches!(w.name.as_deref(), Some("xorps" | "pcmpeqd"))
                && w.sources.iter().all(|loc| matches!(loc, Loc::Held(held) if held.value == one.defines[0]));
            matches!(
                w.dests.as_slice(),
                [Loc::Held(held)] if held.value == one.defines[0]
            ) && (plain || zero)
        })
}

/// `InlineSpiller`.
pub struct InlineSpiller<'a> {
    frame: &'a mut dyn FrameInfo,
    tii: &'a dyn TargetInstrInfo,
    regs: Regs,
    order_of: &'a dyn Fn(u32) -> Vec<RegId>,
    tables: Rc<Tables>,
    /// `recomputeRegClass` of the registers an edit made
    /// (`LiveRangeEdit::calculateRegClassAndHint`).
    reclass: Option<Box<dyn Fn(&LiveIntervals, &[u32]) + 'a>>,
    reloads: usize,
    stores: usize,
    folded: usize,
    failed: bool,
    spilled: Vec<u32>,
    /// The x87 registers a float spill's pieces may take, from the description.
    rfp: Vec<RegId>,
    /// `Original` (InlineSpiller.cpp#L1460): the register every sibling of the
    /// one being spilled descends from, whose home they all share.
    original: u32,
    /// `RegsToSpill`: the register being spilled.
    reg: u32,
    /// The register that names the home of the one being spilled.
    ///
    /// DEVIATE D-F2: LLVM shares one slot among all descendants of `Original`,
    /// because siblings hold one value wherever they are live together. A
    /// parallel copy gives the old and the new value of one register one index,
    /// where siblings hold two values, so a register whose value is live where
    /// a sibling's is in the home, or meets it at a parallel copy, has a home
    /// of its own. Exit: parallel copies sequenced before allocation (D-F).
    key: u32,
    /// The ranges spilled to each home, by the register that names it.
    homed: HashMap<u32, Vec<(u32, LiveRange)>>,
    /// The register that names the home of each register spilled.
    keys: HashMap<u32, u32>,
    /// `DeadDefs`: the stores and copies a hoist made dead.
    dead: Vec<InstrKey>,
    /// `LiveStacks`: the range of each home, the segments of what was spilled
    /// to it merged as one value.
    stacks: crate::support::hash::HashMap<i64, LiveRange>,
    /// `MergeableSpills`: the stores of spilled values to their homes, kept for
    /// `hoistAllSpills`.
    stored: Vec<StoreRecord>,
    /// `StackSlotToOrigLI`: the range of the original register when its first
    /// store to each home was made (the original's own interval may be gone by
    /// the end).
    originals: HashMap<i64, LiveRange>,
    /// DEVIATE SPILL-ZEXT: the bytes of the cell of a home that spills a
    /// zero-extended value narrower than its register; the first spill of a
    /// home fixes it.
    cell_widths: HashMap<u32, u32>,
}

/// A spill store as `addToMergeableSpills` keeps it.
struct StoreRecord {
    key: InstrKey,
    home: i64,
    original: u32,
    cell: crate::model::ir::Mem,
    template: Arc<Insn>,
}

impl<'a> InlineSpiller<'a> {
    /// The registers a spill makes take the class their own instructions give.
    pub fn with_reclass(
        mut self,
        reclass: Box<dyn Fn(&LiveIntervals, &[u32]) + 'a>,
    ) -> Self {
        self.reclass = Some(reclass);
        self
    }

    pub fn new(
        frame: &'a mut dyn FrameInfo,
        tii: &'a dyn TargetInstrInfo,
        regs: Regs,
        order_of: &'a dyn Fn(u32) -> Vec<RegId>,
        tables: Rc<Tables>,
    ) -> Self {
        Self {
            frame,
            tii,
            regs,
            order_of,
            tables,
            reclass: None,
            reloads: 0,
            stores: 0,
            folded: 0,
            failed: false,
            spilled: Vec::new(),
            rfp: Vec::new(),
            original: 0,
            reg: 0,
            key: 0,
            homed: Default::default(),
            keys: Default::default(),
            dead: Vec::new(),
            stacks: Default::default(),
            stored: Vec::new(),
            originals: Default::default(),
            cell_widths: Default::default(),
        }
    }

    /// `StackInt->MergeSegmentsInAsValue(OrigLI, ...)` (InlineSpiller.cpp
    /// `spillAll`): `range`, the range of the register spilled, joins the
    /// range of its home.
    fn merged(
        &mut self,
        range: &LiveRange,
    ) {
        let Some(home) = self.frame.home(self.key) else { return };
        let stack = self.stacks.entry(home).or_insert_with(LiveRange::new);
        let value = if stack.get_num_val_nums() > 0 {
            stack.get_val_num_info(0)
        } else if let Some(first) = range.segments.first() {
            stack.get_next_value(first.start.clone())
        } else {
            return;
        };
        stack.merge_segments_in_as_value(range, &value);
    }

    /// The units of `reg`'s instructions: a parallel copy is one, listed by its
    /// members in block order.
    fn units(
        lis: &LiveIntervals,
        reg: u32,
    ) -> Vec<(usize, Vec<InstrKey>)> {
        let mut seen: crate::support::hash::HashSet<InstrKey> = Default::default();
        let keys: Vec<InstrKey> =
            lis.operands(reg).iter().map(|operand| operand.instr).filter(|key| seen.insert(*key)).collect();
        let mut covered: crate::support::hash::HashSet<InstrKey> = Default::default();
        let mut units: Vec<(usize, Vec<InstrKey>)> = Vec::new();
        for key in keys {
            if covered.contains(&key) {
                continue;
            }
            let index = lis.indexes.get_instruction_index(key);
            let block = lis.indexes.get_mbb_from_index(&index);
            let insns = lis.block_insns(block);
            // The block is in slot order: the run sharing `key`'s index starts
            // here.
            let first = lis.partition_at(block, &index, false);
            let at = first + insns[first..].iter().position(|one| one.id() == key).expect("in its block");
            let members = match insns[at].group {
                None => vec![key],
                Some(group) => {
                    let (mut from, mut to) = (at, at);
                    while from > 0 && insns[from - 1].group == Some(group) {
                        from -= 1;
                    }
                    while to + 1 < insns.len() && insns[to + 1].group == Some(group) {
                        to += 1;
                    }
                    insns[from..=to].iter().map(|one| one.id()).collect()
                }
            };
            covered.extend(members.iter().copied());
            units.push((block, members));
        }
        units
    }

    /// `reMaterializeAll` and `reMaterializeFor` (InlineSpiller.cpp#L586,
    /// #L640): a register defined once by an
    /// instruction `isTriviallyReMaterializable` takes (a literal, an address,
    /// a load of a cell nothing writes while it lives) is made again before
    /// each instruction that reads it, in a new register, when what the
    /// definition reads is still the same there (`allUsesAvailableAt`); the
    /// definition goes (`eliminateDeadDefs`). A plain copy of it takes the
    /// definition in place, the copy's destination written by the literal,
    /// address or load (`foldMemoryOperand` of a COPY with the remat as its
    /// LoadMI). Returns the registers made, or None when the register is not
    /// one of these.
    fn rematerialize_all(
        &mut self,
        lis: &mut LiveIntervals,
        reg: u32,
        vrai: &crate::liveness::calcspillweights::VirtRegAuxInfo<'_>,
    ) -> Option<Vec<u32>> {
        let own_remat = self.tables.remat.borrow().contains(&reg);
        let original_remat = self.tables.remat.borrow().contains(&self.original);
        // The original defined by other instructions too: its value number at
        // the split copy may still be a load of an argument cell.
        let by_value_number = !own_remat && !original_remat;
        if by_value_number && self.tables.remat_cells.borrow().is_empty() {
            return None;
        }
        let mut defs: Vec<InstrKey> = Vec::new();
        for operand in lis.operands(reg) {
            if operand.is_def && !defs.contains(&operand.instr) {
                defs.push(operand.instr);
            }
        }
        // `reMaterializeFor` asks the original's value number at each use, and
        // the pin's split editor makes a piece of a literal by remaking the
        // literal at each switch (`defFromParent`, "recalc"): a piece that
        // several literals define holds one value. They are the same
        // literal, so any stands in for the others; each goes with the piece.
        // Only literals: they read no register, so nothing has to be
        // available at the use.
        if defs.len() > 1 {
            let first = Arc::clone(lis.instr(defs[0]));
            let same = |one: &Insn| {
                one.uses.is_empty()
                    && one.group.is_none()
                    && self.tii.remat_shape(one)
                    && one.what.as_ref().zip(first.what.as_ref()).is_some_and(|(a, b)| {
                        a.op == b.op && a.name == b.name && a.sources == b.sources && a.dests.len() == b.dests.len()
                    })
            };
            if !own_remat || !defs.iter().all(|key| same(lis.instr(*key))) {
                return None;
            }
        }
        // The instruction that defines `reg`: what goes once it is made again.
        let own = Arc::clone(lis.instr(*defs.first()?));
        let mut def = Arc::clone(&own);
        let mut live_original = false;
        if by_value_number {
            // `scanRemattable` asks the original's value number at the copy
            // (`OrigVNI`), and `isRematerializable` is of that one value
            // number: other definitions of the register do not matter.
            if self.tii.copy_source(&own).is_none() {
                return None;
            }
            let root = self.reaching_remat_def(lis, &own);
            let root = root?;
            if !root.uses.is_empty() {
                return None;
            }
            def = root;
        } else if !own_remat {
            // `scanRemattable` asks the original's value number at the def, so
            // a split copy of a remattable value is remattable: the
            // definition made again is the original's. Only a
            // definition that reads no register, so nothing has to
            // be available at the use.
            // A piece the split made around the definition itself is defined by
            // it already.
            if !(self.tii.remat_shape(&own) && own.uses.is_empty()) {
                let root = Arc::clone(self.tables.remat_roots.borrow().get(&self.original)?);
                if self.tii.copy_source(&own).is_none() {
                    return None;
                }
                // A root that reads registers is not remade from the snapshot
                // (its registers may be split since): `reMaterializeFor`'s
                // `DefMI` is the instruction now at the original value's def.
                live_original = !root.uses.is_empty();
                def = root;
            }
        }
        if !self.tii.remat_shape(&def) || def.uses.contains(&reg) {
            return None;
        }
        let units: Vec<(usize, Vec<InstrKey>)> = Self::units(lis, reg)
            .into_iter()
            .filter(|(_, members)| !(members.len() == 1 && defs.contains(&members[0])))
            .collect();
        if live_original {
            let mut found: Option<Arc<Insn>> = None;
            for (_, members) in &units {
                let at = lis.indexes.get_instruction_index(members[0]);
                let here = self.original_def_at(lis, &at)?;
                if found.as_ref().is_some_and(|one| one.id() != here.id()) {
                    return None;
                }
                found = Some(here);
            }
            def = found?;
            if !self.tii.remat_shape(&def) || def.uses.contains(&reg) {
                return None;
            }
        }
        // After `def` is the live instruction: its operands name the registers
        // now, not those of the snapshot it was found through.
        let what = def.what.clone()?;
        let Loc::Held(defined) = what.dests[0] else { return None };
        for (_, members) in &units {
            let first = lis.indexes.get_instruction_index(members[0]);
            if !def.uses.is_empty() && !vrai.all_uses_available_at(def.id(), &first, lis) {
                return None;
            }
        }
        let def_blocks: Vec<(usize, InstrKey)> = defs
            .iter()
            .map(|key| (lis.indexes.get_mbb_from_index(&lis.indexes.get_instruction_index(*key)), *key))
            .collect();
        let mut made = Vec::new();
        for (block, members) in units {
            // The registers a copy's members write: a definition that reads one
            // cannot stand in for a member, which reads before any member
            // writes.
            let written: Vec<u32> = members.iter().flat_map(|key| lis.instr(*key).defines.clone()).collect();
            let in_place: Option<Vec<Arc<Insn>>> = members
                .iter()
                .map(|key| {
                    let one = lis.instr(*key);
                    if !one.uses.contains(&reg) && !one.defines.contains(&reg) {
                        return Some(Arc::clone(one));
                    }
                    let w = one.what.as_ref()?;
                    let plain = self.tii.is_plain_move(w);
                    let [Loc::Held(dest)] = w.dests.as_slice() else { return None };
                    let ok = plain
                        && one.uses == [reg]
                        && one.defines == [dest.value]
                        && one.requires.is_empty()
                        && one.delivers.is_empty()
                        && one.clobbers.is_empty()
                        && dest.width == defined.width
                        && matches!(
                            w.sources.as_slice(),
                            [Loc::Held(h)] if h.value == reg && h.width == defined.width
                        )
                        // A copy group's members stay moves (`parcopy`).
                        && (one.group.is_none()
                            || what.op == Operation::Move && !def.uses.iter().any(|read| written.contains(read)));
                    ok.then(|| {
                        let mut folded = (**one).clone();
                        // A zero idiom's sources name its result: renamed with
                        // it.
                        folded.what = Some(Semantics {
                            dests: vec![Loc::Held(*dest)],
                            ..super::remat::remade(&what, dest.value)
                        });
                        folded.uses = def.uses.clone();
                        folded.symbol = def.symbol;
                        // It is the definition made again now: the converter
                        // finds the function's instruction it stands for by
                        // this number, its operands name what splits renamed.
                        folded.numbered = def.numbered;
                        Arc::new(folded)
                    })
                })
                .collect();
            if let Some(folded) = in_place {
                for (key, one) in members.iter().zip(folded) {
                    if lis.instr(*key).id() != one.id() {
                        lis.rewrite_instr(block, *key, one);
                    }
                }
                self.folded += 1;
                continue;
            }
            // `reMaterializeFor`: before making a load again in a register for
            // one instruction, fold it into the instruction
            // (`canFoldAsLoad`, `foldMemoryOperand` with the load as LoadMI),
            // which asks for no register.
            if let ([key], [Loc::Mem(cell)]) = (members.as_slice(), what.sources.as_slice())
                && let Some(mut folded) = self.fold_load_into(lis.instr(*key), reg, &what, cell)
            {
                let reads = Arc::make_mut(&mut folded);
                for read in &def.uses {
                    if !reads.uses.contains(read) {
                        reads.uses.push(*read);
                    }
                }
                reads.symbol = def.symbol;
                lis.rewrite_instr(block, *key, folded);
                self.folded += 1;
                continue;
            }
            let value = lis.next_virtual_register();
            lis.reserve_virtual_register(value);
            // It stands beside the unit and claims none of the def's bytes,
            // as `crate::greedy::tii::_inserted` places what it makes.
            let beside = lis.instr(members[0]);
            let at = beside.covers.map_or(beside.at, |covers| covers.0);
            let again = Arc::new(Insn {
                at: beside.at,
                covers: Some((at, at)),
                defines: vec![value],
                what: Some(super::remat::remade(&what, value)),
                spill_reload: true,
                rematerialized: true,
                ..(*def).clone()
            });
            // A parallel copy reads before it writes: the definition goes
            // before its first member, whichever member reads it.
            let mut first = None;
            for key in &members {
                let renamed = lis.instr(*key).renamed(&|name| if name == reg { value } else { name });
                first.get_or_insert(renamed.id());
                lis.rewrite_instr(block, *key, renamed);
            }
            lis.insert_instr_before(block, first, again);
            self.reloads += 1;
            let order = self.tables.orders.borrow().get(&reg).cloned().unwrap_or_default();
            self.tables.orders.borrow_mut().insert(value, order);
            let width = self.tables.widths.borrow().get(&reg).copied().unwrap_or(0);
            self.tables.widths.borrow_mut().insert(value, width);
            self.tables.derive_family(value, reg);
            let bytes = self.tables.float_bytes.borrow().get(&reg).copied();
            if let Some(bytes) = bytes {
                self.tables.float_bytes.borrow_mut().insert(value, bytes);
            }
            self.tables.remat.borrow_mut().insert(value);
            made.push(value);
        }
        if own_remat {
            for (def_block, key) in def_blocks {
                lis.remove_instr(def_block, key);
            }
        } else {
            // A copy reads a register whose range it was holding up:
            // `eliminateDeadDefs` cuts it back (`spill` calls it).
            self.dead.push(own.id());
        }
        Some(made)
    }

    /// The remattable load that defines the value `copy` reads, through
    /// copies of copies: the original's value number at the copy.
    fn reaching_remat_def(
        &self,
        lis: &mut LiveIntervals,
        copy: &Arc<Insn>,
    ) -> Option<Arc<Insn>> {
        let mut at = Arc::clone(copy);
        for _ in 0..8 {
            let from = self.tii.copy_source(&at)?;
            let index = lis.indexes.get_instruction_index(at.id());
            let value = lis.interval_rc(from).query(&index).value_in()?;
            let site = lis.indexes.get_instruction_from_index(&value.def())?;
            let found = Arc::clone(lis.instr(site));
            if let Some(cell) = self.tii.remat_load_cell(&found)
                && self.tables.remat_cells.borrow().contains(&cell)
                && self.tii.is_trivially_re_materializable(&found, true)
            {
                return Some(found);
            }
            at = found;
        }
        None
    }

    /// The instruction that defines the original register's value at `at`
    /// (`OrigLI.getVNInfoAt(UseIdx)`, `getInstructionFromIndex(OrigVNI->def)`),
    /// as it stands in the body now.
    fn original_def_at(
        &self,
        lis: &mut LiveIntervals,
        at: &crate::liveness::slotindex::SlotIndex,
    ) -> Option<Arc<Insn>> {
        let value = lis.interval_rc(self.original).query(at).value_in()?;
        let site = lis.indexes.get_instruction_from_index(&value.def())?;
        Some(Arc::clone(lis.instr(site)))
    }

    /// A parallel copy that reads the register is a load: `mov %d, %reg` as a
    /// member becomes `mov %d, [slot]`, and no register holds the value. A
    /// reload before the copy would be live to it, together with the reloads
    /// of every other member's source. Returns Some(no registers) when every
    /// naming of `reg` in the unit is such a member, None otherwise.
    ///
    /// DEVIATE D-F: a parallel copy is an instruction LLVM does not have (its
    /// PHI copies are sequential); this is `foldMemoryOperand` of a COPY, into
    /// a bundle. Exit: parallel copies sequenced before allocation (the
    /// coalescer's plan), then deleted with this function.
    fn fold_into_copy(
        &mut self,
        lis: &mut LiveIntervals,
        reg: u32,
        block: usize,
        members: &[InstrKey],
        old: &[Arc<Insn>],
    ) -> Option<Vec<u32>> {
        if old.iter().any(|one| one.group.is_none()) {
            return None;
        }
        let mut changed: Vec<Arc<Insn>> = Vec::with_capacity(old.len());
        for one in old {
            let what = one.what.as_ref()?;
            let reads = one.uses.contains(&reg);
            if !reads && !one.defines.contains(&reg) {
                changed.push(Arc::clone(one));
                continue;
            }
            let plain = self.tii.is_plain_move(what);
            let [Loc::Held(source)] = what.sources.as_slice() else { return None };
            if !plain || source.value != reg || one.defines.contains(&reg) {
                return None;
            }
            if self.cell_widths.get(&self.key).is_some_and(|narrow| *narrow < source.width) {
                return None;
            }
            let cell = self.frame.cell(self.key, source.width).ok()?;
            let mut folded = (**one).clone();
            folded.what = Some(Semantics { sources: vec![Loc::Mem(cell)], ..what.clone() });
            folded.uses.retain(|value| *value != reg);
            folded.undefs.retain(|value| *value != reg);
            folded.symbol = Some(false);
            changed.push(Arc::new(folded));
        }
        for (key, one) in members.iter().zip(changed) {
            if lis.instr(*key).id() != one.id() {
                lis.rewrite_instr(block, *key, one);
            }
        }
        self.folded += 1;
        Some(Vec::new())
    }

    /// `spillAroundUses` for one unit (an instruction, or a parallel copy):
    /// `foldMemoryOperand`, else a register made from `reg` with a reload
    /// before where the unit reads and a spill after where it writes. Only
    /// `reg`'s operands change, so no other interval moves. Returns the
    /// registers it made.
    /// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/InlineSpiller.cpp#L1315>
    fn spill_unit(
        &mut self,
        lis: &mut LiveIntervals,
        reg: u32,
        block: usize,
        members: &[InstrKey],
    ) -> Option<Vec<u32>> {
        let old: Vec<Arc<Insn>> = members.iter().map(|key| Arc::clone(lis.instr(*key))).collect();
        // An x87 value (FP0..FP6) spills in floatassign's format, `fstp` and
        // `fld` of a qword cell, and folds into nothing: a copy folded to a
        // store would be a `mov` the stackifier has no rule for.
        // A piece made by an edit has no order of its own yet: its x87 width
        // says what it is.
        if self.is_float(reg, &old) {
            return self.spill_float_unit(lis, reg, block, members, &old);
        }
        if let Some(folded) = self.fold_into_copy(lis, reg, block, members, &old) {
            return Some(folded);
        }
        let width = self.tables.widths.borrow().get(&reg).copied().unwrap_or(0);
        let width = if width > 0 { width } else { widest_operand(&old, reg)? };
        let cell_width = self.cell_width(reg, width);
        if cell_width < width && !self.tables.zero_extended.borrow().contains(&reg) {
            return None;
        }
        let cell = self.frame.cell(self.key, cell_width).ok()?;
        let home_key = self.key;
        let names = |one: &Arc<Insn>| one.uses.contains(&reg) || one.defines.contains(&reg);
        let folded: Option<Vec<Arc<Insn>>> = old
            .iter()
            .map(|one| {
                if !names(one) {
                    Some(Arc::clone(one))
                } else if one.group.is_some() {
                    if cell_width < width {
                        return None;
                    }
                    // A parallel copy's member folds to memory on either side,
                    // memory to memory included: `parcopy` sequences it.
                    let values = std::iter::once(reg).collect();
                    self.tii
                        .fold_copy_member(one, &values, self.frame, &|value| {
                            if value == reg { home_key } else { value }
                        })
                        .ok()
                        .flatten()
                } else if cell_width < width {
                    self.tii.fold_memory_operand_classed(
                        &copy_at_width(self.tii, one, reg, cell_width),
                        reg,
                        &cell,
                        &|value| self.is_xmm(value),
                    )
                } else {
                    self.tii.fold_memory_operand_classed(one, reg, &cell, &|value| self.is_xmm(value))
                }
            })
            .collect();
        if let Some(folded) = folded {
            for ((key, one), before) in members.iter().zip(folded).zip(&old) {
                // A copy into `reg` that folds to a store of its source is a
                // mergeable spill.
                // <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/InlineSpiller.cpp#L1058-L1066>
                let was_copy = before.defines.contains(&reg)
                    && before.what.as_ref().is_some_and(|what| {
                        self.tii.is_plain_move(what) && matches!(what.sources.as_slice(), [Loc::Held(_)])
                    });
                lis.rewrite_instr(block, *key, Arc::clone(&one));
                if was_copy && one.id() != before.id() {
                    self.note_store(lis, &one, &cell, before);
                }
            }
            self.folded += 1;
            return Some(Vec::new());
        }
        if let Some(made) = self.spill_lane_def(lis, reg, block, members, &old, &cell, width) {
            return Some(made);
        }
        let new = lis.next_virtual_register();
        lis.reserve_virtual_register(new);
        // A write of part of a live register keeps the rest: it reads it too (a
        // sub-register def without `undef`).
        // (A reload the spiller made writes the whole register, whatever width
        // its destination was named with.)
        let before = lis.indexes.get_instruction_index(members[0]).get_base_index();
        let partial = lis.interval(reg).live_at(&before)
            && old.iter().any(|one| !one.spill_reload && written_narrower(one, reg, cell_width));
        let reads = partial || old.iter().any(|one| one.uses.contains(&reg));
        let writes = old.iter().any(|one| one.defines.contains(&reg));
        let renamed: Vec<Arc<Insn>> =
            old.iter().map(|one| one.renamed(&|value| if value == reg { new } else { value })).collect();
        for (key, one) in members.iter().zip(&renamed) {
            lis.rewrite_instr(block, *key, Arc::clone(one));
        }
        if reads {
            let reload = self.tii.load_reg_from_stack_slot(&old[0], new, &cell);
            lis.insert_instr_before(block, Some(renamed[0].id()), reload);
            self.reloads += 1;
        }
        if writes {
            let last = renamed.last().expect("a unit has members");
            let store = self.tii.store_reg_to_stack_slot(&old[old.len() - 1], new, &cell);
            lis.insert_instr_after(block, last.id(), Arc::clone(&store));
            self.stores += 1;
            // A store after a def of one lane writes a value of its own: it is
            // not equal to another store of the original's value number, which
            // merging or hoisting would take it for.
            if old.iter().all(|one| one.def_lanes.is_empty()) {
                self.note_store(lis, &store, &cell, &old[old.len() - 1]);
            }
        }
        // A register an instruction requires or delivers in one register can be
        // given that one only.
        let pinned = renamed
            .iter()
            .flat_map(|one| one.requires.iter().chain(&one.delivers))
            .find(|(held, _)| held.value == new)
            .map(|(_, register)| self.regs.root(*register));
        // The class of the value it stands for, which a split may have changed.
        let held = self.tables.orders.borrow().get(&reg).cloned();
        let mut order: Vec<RegId> = held.unwrap_or_else(|| {
            let mut order: Vec<RegId> = (self.order_of)(reg).into_iter().map(|one| self.regs.root(one)).collect();
            order.dedup();
            order
        });
        if let Some(only) = pinned {
            order = vec![only];
        }
        self.tables.orders.borrow_mut().insert(new, order);
        self.tables.widths.borrow_mut().insert(new, width);
        self.tables.derive_family(new, reg);
        NATIVE_UNITS.with(|one| one.set(one.get() + 1));
        Some(vec![new])
    }
}

impl InlineSpiller<'_> {
    /// DEVIATE SPILL-ZEXT (owner x86-m64, exit 2027-03-10, row SPILL-ZEXT): the
    /// bytes of the cell a `whole`-byte register `reg` spills to. A value
    /// every definition of which is a write the target extends (`Tables::
    /// zero_extended`) is stored as the bytes written, and a load of them
    /// extends again; the pin spills the whole register. gcc spills a pseudo in
    /// the mode it was set in. The first spill of a home fixes its width.
    fn cell_width(
        &mut self,
        reg: u32,
        whole: u32,
    ) -> u32 {
        let written = (1..whole).rev().find(|written| self.tii.write_zero_extends(*written, whole)).unwrap_or(whole);
        let wanted = if written < whole && self.tables.zero_extended.borrow().contains(&reg) { written } else { whole };
        *self.cell_widths.entry(self.key).or_insert(wanted)
    }

    /// The home's cell holds every register of this spill: a byte piece and
    /// its dword snippet share a slot, as LLVM's siblings do (its slot has the
    /// class's size). The widest of them sets the cell, and a home a narrower
    /// spill already fixed is left for one of its own: known_loads_walks -O3 on
    /// m16 was refused with "could not place every range" when the byte piece
    /// came first. A zero-extended value keeps its written width (SPILL-ZEXT).
    fn fit_cell_to(
        &mut self,
        lis: &LiveIntervals,
        regs: &[u32],
        reg: u32,
    ) {
        if regs.iter().any(|one| self.tables.zero_extended.borrow().contains(one)) {
            return;
        }
        let width_of = |one: u32| {
            let known = self.tables.widths.borrow().get(&one).copied().filter(|width| *width > 0);
            known.or_else(|| {
                let insns: Vec<Arc<Insn>> =
                    lis.operands(one).iter().map(|op| Arc::clone(lis.instr(op.instr))).collect();
                widest_operand(&insns, one)
            })
        };
        let Some(widest) = regs.iter().filter_map(|&one| width_of(one)).max() else { return };
        if self.cell_widths.get(&self.key).is_some_and(|&fixed| fixed < widest) {
            self.key = reg;
        }
        self.cell_widths.entry(self.key).or_insert(widest);
    }

    /// `spill_unit` for a def of one lane that keeps the rest of `reg`: the
    /// rest is in the cell already (every def of `reg` stores), so a byte is
    /// made for the lane and stored alone, with no reload of the whole
    /// (`storeRegToStackSlot` with the sub-register index, as the pin spills
    /// a sub-register def). None where the unit is anything else.
    fn spill_lane_def(
        &mut self,
        lis: &mut LiveIntervals,
        reg: u32,
        block: usize,
        members: &[InstrKey],
        old: &[Arc<Insn>],
        cell: &llrm_lir::Mem,
        width: u32,
    ) -> Option<Vec<u32>> {
        if !self.tii.stores_lanes() {
            return None;
        }
        let ([key], [one]) = (members, old) else { return None };
        let what = one.what.as_ref()?;
        let [Loc::Held(lane)] = what.dests.as_slice() else { return None };
        let alone = one.group.is_none()
            && one.def_lanes.len() == 1
            && one.def_lanes[0].0 == reg
            && one.partial_defs.iter().all(|value| *value == reg)
            && one.defines == [reg]
            && lane.value == reg
            && lane.width < width
            && lane.offset + lane.width <= width
            && !one.uses.contains(&reg)
            && !one.undefs.contains(&reg)
            && !one.requires.iter().chain(&one.delivers).any(|(held, _)| held.value == reg)
            && !what.sources.iter().any(|loc| matches!(loc, Loc::Held(held) if held.value == reg));
        if !alone {
            return None;
        }
        let new = lis.next_virtual_register();
        lis.reserve_virtual_register(new);
        let mut made = (**one).clone();
        made.defines = vec![new];
        made.def_lanes.clear();
        made.partial_defs.clear();
        made.undef_super = false;
        made.what = Some(Semantics {
            dests: vec![Loc::Held(Held { value: new, width: lane.width, offset: 0 })],
            ..what.clone()
        });
        let made = Arc::new(made);
        lis.rewrite_instr(block, *key, Arc::clone(&made));
        let place = crate::greedy::tii::lane_cell(cell, lane.offset, lane.width);
        let store = crate::greedy::tii::store_reg_to_stack_slot(one, new, &place);
        lis.insert_instr_after(block, made.id(), store);
        self.stores += 1;
        // The bytes of the registers that can hold the lane, either end of
        // each register of the pair's order.
        let order: Vec<RegId> = {
            let held = self.tables.orders.borrow().get(&reg).cloned();
            let wide = held.unwrap_or_else(|| (self.order_of)(reg));
            let mut bytes = Vec::new();
            for register in wide {
                for offset in 0..width {
                    if let Some(byte) = self.regs.lane_register(register, offset, lane.width)
                        && !bytes.contains(&byte)
                    {
                        bytes.push(byte);
                    }
                }
            }
            bytes
        };
        self.tables.orders.borrow_mut().insert(new, order);
        self.tables.widths.borrow_mut().insert(new, lane.width);
        // Not `derive_family`: a clone takes its parent's class on the way
        // back, and this is a byte of a pair.
        NATIVE_UNITS.with(|one| one.set(one.get() + 1));
        Some(vec![new])
    }

    /// `spill_unit` for an x87 value: a register made from `reg`, an `fld`
    /// of its cell before where the unit reads it and an `fstp` after where it
    /// writes it. DEVIATE D-RFP1: the cell is the value's float type
    /// (4, 8 or 10 bytes, `float_precisions`), as the pin's RFP32/RFP64/RFP80
    /// spill rounds, not one class width, where the language follows the pin
    /// (`Profile::rounds_float_spills`, llrm-cc); Nib keeps the qword,
    /// as only a store the program writes rounds there (stft_single); BASIC
    /// spills at 10 bytes (`spills_extended`, D-RFP5). Exit: the
    /// class width once the classes are split.
    ///
    /// OPEN D-RFP3 (RFP-5, owner: greedy-subreg, exit: 2026-11-20): where the
    /// qword is kept (Nib fast), a promoted float phi lives unrounded in a
    /// register or cell next to the f32 memory copy a store wrote, so which
    /// one a read sees follows the spill choice (nbody_single.bas printed
    /// 86015 or 86016 across unrelated commits; BASIC now rounds each
    /// assignment, Nib has no row that shows it). Exit: a Nib row that
    /// fails, then rounding where promotion splits a copy.
    ///
    /// DEVIATE D-RFP2 (owner x87, exit 2027-03-13, review 2027-01-14): an
    /// arithmetic instruction, or a compare as its right operand, that only
    /// reads the value reads the cell as its memory operand (`fadd qword ptr
    /// [m]`, `fcomp dword ptr [m]`), with no `fld`. Fact: `LD_Fp32m` and
    /// `LD_Fp64m` are `canFoldAsLoad` (X86InstrFPStack.td:387), but
    /// X86GenFoldTables.inc has no x87 entry, so LLVM reloads. nbody -O3 ran
    /// 36% more instructions without the arithmetic fold; the compare saves
    /// Corpus m16 187 B at -O2. Exit: when the pin gains the fold.
    /// `foldMemoryOperand` with the load `what` of `cell` as LoadMI: `one`
    /// reading `cell` in place of `reg`. An x87 `fld` folds as a reload of
    /// the value does (`floatfold::read_from_cell`).
    fn fold_load_into(
        &self,
        one: &Arc<Insn>,
        reg: u32,
        what: &Semantics,
        cell: &Mem,
    ) -> Option<Arc<Insn>> {
        if what.op == Operation::FloatLoad && what.name.as_deref() == Some("fld") {
            if one.group.is_some() || one.defines.contains(&reg) {
                return None;
            }
            return crate::backend::floatfold::read_from_cell(one, reg, cell).map(Arc::new);
        }
        if !self.tii.can_fold_as_load(what) {
            return None;
        }
        self.tii.fold_memory_operand_classed(one, reg, cell, &|value| self.is_xmm(value))
    }

    fn spill_float_unit(
        &mut self,
        lis: &mut LiveIntervals,
        reg: u32,
        block: usize,
        members: &[InstrKey],
        old: &[Arc<Insn>],
    ) -> Option<Vec<u32>> {
        let bytes = self.tables.float_bytes.borrow().get(&reg).copied().unwrap_or(8);
        let cell = self.frame.cell(self.key, bytes).ok()?;
        if let [one] = old
            && one.group.is_none()
            && !one.defines.contains(&reg)
            && let Some(folded) = crate::backend::floatfold::read_from_cell(one, reg, &cell)
        {
            lis.rewrite_instr(block, members[0], Arc::new(folded));
            self.folded += 1;
            return Some(Vec::new());
        }
        let new = lis.next_virtual_register();
        lis.reserve_virtual_register(new);
        let reads = old.iter().any(|one| one.uses.contains(&reg));
        let writes = old.iter().any(|one| one.defines.contains(&reg));
        let renamed: Vec<Arc<Insn>> =
            old.iter().map(|one| one.renamed(&|value| if value == reg { new } else { value })).collect();
        for (key, one) in members.iter().zip(&renamed) {
            lis.rewrite_instr(block, *key, Arc::clone(one));
        }
        let beside = |one: &Insn| -> (i64, Option<(i64, i64)>) {
            let at = one.covers.map_or(one.at, |covers| covers.0);
            (one.at, Some((at, at)))
        };
        if reads {
            let mut reload = (*crate::backend::floatassign::_spill_home(new, cell.clone())).clone();
            (reload.at, reload.covers) = beside(&old[0]);
            reload.spill_reload = true;
            lis.insert_instr_before(block, Some(renamed[0].id()), Arc::new(reload));
            self.reloads += 1;
        }
        if writes {
            let last = &old[old.len() - 1];
            let (at, _) = beside(last);
            let store = crate::backend::floatassign::_stored(new, &cell, at);
            lis.insert_instr_after(block, renamed[renamed.len() - 1].id(), store);
            self.stores += 1;
        }
        self.tables.orders.borrow_mut().insert(new, self.rfp.clone());
        self.tables.widths.borrow_mut().insert(new, 10);
        self.tables.float_bytes.borrow_mut().insert(new, bytes);
        NATIVE_UNITS.with(|one| one.set(one.get() + 1));
        Some(vec![new])
    }
}

/// What a spill of each float value of `body` keeps, from its type's bytes:
/// the type's, or with `extended` (BASIC, D-RFP5) all ten bytes of a
/// temporary. A phi is a variable, which BC rounds to its type at every
/// assignment.
pub fn spill_bytes(
    types: std::collections::BTreeMap<u32, u32>,
    body: &LirBody,
    extended: bool,
) -> std::collections::BTreeMap<u32, u32> {
    if !extended {
        return types;
    }
    let phis: crate::support::hash::HashSet<u32> =
        body.blocks.iter().flat_map(|block| block.phis.iter()).map(|phi| phi.result).collect();
    types.into_iter().map(|(value, bytes)| (value, if phis.contains(&value) { bytes } else { 10 })).collect()
}

/// The bytes of the float type of every x87 value of `body`: `float_types`,
/// and all ten bytes of the register for a value of no known type.
pub fn float_precisions(body: &LirBody) -> HashMap<u32, u32> {
    // No width table: the target does not round a spill
    // (`rounds_float_spills`).
    if body.float_bytes.is_empty() {
        return HashMap::default();
    }
    let floating = |loc: &Loc| match loc {
        Loc::Held(held) if held.width == 10 => Some(held.value),
        _ => None,
    };
    let mut bytes = float_types(body);
    for value in body
        .blocks
        .iter()
        .flat_map(|block| block.insns.iter())
        .filter_map(|one| one.what.as_ref())
        .flat_map(|what| what.dests.iter().chain(&what.sources))
        .filter_map(floating)
    {
        bytes.entry(value).or_insert(10);
    }
    bytes
}

/// The bytes of the float type of the x87 values of `body` whose type is
/// known: the type's own where a value is the program's, else that of the
/// values it is copied from or to, joined by a phi with, or whose class a pass
/// made it in (`class_like`). Such a web is a variable: it has its phis'
/// width, else the widest of its values. A wider value in it is a BASIC
/// temporary (D-RFP5) or an `fpext` of a phi's value, which is a copy on the
/// x87 (an `fptrunc` goes through memory). An operand says nothing of a type:
/// a pool cell is its constant's narrowest form (16777216.0 is 4 bytes in a
/// double), and an x87 operation reads a float into a double.
pub fn float_types(body: &LirBody) -> HashMap<u32, u32> {
    if body.float_bytes.is_empty() {
        return HashMap::default();
    }
    fn root(
        parent: &mut HashMap<u32, u32>,
        value: u32,
    ) -> u32 {
        let mut at = value;
        while let Some(&up) = parent.get(&at) {
            if up == at {
                break;
            }
            at = up;
        }
        let top = at;
        let mut at = value;
        while let Some(&up) = parent.get(&at) {
            if up == at {
                break;
            }
            parent.insert(at, top);
            at = up;
        }
        parent.entry(top).or_insert(top);
        top
    }
    let mut parent: HashMap<u32, u32> = HashMap::default();
    let join = |parent: &mut HashMap<u32, u32>, one: u32, other: u32| {
        let (one, other) = (root(parent, one), root(parent, other));
        parent.insert(one, other);
    };
    let floating = |loc: &Loc| match loc {
        Loc::Held(held) if held.width == 10 => Some(held.value),
        _ => None,
    };
    for block in &body.blocks {
        for phi in &block.phis {
            for (_, value) in &phi.incoming {
                join(&mut parent, phi.result, *value);
            }
        }
        for one in &block.insns {
            let Some(what) = &one.what else { continue };
            if what.op == Operation::Move
                && let ([dest], [source]) = (what.dests.as_slice(), what.sources.as_slice())
                && let (Some(dest), Some(source)) = (floating(dest), floating(source))
            {
                join(&mut parent, dest, source);
            }
        }
    }
    // A coalesced web keeps the number of a value a pass made, such as a
    // phi's temporary, and no longer holds the copies that tied it to the
    // program's values.
    for (&value, &like) in body.class_like.iter() {
        join(&mut parent, value, like);
    }
    let mut bytes: HashMap<u32, u32> = HashMap::default();
    for (&value, &size) in body.float_bytes.iter() {
        let top = root(&mut parent, value);
        let widest = bytes.entry(top).or_insert(0);
        *widest = (*widest).max(size);
    }
    let mut variables: HashMap<u32, u32> = HashMap::default();
    for phi in body.blocks.iter().flat_map(|block| block.phis.iter()) {
        if let Some(&size) = body.float_bytes.get(&phi.result) {
            let top = root(&mut parent, phi.result);
            let widest = variables.entry(top).or_insert(0);
            *widest = (*widest).max(size);
        }
    }
    bytes.extend(variables);
    let members: Vec<u32> = parent.keys().copied().collect();
    members
        .into_iter()
        .filter_map(|value| {
            let top = root(&mut parent, value);
            bytes.get(&top).filter(|&&size| size > 0).map(|&size| (value, size))
        })
        .collect()
}

/// The widest operand naming `reg` in `unit`.
fn widest_operand(
    unit: &[Arc<Insn>],
    reg: u32,
) -> Option<u32> {
    unit.iter()
        .filter_map(|one| one.what.as_ref())
        .flat_map(|what| what.dests.iter().chain(&what.sources))
        .flat_map(crate::model::ir::values)
        .filter(|held| held.value == reg)
        .map(|held| held.width)
        .max()
}

/// SPILL-ZEXT: the plain register copy `one` of the zero-extended `reg`, made
/// to move only the low `width` bytes, the whole of a value whose upper bytes
/// are zero: the copy then folds into a store or a load of the narrow cell,
/// and a copy out of it writes the dword form of its register, which zeroes
/// the upper half again. Any other instruction is returned as it is.
fn copy_at_width(
    tii: &dyn TargetInstrInfo,
    one: &Arc<Insn>,
    reg: u32,
    width: u32,
) -> Arc<Insn> {
    let Some(what) = one.what.as_ref() else { return Arc::clone(one) };
    let ([Loc::Held(dest)], [Loc::Held(source)]) = (what.dests.as_slice(), what.sources.as_slice()) else {
        return Arc::clone(one);
    };
    let of_reg = dest.value == reg || source.value == reg;
    let whole = dest.width >= width && source.width >= width && dest.offset == 0 && source.offset == 0;
    if one.group.is_some() || !tii.is_plain_move(what) || !of_reg || !whole {
        return Arc::clone(one);
    }
    let narrow = |held: &Held| Held { width, ..held.clone() };
    super::tii::_with(one, |made| {
        made.what = Some(Semantics {
            dests: vec![Loc::Held(narrow(dest))],
            sources: vec![Loc::Held(narrow(source))],
            ..what.clone()
        });
    })
}

/// Whether `one` writes only part of `reg` (its def narrower than the cell).
fn written_narrower(
    one: &Insn,
    reg: u32,
    width: u32,
) -> bool {
    one.what
        .as_ref()
        .is_some_and(
            |what| what.dests
                .iter()
                .any(
                    |loc| matches!(
                        loc,
                        Loc::Held(held) if held.value == reg && held.width < width
                    ),
                ),
        )
}

// Registers a spill worked out the interval of without making them.
#[cfg(test)]
thread_local! {
    static STRAY: std::cell::RefCell<Vec<u32>> = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    static NATIVE_UNITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Units spilled by `spillAroundUses`'s reload and spill on this thread, for
/// a test that spills write no plan of the old spiller.
pub fn native_units() -> usize {
    NATIVE_UNITS.with(std::cell::Cell::get)
}

impl InlineSpiller<'_> {
    /// The register that names the home `reg` is spilled to: the original's
    /// (or the home a hoist of its value was stored in), unless a value of that
    /// home is live where `range` is or meets it at a parallel copy; else its
    /// own.
    fn shared_key(
        &self,
        lis: &LiveIntervals,
        range: Option<&LiveRange>,
    ) -> u32 {
        let reg = self.reg;
        let key = self.keys.get(&reg).copied().unwrap_or(self.original);
        // Every sibling shares the original's slot, whatever the original's
        // values, as LLVM's do
        // (https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/InlineSpiller.cpp#L1466,
        // `StackSlot = VRM.getStackSlot(Original)`).
        let clear = range.is_none_or(|range| {
            self.homed
                .get(&key)
                .is_none_or(
                    |ranges| !ranges.iter().any(|(owner, one)| *owner != reg && Self::meet_at_group(lis, one, range)),
                )
        });
        if clear { key } else { reg }
    }

    /// Whether a value of `a` ends where one of `b` begins (or the reverse) at
    /// a parallel copy: the copy reads the old value and writes the new one
    /// at one index, which one cell cannot hold in turn.
    fn meet_at_group(
        lis: &LiveIntervals,
        a: &LiveRange,
        b: &LiveRange,
    ) -> bool {
        let meets = |from: &LiveRange, to: &LiveRange| {
            from.segments
                .iter()
                .any(
                    |end| to.segments
                        .iter()
                        .any(
                            |start| end.end == start.start
                                && lis
                                    .indexes
                                    .get_instruction_from_index(&end.end)
                                    .is_some_and(|key| lis.instr(key).group.is_some()),
                        ),
                )
        };
        meets(a, b) || meets(b, a)
    }

    /// Whether `reg` lives in an xmm register, from its class.
    fn is_xmm(
        &self,
        reg: u32,
    ) -> bool {
        self.tables.orders.borrow().get(&reg).and_then(|order| order.first()).is_some_and(|first| first.is_xmm())
    }

    /// Whether `reg` is an x87 value, from its class or, for a piece made by
    /// an edit that has no order of its own yet, from its width.
    fn is_float(
        &self,
        reg: u32,
        insns: &[Arc<Insn>],
    ) -> bool {
        self.tables.orders.borrow().get(&reg).is_some_and(|order| order.first() == Some(&RegId::MM0))
            || widest_operand(insns, reg) == Some(10)
    }

    /// `collectRegsToSpill` (InlineSpiller.cpp#L395): the register, then the
    /// snippets among its copies to a sibling: tiny ranges that only copy to or
    /// from it and have one other use, spilled with it. With the copies that
    /// are to be deleted.
    fn collect_regs_to_spill(
        &self,
        lis: &LiveIntervals,
        matrix: &LiveRegMatrix,
        reg: u32,
    ) -> (Vec<u32>, crate::support::hash::HashSet<InstrKey>) {
        let mut regs = vec![reg];
        let mut copies: crate::support::hash::HashSet<InstrKey> = Default::default();
        // Snippets all have the same original, so there can't be any for an
        // original register.
        if self.original == reg {
            return (regs, copies);
        }
        let mut seen: crate::support::hash::HashSet<InstrKey> = Default::default();
        let keys: Vec<InstrKey> =
            lis.operands(reg).iter().map(|operand| operand.instr).filter(|key| seen.insert(*key)).collect();
        for key in keys {
            let one = lis.instr(key);
            if one.group.is_some() {
                continue;
            }
            let Some((dst, src)) = one.copy_of() else { continue };
            let snip = if dst == reg {
                src
            } else if src == reg {
                dst
            } else {
                continue;
            };
            if snip == reg || matrix.vrm.get_original(snip) != self.original || !lis.has_interval(snip) {
                continue;
            }
            if !Self::is_snippet(lis, snip, reg) {
                continue;
            }
            copies.insert(key);
            if !regs.contains(&snip) {
                regs.push(snip);
            }
        }
        (regs, copies)
    }

    /// `isSnippet` (InlineSpiller.cpp#L326): `snip` lives in one block, has at
    /// most two values, and is named by copies to or from `reg` and one other
    /// instruction. DEVIATE D-B2: a load or store of the stack slot counts as
    /// that other instruction (the pin accepts them without counting).
    fn is_snippet(
        lis: &LiveIntervals,
        snip: u32,
        reg: u32,
    ) -> bool {
        let li = lis.get_interval(snip);
        if lis.interval_is_in_one_mbb(li).is_none() || li.range.get_num_val_nums() > 2 {
            return false;
        }
        let mut seen: crate::support::hash::HashSet<InstrKey> = Default::default();
        let mut other: Option<InstrKey> = None;
        for key in lis.operands(snip).iter().map(|operand| operand.instr).filter(|key| seen.insert(*key)) {
            // Allow copies to/from Reg.
            if lis
                .instr(key)
                .copy_of()
                .is_some_and(|(dst, src)| (dst == reg && src == snip) || (src == reg && dst == snip))
            {
                continue;
            }
            // Allow a single additional instruction.
            if other.is_some_and(|seen| seen != key) {
                return false;
            }
            other = Some(key);
        }
        true
    }

    /// A copy between two of the registers being spilled: one more snippet
    /// copy (`spillAroundUses`: "Found new snippet copy").
    fn snippet_copy_between(
        &self,
        lis: &LiveIntervals,
        key: InstrKey,
        regs: &[u32],
    ) -> bool {
        let one = lis.instr(key);
        one.group.is_none()
            && one.copy_of().is_some_and(|(dst, src)| dst != src && regs.contains(&dst) && regs.contains(&src))
    }

    /// The cell of the home all siblings share, as wide as `reg`'s accesses.
    fn home_cell(
        &mut self,
        reg: u32,
        def: &Arc<Insn>,
    ) -> Option<(crate::model::ir::Mem, bool)> {
        let float = self.is_float(reg, std::slice::from_ref(def));
        let width = if float {
            self.tables.float_bytes.borrow().get(&reg).copied().unwrap_or(8)
        } else {
            let known = self.tables.widths.borrow().get(&reg).copied().filter(|width| *width > 0);
            let whole = known.or_else(|| widest_operand(std::slice::from_ref(def), reg))?;
            self.cell_width(reg, whole)
        };
        Some((self.frame.cell(self.key, width).ok()?, float))
    }

    /// `coalesceStackAccess` (InlineSpiller.cpp#L936): `key` is a load of the
    /// register being spilled from the home, or a store of it to the home.
    /// The home holds the value already, so the access goes.
    fn coalesce_stack_access(
        &mut self,
        lis: &mut LiveIntervals,
        key: InstrKey,
        block: usize,
    ) -> bool {
        let Some(home) = self.frame.home(self.key) else { return false };
        let one = lis.instr(key);
        let Some(what) = one.what.as_ref() else { return false };
        let in_home = |place: &Loc| {
            matches!(
                place,
                Loc::Mem(cell) if cell.addr.is_some_and(|addr| addr.slot_home() == Some(home))
            )
        };
        let access = match (what.dests.as_slice(), what.sources.as_slice()) {
            ([Loc::Held(held)], [from]) if held.value == self.reg && in_home(from) && one.uses.is_empty() => true,
            ([into], [Loc::Held(held)]) if held.value == self.reg && in_home(into) && one.defines.is_empty() => true,
            _ => false,
        };
        if access {
            lis.remove_instr(block, key);
        }
        access
    }

    /// `spillAroundUses`' sibling copy cases (InlineSpiller.cpp#L1315): `key`
    /// is a copy between the register being spilled and a sibling. When it
    /// writes the register, `hoistSpillInsideBB` stores the sibling's value
    /// at its own definition and the copy goes (true). When it reads the
    /// register, the sibling's value is read from the home, so its later
    /// stores are redundant (`eliminateRedundantSpills`); the copy is then
    /// spilled as any read (false).
    fn sibling_copy(
        &mut self,
        lis: &mut LiveIntervals,
        matrix: &mut LiveRegMatrix,
        key: InstrKey,
        block: usize,
    ) -> bool {
        let one = Arc::clone(lis.instr(key));
        if one.group.is_some() {
            return false;
        }
        let Some((dst, src)) = one.copy_of() else { return false };
        // A copy of the program owns bytes of the object that its erasure
        // would leave unclaimed.
        let owns = one.covers.is_some_and(|(from, to)| from != to);
        let sibling = |reg: u32| reg != self.reg && matrix.vrm.get_original(reg) == self.original;
        let idx = lis.indexes.get_instruction_index(key);
        if dst == self.reg && sibling(src) && !owns {
            return self.hoist_spill_inside_bb(lis, matrix, key, src, block);
        }
        if src == self.reg && sibling(dst) && lis.has_interval(dst) {
            // This is a reload for a sib-reg copy. Drop spills downstream.
            self.keys.entry(dst).or_insert(self.key);
            if let Some(vni) = lis.get_interval(dst).range.get_vn_info_at(&idx.get_reg_slot(false)) {
                self.eliminate_redundant_spills(lis, matrix, dst, vni);
            }
        }
        false
    }

    /// `hoistSpillInsideBB` (InlineSpiller.cpp#L441): `copy` writes the
    /// register being spilled from `src`, which dies there and was defined in
    /// the same block. The spill of the copy's value is `src` stored right
    /// after its definition, which eases the register pressure between the
    /// two. The copy is dead: the value is already in the home.
    fn hoist_spill_inside_bb(
        &mut self,
        lis: &mut LiveIntervals,
        matrix: &mut LiveRegMatrix,
        copy: InstrKey,
        src: u32,
        block: usize,
    ) -> bool {
        let idx = lis.indexes.get_instruction_index(copy);
        if !lis.has_interval(src) || !lis.has_interval(self.original) {
            return false;
        }
        let (src_vni, killed) = {
            let range = &lis.get_interval(src).range;
            let Some(vni) = range.get_vn_info_at(&idx) else { return false };
            (vni, range.query(&idx).is_kill())
        };
        let def_block = lis.indexes.get_mbb_from_index(&src_vni.def());
        // The value of a phi is stored after the phis, a place this spiller
        // has no instruction for.
        if def_block != block || !killed || src_vni.is_phi_def() {
            return false;
        }
        let def_key = lis.defining_instr(&src_vni.def(), src);
        let def = Arc::clone(lis.instr(def_key));
        if def.group.is_some() {
            return false;
        }
        // The home must hold no other value where the source's is stored.
        let mut stored = LiveRange::new();
        let value = stored.get_next_value(src_vni.def());
        stored.merge_value_in_as_value(&lis.get_interval(src).range, &src_vni, &value);
        if self
            .homed
            .get(&self.key)
            .is_some_and(|ranges| ranges.iter().any(|(owner, one)| *owner != src && one.overlaps(&stored)))
        {
            return false;
        }
        let Some((cell, float)) = self.home_cell(src, &def) else { return false };
        // We are going to spill SrcVNI immediately after its def, so clear out
        // any later spills of the same value.
        self.eliminate_redundant_spills(lis, matrix, src, Rc::clone(&src_vni));
        // Insert spill without kill flag immediately after def.
        let store = if float {
            let at = def.covers.map_or(def.at, |covers| covers.0);
            crate::backend::floatassign::_stored(src, &cell, at)
        } else {
            self.tii.store_reg_to_stack_slot(&def, src, &cell)
        };
        lis.insert_instr_after(block, def_key, Arc::clone(&store));
        self.stores += 1;
        if !float {
            self.note_store(lis, &store, &cell, &def);
        }
        // `src` is stored in this home: it is spilled to it when it comes to
        // be.
        self.keys.entry(src).or_insert(self.key);
        self.homed.entry(self.key).or_default().push((src, stored));
        // This COPY is now dead, the value is already in the stack slot.
        self.dead.push(copy);
        true
    }

    /// `eliminateRedundantSpills` (InlineSpiller.cpp#L528): `reg`'s value
    /// `vni` is known to be on the stack. Remove any redundant spills of this
    /// value in `reg` and in sibling copies.
    fn eliminate_redundant_spills(
        &mut self,
        lis: &LiveIntervals,
        matrix: &LiveRegMatrix,
        reg: u32,
        vni: Vn,
    ) {
        let mut work: Vec<(u32, Vn)> = vec![(reg, vni)];
        let mut seen: crate::support::hash::HashSet<u32> = Default::default();
        while let Some((reg, vni)) = work.pop() {
            // Regs to spill are taken care of.
            if reg == self.reg || !seen.insert(reg) || !lis.has_interval(reg) {
                continue;
            }
            let li = lis.get_interval(reg);
            // Add all of VNI's live range to StackInt.
            self.merge_value(&li.range, &vni);
            // Find all spills and copies of VNI.
            let mut keys: Vec<InstrKey> = Vec::new();
            for operand in lis.operands(reg) {
                if operand.reads_reg && !keys.contains(&operand.instr) {
                    keys.push(operand.instr);
                }
            }
            for key in keys {
                let one = lis.instr(key);
                let idx = lis.indexes.get_instruction_index(key);
                if !li.range.get_vn_info_at(&idx).is_some_and(|at| Rc::ptr_eq(&at, &vni)) {
                    continue;
                }
                // Follow sibling copies down the dominator tree.
                if let Some((dst, from)) = one.copy_of().filter(|_| one.group.is_none()) {
                    if from == reg && matrix.vrm.get_original(dst) == self.original && lis.has_interval(dst) {
                        if let Some(dst_vni) = lis.get_interval(dst).range.get_vn_info_at(&idx.get_reg_slot(false)) {
                            work.push((dst, dst_vni));
                        }
                    }
                    continue;
                }
                // Erase spills.
                if one.spill_store && one.uses == [reg] && self.stores_home(one) {
                    self.dead.push(key);
                }
            }
        }
    }

    /// Whether `one` stores to the home the siblings share.
    fn stores_home(
        &self,
        one: &Insn,
    ) -> bool {
        let Some(home) = self.frame.home(self.key) else { return false };
        one.what
            .as_ref()
            .is_some_and(
                |what| matches!(
                    what.dests.as_slice(),
                    [Loc::Mem(cell)] if cell.addr.is_some_and(|addr| addr.slot_home() == Some(home))
                ),
            )
    }

    /// `addToMergeableSpills`: `store` writes the value of the original
    /// register to its home.
    fn note_store(
        &mut self,
        lis: &LiveIntervals,
        store: &Arc<Insn>,
        cell: &crate::model::ir::Mem,
        template: &Arc<Insn>,
    ) {
        let Some(home) = self.frame.home(self.key) else { return };
        if !lis.has_interval(self.original) {
            return;
        }
        self.originals.entry(home).or_insert_with(|| lis.get_interval(self.original).range.clone());
        self.stored.push(StoreRecord {
            key: store.id(),
            home,
            original: self.original,
            cell: cell.clone(),
            template: Arc::clone(template),
        });
    }

    /// `HoistSpillHelper::hoistAllSpills` (InlineSpiller.cpp#L1812): the stores
    /// of one value into one home are merged, then moved up the dominator tree
    /// to the colder blocks `run_hoist_spills` picks, each taking a sibling of
    /// the value that is live there as its source.
    fn hoist_all_spills(
        &mut self,
        lis: &mut LiveIntervals,
        matrix: &mut LiveRegMatrix,
        body: &LirBody,
    ) {
        use super::hoistspill::{Spill, Tree, run_hoist_spills};
        let records = std::mem::take(&mut self.stored);
        if records.is_empty() {
            return;
        }
        let mbfi = crate::liveness::blockfrequency::MachineBlockFrequencyInfo::of(body);
        // `Virt2SiblingsMap`: the registers each original was split into.
        let mut siblings: HashMap<u32, Vec<u32>> = HashMap::default();
        for (&reg, &original) in matrix.vrm.original_map() {
            if reg != original && lis.has_interval(reg) {
                siblings.entry(original).or_default().push(reg);
            }
        }
        for list in siblings.values_mut() {
            list.sort_unstable();
        }
        // Equal spills: one home, one value of the original.
        let mut groups: std::collections::BTreeMap<(i64, u32), (Vn, Vec<usize>)> = Default::default();
        for (at, record) in records.iter().enumerate() {
            if !lis.has_instr(record.key) {
                continue;
            }
            let Some(original) = self.originals.get(&record.home) else { continue };
            let idx = lis.indexes.get_instruction_index(record.key).get_reg_slot(false);
            let Some(value) = original.get_vn_info_at(&idx) else { continue };
            groups.entry((record.home, value.id())).or_insert_with(|| (value, Vec::new())).1.push(at);
        }
        let terminator = |lis: &LiveIntervals, block: usize| -> Option<Arc<Insn>> {
            lis.block_insns(block)
                .iter()
                .find(|one| {
                    one.what
                        .as_ref()
                        .is_some_and(|w| matches!(w.op, Operation::Jump | Operation::Branch | Operation::Return))
                })
                .cloned()
        };
        for ((home, _), (value, members)) in groups {
            let original = &self.originals[&home];
            let root = lis.indexes.get_mbb_from_index(&value.def());
            let spills: Vec<Spill> = members
                .iter()
                .map(|&at| {
                    let idx = lis.indexes.get_instruction_index(records[at].key);
                    Spill { id: at as u64, block: lis.indexes.get_mbb_from_index(&idx), order: idx.get_index() }
                })
                .collect();
            let cell_width = records[members[0]].cell.width;
            let entry = lis.cfg.entry;
            let idom = |block: usize| if block == entry { None } else { lis.dom.idom(block) };
            let freq = |block: usize| u128::from(mbfi.get_block_freq(block).get_frequency());
            let decided = {
                let tree = Tree { idom: &idom, blocks: lis.cfg.len(), freq: &freq };
                let lis_ref: &LiveIntervals = lis;
                let sibs = siblings.get(&records[members[0]].original);
                run_hoist_spills(&tree, root, &spills, &mut |block| {
                    // `isSpillCandBB`: a sibling is live at the last insert
                    // point.
                    let idx = match terminator(lis_ref, block) {
                        Some(term) => lis_ref.indexes.get_instruction_index(term.id()),
                        None => lis_ref.indexes.get_mbb_end_idx(block),
                    };
                    if idx < value.def() || original.get_vn_info_at(&idx).is_none_or(|one| one.id() != value.id()) {
                        return None;
                    }
                    // The store reads the sibling at the width of the cell: one
                    // named at another width sits in a register of another
                    // class. A zero-extended value's narrow cell takes the low
                    // bytes of its wider siblings (SPILL-ZEXT).
                    let narrow_cell = |sib: u32, width: Option<u32>| {
                        width.is_some_and(|width| width > cell_width)
                            && self.tables.zero_extended.borrow().contains(&sib)
                    };
                    let width_of = |sib: u32| {
                        let insns: Vec<Arc<Insn>> =
                            lis_ref.operands(sib).iter().map(|op| Arc::clone(lis_ref.instr(op.instr))).collect();
                        widest_operand(&insns, sib)
                    };
                    sibs?
                        .iter()
                        .copied()
                        .find(
                            |sib| lis_ref.get_interval(*sib).range.get_vn_info_at(&idx).is_some()
                                && (width_of(*sib) == Some(cell_width) || narrow_cell(*sib, width_of(*sib))),
                        )
                })
            };
            if llrm_support::env_flag!("LLRM_GREEDY_TRACE") {
                eprintln!(
                    "hoist-spills {}: home {home} {} equal spills, insert in {:?}, remove {}",
                    body.name,
                    spills.len(),
                    decided.insert.keys().collect::<Vec<_>>(),
                    decided.remove.len()
                );
            }
            if decided.insert.is_empty() && decided.remove.is_empty() {
                continue;
            }
            // Stack live range update.
            {
                let stack = self.stacks.entry(home).or_insert_with(LiveRange::new);
                let first = if stack.get_num_val_nums() > 0 {
                    stack.get_val_num_info(0)
                } else {
                    stack.get_next_value(value.def())
                };
                stack.merge_value_in_as_value(original, &value, &first);
            }
            // Insert the hoisted spills before the terminator.
            let (cell, template) = (records[members[0]].cell.clone(), Arc::clone(&records[members[0]].template));
            for (block, live) in &decided.insert {
                let before = terminator(lis, *block).map(|one| one.id());
                let store = self.tii.store_reg_to_stack_slot(&template, *live, &cell);
                lis.insert_instr_before(*block, before, store);
                self.stores += 1;
            }
            // Remove the redundant ones: the registers they read are cut back.
            let mut dead: Vec<InstrKey> = decided.remove.iter().map(|&at| records[at as usize].key).collect();
            self.stores = self.stores.saturating_sub(dead.len());
            while !dead.is_empty() {
                let round = std::mem::take(&mut dead);
                let mut again: Vec<(u32, RegId)> = Vec::new();
                for key in &round {
                    for &read in &lis.instr(*key).uses {
                        if lis.has_interval(read) && matrix.is_allocated(read) {
                            let phys = matrix.vrm.get_phys(read).expect("assigned");
                            matrix.unassign(lis.get_interval(read));
                            again.push((read, phys));
                        }
                    }
                }
                for def in lis.erase_dead_defs(&round) {
                    let one = lis.instr(def);
                    if one.covers.is_none_or(|(from, to)| from == to)
                        && (one.copy_of().is_some() || self.tii.remat_shape(one))
                    {
                        dead.push(def);
                    }
                }
                for (read, phys) in again {
                    if lis.has_interval(read) {
                        matrix.assign(lis.get_interval(read), phys);
                    }
                }
            }
        }
    }

    /// `StackInt->MergeValueInAsValue(range, vni, StackInt->getValNumInfo(0))`.
    fn merge_value(
        &mut self,
        range: &LiveRange,
        vni: &Vn,
    ) {
        let Some(home) = self.frame.home(self.key) else { return };
        let stack = self.stacks.entry(home).or_insert_with(LiveRange::new);
        let value =
            if stack.get_num_val_nums() > 0 { stack.get_val_num_info(0) } else { stack.get_next_value(vni.def()) };
        stack.merge_value_in_as_value(range, vni, &value);
    }

    /// `LiveRangeEdit::foldAsLoad`
    /// (<https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/LiveRangeEdit.cpp#L145>):
    /// a register with one definition, a load the target can fold, and one
    /// reader has the load folded into the reader; the load is returned,
    /// dead.
    ///
    /// A subset of the pin's test: only a load that reads no register
    /// (`allUsesAvailableAt` holds) and is invariant (`isSafeToMove` with a
    /// store assumed in between). Exit: loads that read a register.
    fn fold_as_load(
        &self,
        lis: &mut LiveIntervals,
        read: u32,
    ) -> Option<InstrKey> {
        let (mut def, mut user) = (None, None);
        for operand in lis.operands(read) {
            let slot = if operand.is_def { &mut def } else { &mut user };
            if slot.is_some_and(|seen| seen != operand.instr) {
                return None;
            }
            *slot = Some(operand.instr);
        }
        let (def, user) = (def?, user?);
        let load = Arc::clone(lis.instr(def));
        let what = load.what.as_ref()?;
        let [Loc::Mem(cell)] = what.sources.as_slice() else { return None };
        if !self.tii.can_fold_as_load(what) || !load.uses.is_empty() || !load.invariant() || load.volatile() {
            return None;
        }
        let reader = Arc::clone(lis.instr(user));
        if reader.defines.contains(&read) {
            return None;
        }
        let folded = self.tii.fold_memory_operand(&reader, read, cell)?;
        let block = lis.indexes.get_mbb_from_index(&lis.indexes.get_instruction_index(user));
        // The pin asks the value number's def instruction each time; our tables
        // hold what the body had at the start, so a copy folded into a
        // load is entered as a value to remake (its split pieces remake the
        // load).
        // Only a value this copy alone defines: one a tied instruction
        // redefines (`mov v, [h]; mulsd v, [k]`) is not the load
        // afterwards. DEVIATE REMAT-VN-1 x86 2027-03-10: the tables are
        // per register, the pin remakes per value number
        // (`getVNInfoAt`); this guard narrows them. A guard against a
        // miscompile (#11075), so it is not ablated. Reaches counted
        // 2026-12-10: 0 over the QB C modules, bench and run tests;
        // control `tests/run/qb/pow_stack_depth.bas` at -O1/-Os/-O2: 2
        // refused, 0 kept. Exit: answer from the reaching def by value number.
        let alone = |lis: &LiveIntervals, value: u32| {
            lis.operands(value).iter().all(|operand| !operand.is_def || operand.instr == user)
        };
        if self.tii.remat_shape(&folded) && folded.uses.is_empty() {
            let mut roots = self.tables.remat_roots.borrow_mut();
            for value in folded.defines.iter().filter(|value| alone(lis, **value)) {
                self.tables.remat.borrow_mut().insert(*value);
                roots.insert(*value, Arc::clone(&folded));
            }
        }
        lis.rewrite_instr(block, user, folded);
        Some(def)
    }

    /// `eliminateDeadDefs` over `DeadDefs`: the stores and copies go, and the
    /// ranges of what they read are cut back to their other reads. An
    /// assigned register that is cut back is unassigned first and queued
    /// again (`LRE_WillShrinkVirtReg`).
    fn eliminate_dead_defs(
        &mut self,
        lis: &mut LiveIntervals,
        matrix: &mut LiveRegMatrix,
        shrunk: &mut Vec<u32>,
    ) {
        let mut dead = std::mem::take(&mut self.dead);
        dead.sort_unstable();
        dead.dedup();
        while !dead.is_empty() {
            let round = std::mem::take(&mut dead);
            for key in &round {
                for &read in &lis.instr(*key).uses {
                    if read != self.reg && lis.has_interval(read) && matrix.is_allocated(read) {
                        matrix.unassign(lis.get_interval(read));
                        shrunk.push(read);
                    }
                }
            }
            let sources: Vec<u32> = round.iter().flat_map(|key| lis.instr(*key).uses.clone()).collect();
            let erased = lis.erase_dead_defs(&round);
            for read in sources {
                if read != self.reg
                    && lis.has_interval(read)
                    && let Some(load) = self.fold_as_load(lis, read)
                {
                    dead.push(load);
                }
            }
            for def in erased {
                let one = lis.instr(def);
                // An instruction of the program owns bytes of the object that
                // an erased one would leave unclaimed.
                if one.covers.is_none_or(|(from, to)| from == to)
                    && (one.copy_of().is_some() || self.tii.remat_shape(one))
                {
                    dead.push(def);
                }
            }
        }
    }
}

impl InlineSpiller<'_> {
    /// `reMaterializeAll` (InlineSpiller.cpp#L834) walks `RegsToSpill`, the
    /// register and its snippets: a snippet that `reg` copies into has its
    /// one other use made again from the original's definition (folded into
    /// that use where it can be), and its copy dies. A snippet the allocator
    /// placed leaves its register.
    fn rematerialize_snippets(
        &mut self,
        lis: &mut LiveIntervals,
        matrix: &mut LiveRegMatrix,
        vrai: &mut crate::liveness::calcspillweights::VirtRegAuxInfo<'_>,
        shrunk: &mut Vec<u32>,
        reg: u32,
        new_vregs: &mut Vec<u32>,
    ) {
        let (regs, _) = self.collect_regs_to_spill(lis, matrix, reg);
        for snip in regs.into_iter().skip(1) {
            let copied_from_reg =
                lis.operands(snip).iter().filter(|operand| operand.is_def).all(|operand| {
                    lis.instr(operand.instr).copy_of().is_some_and(|(dst, src)| dst == snip && src == reg)
                });
            if !copied_from_reg {
                continue;
            }
            let interval = lis.get_interval(snip).clone();
            let Some(made) = self.rematerialize_all(lis, snip, vrai) else { continue };
            if matrix.is_allocated(snip) {
                matrix.unassign(&interval);
            }
            let mut delegate = NoDelegate;
            let mut edit = LiveRangeEdit::new(snip, &mut delegate);
            let first = new_vregs.len();
            for value in made {
                edit.create_from(lis, &mut matrix.vrm, value, snip);
                let mut li = lis.compute_virt_reg_interval(value);
                vrai.calculate_spill_weight_and_hint(&mut li, lis);
                lis.insert_interval(li);
                new_vregs.push(value);
            }
            self.eliminate_dead_defs(lis, matrix, shrunk);
            edit.erase_virt_reg(lis, snip);
            self.recomputed(lis, &new_vregs[first..]);
        }
    }

    /// `Edit->calculateRegClassAndHint`'s `recomputeRegClass` for `made`.
    fn recomputed(
        &self,
        lis: &LiveIntervals,
        made: &[u32],
    ) {
        if let Some(reclass) = &self.reclass {
            reclass(lis, made);
        }
    }
}

impl Spiller for InlineSpiller<'_> {
    fn spill(
        &mut self,
        ctx: SpillContext<'_, '_>,
        reg: u32,
        new_vregs: &mut Vec<u32>,
    ) {
        let SpillContext { lis, matrix, vrai, shrunk } = ctx;
        self.spilled.push(reg);
        if self.rfp.is_empty() {
            self.rfp = matrix.tri().regs.rfp_registers().to_vec();
        }
        #[cfg(test)]
        crate::liveness::liveintervals::COMPUTED.with(|one| one.borrow_mut().clear());
        let first_new = new_vregs.len();
        // Bisection aid: only the first N spills are written inline.
        if llrm_support::env_var("LLRM_GREEDY_SPILLS")
            .and_then(|n| n.to_str()?.parse::<usize>().ok())
            .is_some_and(|n| self.spilled.len() > n)
        {
            self.failed = true;
            return;
        }
        // Share a stack slot among all descendants of Original.
        self.original = matrix.vrm.get_original(reg);
        self.reg = reg;
        // The cell is as wide as the widest access anywhere in the function: a
        // unit asks for the width of its own accesses only, and a narrow cell
        // made by the first would be written whole by a wider one.
        let mut delegate = NoDelegate;
        let mut edit = LiveRangeEdit::new(reg, &mut delegate);
        let range = lis.has_interval(reg).then(|| lis.get_interval(reg).range.clone());
        self.rematerialize_snippets(lis, matrix, vrai, shrunk, reg, new_vregs);
        // Its snippets made again, a register nothing reads any more has only
        // dead definitions left: no slot.
        if lis.has_interval(reg)
            && lis.operands(reg).iter().all(|operand| {
                let one = lis.instr(operand.instr);
                operand.is_def
                    && !operand.reads_reg
                    && one.defines == [reg]
                    && (one.copy_of().is_some() || self.tii.remat_shape(one))
            })
        {
            let defs: Vec<InstrKey> = lis.operands(reg).iter().map(|operand| operand.instr).collect();
            self.dead.extend(defs);
            self.eliminate_dead_defs(lis, matrix, shrunk);
            let mut delegate = NoDelegate;
            LiveRangeEdit::new(reg, &mut delegate).erase_virt_reg(lis, reg);
            return;
        }
        if let Some(made) = self.rematerialize_all(lis, reg, vrai) {
            for value in made {
                edit.create_from(lis, &mut matrix.vrm, value, reg);
                let mut li = lis.compute_virt_reg_interval(value);
                vrai.calculate_spill_weight_and_hint(&mut li, lis);
                lis.insert_interval(li);
                new_vregs.push(value);
            }
            self.eliminate_dead_defs(lis, matrix, shrunk);
            edit.erase_virt_reg(lis, reg);
            self.recomputed(lis, &new_vregs[first_new..]);
            return;
        }
        // `collectRegsToSpill`: the register, then its snippets.
        let (regs, mut snippet_copies) = self.collect_regs_to_spill(lis, matrix, reg);
        self.key = self.shared_key(lis, range.as_ref());
        self.fit_cell_to(lis, &regs, reg);
        if let Some(range) = &range {
            self.homed.entry(self.key).or_default().push((reg, range.clone()));
        }
        self.keys.insert(reg, self.key);
        let known = self.tables.widths.borrow().get(&reg).copied().filter(|width| *width > 0);
        if let Some(width) = known {
            // An x87 value's cell is its float type's, not the register's ten
            // bytes (D-RFP1): every access of it is that wide, and the first
            // cell made fixes the slot.
            let width = if self.is_float(reg, &[]) {
                self.tables.float_bytes.borrow().get(&reg).copied().unwrap_or(width)
            } else {
                self.cell_width(reg, width)
            };
            if self.frame.cell(self.key, width).is_err() {
                self.failed = true;
                return;
            }
        }
        // A snippet the allocator placed leaves its register while its interval
        // is as the union holds it (`LRE_CanEraseVirtReg`).
        let placed: Vec<u32> = regs.iter().copied().skip(1).filter(|one| matrix.is_allocated(*one)).collect();
        for &one in &placed {
            let interval = lis.get_interval(one).clone();
            matrix.unassign(&interval);
        }
        // Update LiveStacks now that we are committed to spilling.
        for &one in &regs {
            if one != reg && lis.has_interval(one) {
                let snippet = lis.get_interval(one).range.clone();
                self.homed.entry(self.key).or_default().push((one, snippet.clone()));
                self.keys.insert(one, self.key);
                self.merged(&snippet);
            }
        }
        if let Some(range) = &range {
            self.merged(range);
        }
        for &one in &regs {
            self.reg = one;
            for (block, members) in Self::units(lis, one) {
                if let [key] = members[..] {
                    // Ignore copies to/from snippets. We'll delete them.
                    if snippet_copies.contains(&key) {
                        continue;
                    }
                    if self.snippet_copy_between(lis, key, &regs) {
                        snippet_copies.insert(key);
                        continue;
                    }
                    if self.coalesce_stack_access(lis, key, block) || self.sibling_copy(lis, matrix, key, block) {
                        continue;
                    }
                }
                let Some(fresh) = self.spill_unit(lis, one, block, &members) else {
                    self.failed = true;
                    return;
                };
                for value in fresh {
                    edit.create_from(lis, &mut matrix.vrm, value, one);
                    let mut li = lis.compute_virt_reg_interval(value);
                    vrai.calculate_spill_weight_and_hint(&mut li, lis);
                    lis.insert_interval(li);
                    new_vregs.push(value);
                }
            }
        }
        self.reg = reg;
        // Hoisted spills may cause dead code.
        self.eliminate_dead_defs(lis, matrix, shrunk);
        // Finally delete the SnippetCopies.
        for &one in &regs {
            let mut seen = crate::support::hash::HashSet::default();
            let left: Vec<InstrKey> =
                lis.operands(one).iter().map(|operand| operand.instr).filter(|key| seen.insert(*key)).collect();
            for key in left {
                assert!(snippet_copies.contains(&key), "Remaining use wasn't a snippet copy");
                let block = lis.indexes.get_mbb_from_index(&lis.indexes.get_instruction_index(key));
                lis.remove_instr(block, key);
            }
        }
        // Delete all spilled registers.
        for &one in regs.iter().skip(1) {
            // `LRE_CanEraseVirtReg`: a snippet the allocator placed goes; one
            // in the queue is only cleared, and the allocator
            // erases it when it dequeues it.
            if placed.contains(&one) {
                edit.erase_virt_reg(lis, one);
            } else {
                lis.interval_mut(one).range.clear();
            }
        }
        edit.erase_virt_reg(lis, reg);
        self.recomputed(lis, &new_vregs[first_new..]);
        if let Some(range) = &range {
            self.merged(range);
        }
        #[cfg(test)]
        {
            let made = &new_vregs[first_new..];
            let computed = crate::liveness::liveintervals::COMPUTED.with(|one| std::mem::take(&mut *one.borrow_mut()));
            STRAY.with(|stray| stray.borrow_mut().extend(computed.into_iter().filter(|value| !made.contains(value))));
        }
        let _ = first_new;
    }

    fn counts(&self) -> (usize, usize, usize) {
        (self.reloads, self.stores, self.folded)
    }

    fn failed(&self) -> bool {
        self.failed
    }

    fn hoist_spills(
        &mut self,
        lis: &mut LiveIntervals,
        matrix: &mut LiveRegMatrix,
        body: &LirBody,
    ) {
        self.hoist_all_spills(lis, matrix, body);
    }

    fn stacked(&mut self) {
        // Read now, while the numbers are the entries' own.
        let mut found: Vec<(i64, Vec<(i64, i64)>)> = self
            .stacks
            .iter()
            .map(|(home, range)| {
                (
                    *home,
                    range
                        .segments
                        .iter()
                        .map(|s| (i64::from(s.start.get_index()), i64::from(s.end.get_index())))
                        .collect(),
                )
            })
            .collect();
        found.sort_by_key(|one| one.0);
        self.frame.set_stacks(found.into_iter().collect());
    }

    fn recorded(&self) -> Vec<u32> {
        self.spilled.clone()
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::backend::classes::RegisterClasses;
    use crate::backend::frame::{Frame, FrameInfo};
    use crate::greedy::matrix::NoFixed;
    use crate::greedy::virtregmap::RegisterInfo;
    use crate::liveness::calcspillweights::{SpillWeightEnv, VirtRegAuxInfo};
    use crate::liveness::slotindex::SlotIndex;
    use crate::model::ir::{Addr, Mem, Space};
    use crate::model::lir::LirBlock;
    use crate::support::hash::IndexMap;

    struct Env;

    impl SpillWeightEnv for Env {
        fn block_freq_relative_to_entry(
            &self,
            _block: usize,
        ) -> f32 {
            1.0
        }

        fn is_loop_exiting(
            &self,
            _block: usize,
        ) -> bool {
            false
        }

        fn copy_of(
            &self,
            instr: &Insn,
        ) -> Option<(u32, u32)> {
            instr.copy_of()
        }

        fn pinned(
            &self,
            _reg: u32,
        ) -> Option<RegId> {
            None
        }

        fn is_rematerializable(
            &self,
            _instr: &Insn,
        ) -> bool {
            false
        }

        fn reg_mask_slots(&self) -> Vec<SlotIndex> {
            Vec::new()
        }

        fn spill_weight_scale(
            &self,
            _reg: u32,
        ) -> f32 {
            1.0
        }

        fn is_allocatable(
            &self,
            _reg: RegId,
        ) -> bool {
            true
        }
    }

    fn x87(
        at: i64,
        op: Operation,
        name: &str,
        dests: Vec<Loc>,
        sources: Vec<Loc>,
        defines: Vec<u32>,
        uses: Vec<u32>,
    ) -> Arc<Insn> {
        let what = Semantics { name: Some(name.into()), dests, sources, ..Semantics::new(op) };
        // A copy made by a split claims no bytes.
        let covers = if op == Operation::Move { (at, at) } else { (at, at + 1) };
        Arc::new(Insn::new(at, Some(covers), Some(what), defines, uses))
    }

    fn held(value: u32) -> Loc {
        Loc::Held(Held { value, width: 10, offset: 0 })
    }

    /// An ISA whose spill, reload and copy forms are not x86's `mov`: the
    /// rest is x86's, which this test does not exercise.
    struct Renamed<'a>(crate::greedy::tii::X86InstrInfo<'a>);

    fn renamed(
        beside: &Insn,
        made: Arc<Insn>,
        name: &str,
    ) -> Arc<Insn> {
        let _ = beside;
        crate::greedy::tii::_with(&made, |one| {
            if let Some(what) = one.what.as_mut() {
                what.name = Some(name.into());
            }
        })
    }

    impl TargetInstrInfo for Renamed<'_> {
        fn stores_lanes(&self) -> bool {
            true
        }

        fn is_plain_move(
            &self,
            what: &Semantics,
        ) -> bool {
            what.op == Operation::Move && what.name.as_deref() == Some("cp")
        }

        fn copy_semantics(
            &self,
            to: u32,
            from: u32,
            width: u32,
        ) -> Semantics {
            Semantics { name: Some("cp".into()), ..self.0.copy_semantics(to, from, width) }
        }

        fn remat_shape(
            &self,
            one: &Insn,
        ) -> bool {
            self.0.remat_shape(one)
        }

        fn is_trivially_re_materializable(
            &self,
            def: &Insn,
            invariant: bool,
        ) -> bool {
            self.0.is_trivially_re_materializable(def, invariant)
        }

        fn argument_loads(
            &self,
            body: &LirBody,
        ) -> std::collections::BTreeSet<u32> {
            self.0.argument_loads(body)
        }

        fn fold_memory_operand(
            &self,
            one: &Arc<Insn>,
            reg: u32,
            cell: &Mem,
        ) -> Option<Arc<Insn>> {
            self.0.fold_memory_operand(one, reg, cell)
        }

        fn fold_memory_operand_classed(
            &self,
            one: &Arc<Insn>,
            reg: u32,
            cell: &Mem,
            xmm: &dyn Fn(u32) -> bool,
        ) -> Option<Arc<Insn>> {
            self.0.fold_memory_operand_classed(one, reg, cell, xmm)
        }

        fn fold_copy_member(
            &self,
            one: &Insn,
            values: &std::collections::BTreeSet<u32>,
            frame: &mut dyn FrameInfo,
            home: &dyn Fn(u32) -> u32,
        ) -> Result<Option<Arc<Insn>>, crate::backend::allocresult::Error> {
            self.0.fold_copy_member(one, values, frame, home)
        }

        fn load_reg_from_stack_slot(
            &self,
            beside: &Insn,
            into: u32,
            cell: &Mem,
        ) -> Arc<Insn> {
            renamed(beside, self.0.load_reg_from_stack_slot(beside, into, cell), "ld.slot")
        }

        fn store_reg_to_stack_slot(
            &self,
            beside: &Insn,
            out_of: u32,
            cell: &Mem,
        ) -> Arc<Insn> {
            renamed(beside, self.0.store_reg_to_stack_slot(beside, out_of, cell), "st.slot")
        }

        fn needs_data_group(
            &self,
            one: &Insn,
        ) -> bool {
            self.0.needs_data_group(one)
        }
    }

    /// The spiller wrote `mov` for every spill and reload whatever the target
    /// was: an ISA with other forms got x86's. The allocator must ask the
    /// target's instruction info for them.
    #[test]
    fn test_a_spill_and_a_reload_are_the_targets_forms() {
        let word = |value: u32| Loc::Held(Held { value, width: 2, offset: 0 });
        let imm = |value| Loc::Imm(crate::model::ir::Imm { value, width: 2, address: None });
        let based = Loc::Mem(Mem { base: Some(Held { value: 1, width: 2, offset: 0 }), ..Mem::new(None, 2) });
        let op = |at, op, name, dests, sources, defines: Vec<u32>, uses: Vec<u32>| {
            let what = Semantics { name: Some(name).map(Into::into), dests, sources, ..Semantics::new(op) };
            Arc::new(Insn::new(at, Some((at, at + 1)), Some(what), defines, uses))
        };
        // `v1` is read as an address base, which refuses a fold: it must
        // reload.
        let insns = vec![
            op(0, Operation::Binary, "add", vec![word(1)], vec![imm(1)], vec![1], vec![]),
            op(1, Operation::Binary, "add", vec![word(3)], vec![imm(2)], vec![3], vec![]),
            op(2, Operation::Move, "mov", vec![word(2)], vec![based], vec![2], vec![1]),
            op(3, Operation::Binary, "add", vec![word(4)], vec![word(2), word(3)], vec![4], vec![2, 3]),
        ];
        let body =
            LirBody::new("forms", 0, vec![LirBlock::new(0, insns).into()], IndexMap::default(), IndexMap::default());
        let mut lis = LiveIntervals::new(&body);
        for value in 1..=4 {
            let li = lis.compute_virt_reg_interval(value);
            lis.insert_interval(li);
        }
        let mut matrix = LiveRegMatrix::new(RegisterInfo::new(Regs(&llrm_x86_m16::REGISTER_INFO)), Box::new(NoFixed));
        let mut frame = Frame::new(0);
        let classes = RegisterClasses::m16();
        let tii = Renamed(crate::greedy::tii::X86InstrInfo {
            bits: 16,
            classes: &classes,
            basic_semantics: false,
            address_reference_milliweight: 3000,
            fold_spill: None,
            folds_subreg_spills: false,
        });
        let tables = Rc::new(Tables::default());
        for value in 1..=4 {
            tables.orders.borrow_mut().insert(value, vec![RegId::EBX, RegId::ESI]);
            tables.widths.borrow_mut().insert(value, 2);
        }
        let order_of = |_: u32| vec![RegId::EBX, RegId::ESI];
        let mut spiller = InlineSpiller::new(&mut frame, &tii, Regs(&llrm_x86_m16::REGISTER_INFO), &order_of, tables);
        let (env, original) = (Env, Default::default());
        let mut vrai = VirtRegAuxInfo::new(&env, &original);
        let (mut shrunk, mut made) = (Vec::new(), Vec::new());
        let ctx = SpillContext { lis: &mut lis, matrix: &mut matrix, vrai: &mut vrai, shrunk: &mut shrunk };
        spiller.spill(ctx, 1, &mut made);
        let after: Vec<_> = lis
            .block_insns(0)
            .iter()
            .map(|one| (one.what.as_ref().and_then(|w| w.name.clone()), one.spill_store, one.spill_reload))
            .collect();
        let slot = |flag: fn(&Insn) -> bool, name: &str| {
            lis.block_insns(0)
                .iter()
                .any(|one| flag(one) && one.what.as_ref().and_then(|w| w.name.as_deref()) == Some(name))
        };
        assert!(slot(|one| one.spill_store, "st.slot"), "the spill is the target's store: {after:?}");
        assert!(slot(|one| one.spill_reload, "ld.slot"), "the reload is the target's load: {after:?}");
    }

    /// `plain_copy_source` read the name `mov`, so a target's own copy was
    /// no copy to the spiller.
    #[test]
    fn test_a_copy_is_what_the_target_says() {
        let classes = RegisterClasses::m16();
        let tii = Renamed(crate::greedy::tii::X86InstrInfo {
            bits: 16,
            classes: &classes,
            basic_semantics: false,
            address_reference_milliweight: 3000,
            fold_spill: None,
            folds_subreg_spills: false,
        });
        let copy = |name: &str| x87(0, Operation::Move, name, vec![held(2)], vec![held(1)], vec![2], vec![1]);
        assert_eq!(tii.copy_source(&copy("cp")), Some(1));
        assert_eq!(tii.copy_source(&copy("mov")), None, "x86's name is not this target's copy");
    }

    /// `%2` is a copy of `%1`, which dies there, and `%2` is spilled:
    /// `hoistSpillInsideBB` stores `%1` where it is defined and the copy goes.
    /// The spill stored `%2` after the copy into a home of its own, so every
    /// piece of a split value paid its own store: f9's nine live doubles
    /// stored ten times where the pin stores seven.
    #[test]
    fn test_the_spill_of_a_sibling_copy_stores_its_source_at_the_definition() {
        let global = Loc::Mem(Mem::new(Some(Addr::new(Space::Segment, 0)), 8));
        let insns = vec![
            x87(0, Operation::FloatLoad, "fld", vec![held(1)], vec![global.clone()], vec![1], vec![]),
            x87(1, Operation::Move, "mov", vec![held(2)], vec![held(1)], vec![2], vec![1]),
            x87(2, Operation::FloatArith, "fmul", vec![held(3)], vec![held(2), held(2)], vec![3], vec![2]),
            x87(3, Operation::FloatStore, "fstp", vec![global], vec![held(3)], vec![], vec![3]),
        ];
        let body =
            LirBody::new("hoist", 0, vec![LirBlock::new(0, insns).into()], IndexMap::default(), IndexMap::default());
        let mut lis = LiveIntervals::new(&body);
        for value in 1..=3 {
            let li = lis.compute_virt_reg_interval(value);
            lis.insert_interval(li);
        }
        let mut matrix = LiveRegMatrix::new(RegisterInfo::new(Regs(&llrm_x86_m16::REGISTER_INFO)), Box::new(NoFixed));
        matrix.vrm.set_is_split_from_reg(2, 1);
        let mut frame = Frame::new(0);
        let classes = RegisterClasses::m16();
        let tii = super::super::tii::X86InstrInfo {
            bits: 16,
            classes: &classes,
            basic_semantics: false,
            address_reference_milliweight: 3000,
            fold_spill: None,
            folds_subreg_spills: false,
        };
        let tables = Rc::new(Tables::default());
        for value in 1..=3 {
            tables.orders.borrow_mut().insert(value, vec![RegId::MM0]);
            tables.float_bytes.borrow_mut().insert(value, 8);
            tables.widths.borrow_mut().insert(value, 10);
        }
        let order_of = |_: u32| Vec::new();
        let mut spiller = InlineSpiller::new(&mut frame, &tii, Regs(&llrm_x86_m16::REGISTER_INFO), &order_of, tables);
        let (env, original) = (Env, Default::default());
        let mut vrai = VirtRegAuxInfo::new(&env, &original);
        let (mut shrunk, mut made) = (Vec::new(), Vec::new());
        let ctx = SpillContext { lis: &mut lis, matrix: &mut matrix, vrai: &mut vrai, shrunk: &mut shrunk };
        spiller.spill(ctx, 2, &mut made);
        let stores = |lis: &LiveIntervals| -> Vec<usize> {
            let all = lis.block_insns(0);
            (0..all.len()).filter(|at| all[*at].spill_store).collect()
        };
        let after = lis.block_insns(0);
        let at = stores(&lis);
        assert_eq!(at.len(), 1, "stores of the home: {after:?}");
        // The source is a snippet of the copy (`collectRegsToSpill`), so it is
        // spilled with it: its definition is stored, the copy is deleted.
        assert_eq!(after[at[0]].uses, after[0].defines, "the source is stored, not the copy: {after:?}");
        assert_eq!(at[0], 1, "right after the source's definition: {after:?}");
        assert!(after.iter().all(|one| one.copy_of().is_none()), "the copy is dead: {after:?}");
        assert!(lis.get_interval(1).range.empty(), "the source went with it (cleared for the queue to drop)");
        drop(spiller);
        assert_eq!(frame.slots.len(), 1, "one home: {:?}", frame.slots);
    }

    /// `%3` is a snippet of `%2`: a copy of it that one instruction reads. The
    /// pin spills them together and deletes the copy (`collectRegsToSpill`),
    /// so the reader takes the home. Without it the copy stayed, reading a
    /// reload of `%2`, and the snippet was a register of its own to place.
    #[test]
    fn test_a_snippet_copy_is_deleted_with_the_spill_of_its_source() {
        let global = Loc::Mem(Mem::new(Some(Addr::new(Space::Segment, 0)), 8));
        let insns = vec![
            x87(0, Operation::FloatLoad, "fld", vec![held(2)], vec![global.clone()], vec![2], vec![]),
            x87(1, Operation::Move, "mov", vec![held(3)], vec![held(2)], vec![3], vec![2]),
            x87(2, Operation::FloatArith, "fmul", vec![held(4)], vec![held(3), held(3)], vec![4], vec![3]),
            x87(3, Operation::FloatArith, "fadd", vec![held(5)], vec![held(2), held(4)], vec![5], vec![2, 4]),
            x87(4, Operation::FloatStore, "fstp", vec![global], vec![held(5)], vec![], vec![5]),
        ];
        let body =
            LirBody::new("snippet", 0, vec![LirBlock::new(0, insns).into()], IndexMap::default(), IndexMap::default());
        let mut lis = LiveIntervals::new(&body);
        for value in 2..=5 {
            let li = lis.compute_virt_reg_interval(value);
            lis.insert_interval(li);
        }
        let mut matrix = LiveRegMatrix::new(RegisterInfo::new(Regs(&llrm_x86_m16::REGISTER_INFO)), Box::new(NoFixed));
        matrix.vrm.set_is_split_from_reg(2, 1);
        matrix.vrm.set_is_split_from_reg(3, 1);
        let mut frame = Frame::new(0);
        let classes = RegisterClasses::m16();
        let tii = super::super::tii::X86InstrInfo {
            bits: 16,
            classes: &classes,
            basic_semantics: false,
            address_reference_milliweight: 3000,
            fold_spill: None,
            folds_subreg_spills: false,
        };
        let tables = Rc::new(Tables::default());
        for value in 1..=5 {
            tables.orders.borrow_mut().insert(value, vec![RegId::MM0]);
            tables.float_bytes.borrow_mut().insert(value, 8);
            tables.widths.borrow_mut().insert(value, 10);
        }
        let order_of = |_: u32| Vec::new();
        let mut spiller = InlineSpiller::new(&mut frame, &tii, Regs(&llrm_x86_m16::REGISTER_INFO), &order_of, tables);
        let (env, original) = (Env, Default::default());
        let mut vrai = VirtRegAuxInfo::new(&env, &original);
        let (mut shrunk, mut made) = (Vec::new(), Vec::new());
        let ctx = SpillContext { lis: &mut lis, matrix: &mut matrix, vrai: &mut vrai, shrunk: &mut shrunk };
        spiller.spill(ctx, 2, &mut made);
        let after = lis.block_insns(0);
        assert!(after.iter().all(|one| one.copy_of().is_none()), "the snippet copy is gone: {after:?}");
        assert!(after.iter().all(|one| !one.uses.contains(&3) && !one.defines.contains(&3)), "no %3 left: {after:?}");
    }

    /// A copy of a spilled zero idiom (`xorps v, v`) takes the idiom in place,
    /// and kept its sources naming the spilled value: the folded copy read a
    /// value with no register, and the rewriter refused
    /// (float_offset_select_branch x86_64 -O1, "value#26 has no register").
    #[test]
    fn test_a_copy_of_a_spilled_zero_idiom_reads_no_spilled_value() {
        let zero = |value| Loc::Held(Held { value, width: 4, offset: 0 });
        let global = Loc::Mem(Mem::new(Some(Addr::new(Space::Segment, 0)), 4));
        let insns = vec![
            x87(0, Operation::Binary, "xorps", vec![zero(2)], vec![zero(2), zero(2)], vec![2], vec![]),
            x87(1, Operation::Move, "mov", vec![zero(3)], vec![zero(2)], vec![3], vec![2]),
            x87(2, Operation::Move, "mov", vec![global], vec![zero(3)], vec![], vec![3]),
        ];
        let body =
            LirBody::new("zero", 0, vec![LirBlock::new(0, insns).into()], IndexMap::default(), IndexMap::default());
        let mut lis = LiveIntervals::new(&body);
        for value in 2..=3 {
            let li = lis.compute_virt_reg_interval(value);
            lis.insert_interval(li);
        }
        let mut matrix = LiveRegMatrix::new(RegisterInfo::new(Regs(&llrm_x86_m16::REGISTER_INFO)), Box::new(NoFixed));
        let mut frame = Frame::new(0);
        let classes = RegisterClasses::m16();
        let tii = super::super::tii::X86InstrInfo {
            bits: 16,
            classes: &classes,
            basic_semantics: false,
            address_reference_milliweight: 3000,
            fold_spill: None,
            folds_subreg_spills: false,
        };
        let tables = Rc::new(Tables::default());
        tables.remat.borrow_mut().insert(2);
        for value in 2..=3 {
            tables.orders.borrow_mut().insert(value, vec![RegId::XMM0]);
            tables.widths.borrow_mut().insert(value, 4);
        }
        let order_of = |_: u32| Vec::new();
        let mut spiller = InlineSpiller::new(&mut frame, &tii, Regs(&llrm_x86_m16::REGISTER_INFO), &order_of, tables);
        let (env, original) = (Env, Default::default());
        let mut vrai = VirtRegAuxInfo::new(&env, &original);
        let (mut shrunk, mut made) = (Vec::new(), Vec::new());
        let ctx = SpillContext { lis: &mut lis, matrix: &mut matrix, vrai: &mut vrai, shrunk: &mut shrunk };
        spiller.spill(ctx, 2, &mut made);
        let after = lis.block_insns(0);
        let names_two = |one: &Insn| {
            one.what.as_ref().is_some_and(|what| {
                what.sources.iter().chain(&what.dests).any(|loc| matches!(loc, Loc::Held(held) if held.value == 2))
            })
        };
        assert!(after.iter().any(|one| one.defines == [3]), "premise: %3 is still made: {after:?}");
        assert!(!after.iter().any(|one| names_two(one)), "no instruction names the spilled %2: {after:?}");
    }

    /// A spilled `float` took a ten-byte slot (the register's width) while
    /// every access of it was four bytes: x87rotate at -Os m16 spaced nine
    /// spills ten bytes apart (enter 98 against 58), and x87_loop_carried at
    /// m32 pushed five spill accesses past disp8.
    #[test]
    fn test_a_spilled_float_takes_a_slot_of_its_type_not_ten_bytes() {
        let global = Loc::Mem(Mem::new(Some(Addr::new(Space::Segment, 0)), 4));
        let insns = vec![
            x87(0, Operation::FloatLoad, "fld", vec![held(2)], vec![global.clone()], vec![2], vec![]),
            x87(1, Operation::FloatArith, "fmul", vec![held(3)], vec![held(2), held(2)], vec![3], vec![2]),
            x87(2, Operation::FloatArith, "fadd", vec![held(4)], vec![held(2), held(3)], vec![4], vec![2, 3]),
            x87(3, Operation::FloatStore, "fstp", vec![global], vec![held(4)], vec![], vec![4]),
        ];
        let body =
            LirBody::new("slot", 0, vec![LirBlock::new(0, insns).into()], IndexMap::default(), IndexMap::default());
        let mut lis = LiveIntervals::new(&body);
        for value in 2..=4 {
            let li = lis.compute_virt_reg_interval(value);
            lis.insert_interval(li);
        }
        let mut matrix = LiveRegMatrix::new(RegisterInfo::new(Regs(&llrm_x86_m16::REGISTER_INFO)), Box::new(NoFixed));
        let mut frame = Frame::new(0);
        let classes = RegisterClasses::m16();
        let tii = super::super::tii::X86InstrInfo {
            bits: 16,
            classes: &classes,
            basic_semantics: false,
            address_reference_milliweight: 3000,
            fold_spill: None,
            folds_subreg_spills: false,
        };
        let tables = Rc::new(Tables::default());
        for value in 2..=4 {
            tables.orders.borrow_mut().insert(value, vec![RegId::MM0]);
            tables.float_bytes.borrow_mut().insert(value, 4);
            tables.widths.borrow_mut().insert(value, 10);
        }
        let order_of = |_: u32| Vec::new();
        let mut spiller = InlineSpiller::new(&mut frame, &tii, Regs(&llrm_x86_m16::REGISTER_INFO), &order_of, tables);
        let (env, original) = (Env, Default::default());
        let mut vrai = VirtRegAuxInfo::new(&env, &original);
        let (mut shrunk, mut made) = (Vec::new(), Vec::new());
        let ctx = SpillContext { lis: &mut lis, matrix: &mut matrix, vrai: &mut vrai, shrunk: &mut shrunk };
        spiller.spill(ctx, 2, &mut made);
        drop(spiller);
        let widths: Vec<i64> = frame.capacities.values().copied().collect();
        assert_eq!(widths, vec![4], "one slot, as wide as a float: {:?}", frame.capacities);
    }

    /// The stores left in the blocks of a diamond after `hoistAllSpills`: a
    /// store of the sibling `v2`, named at `sibling_width`, in each arm.
    fn stores_after_hoisting(sibling_width: u32) -> Vec<(usize, Vec<u32>)> {
        use crate::model::ir::Imm;
        let word = |value: u32| Loc::Held(Held { value, width: if value == 2 { sibling_width } else { 4 }, offset: 0 });
        let cell = Mem::new(Some(Addr::new(Space::Frame, -4)), 4);
        let mov = |at: i64, dest: Loc, source: Loc, defines: Vec<u32>, uses: Vec<u32>| {
            let what = Semantics {
                name: Some("mov".into()),
                dests: vec![dest],
                sources: vec![source],
                ..Semantics::new(Operation::Move)
            };
            Insn::new(at, Some((at, at + 1)), Some(what), defines, uses)
        };
        let jump = |at: i64, op: Operation, name: &str| {
            let what = Semantics { name: Some(name.into()), ..Semantics::new(op) };
            Arc::new(Insn::new(at, Some((at, at + 1)), Some(what), vec![], vec![]))
        };
        let imm = Loc::Imm(Imm { value: 5, width: 4, address: None });
        let def = Arc::new(mov(0, word(1), imm, vec![1], vec![]));
        let copy = Arc::new(mov(1, word(2), word(1), vec![2], vec![1]));
        let mut left = mov(10, Loc::Mem(cell.clone()), word(2), vec![], vec![2]);
        left.spill_store = true;
        let mut right = mov(20, Loc::Mem(cell.clone()), word(2), vec![], vec![2]);
        right.spill_store = true;
        let (left, right) = (Arc::new(left), Arc::new(right));
        let tail = Arc::new(mov(30, word(3), word(1), vec![3], vec![1]));
        let blocks = vec![
            LirBlock {
                succ: vec![1, 2].into(),
                ..LirBlock::new(0, vec![def, copy, jump(2, Operation::Branch, "jne")])
            },
            LirBlock {
                succ: vec![3].into(),
                ..LirBlock::new(1, vec![Arc::clone(&left), jump(11, Operation::Jump, "jmp")])
            },
            LirBlock {
                succ: vec![3].into(),
                ..LirBlock::new(2, vec![Arc::clone(&right), jump(21, Operation::Jump, "jmp")])
            },
            LirBlock::new(3, vec![tail, jump(31, Operation::Return, "")]),
        ];
        let body = LirBody::new(
            "diamond",
            0,
            blocks.into_iter().map(crate::model::lir::Block::from).collect(),
            IndexMap::default(),
            IndexMap::default(),
        );
        let mut lis = LiveIntervals::new(&body);
        for value in 1..=3 {
            let li = lis.compute_virt_reg_interval(value);
            lis.insert_interval(li);
        }
        let mut matrix = LiveRegMatrix::new(RegisterInfo::new(Regs(&llrm_x86_m16::REGISTER_INFO)), Box::new(NoFixed));
        matrix.vrm.set_is_split_from_reg(2, 1);
        let mut frame = Frame::new(0);
        let classes = RegisterClasses::m16();
        let tii = super::super::tii::X86InstrInfo {
            bits: 16,
            classes: &classes,
            basic_semantics: false,
            address_reference_milliweight: 3000,
            fold_spill: None,
            folds_subreg_spills: false,
        };
        let order_of = |_: u32| Vec::new();
        let mut spiller = InlineSpiller::new(
            &mut frame,
            &tii,
            Regs(&llrm_x86_m16::REGISTER_INFO),
            &order_of,
            Rc::new(Tables::default()),
        );
        spiller.originals.insert(7, lis.get_interval(1).range.clone());
        for store in [&left, &right] {
            spiller
                .stored
                .push(
                    StoreRecord {
                        key: store.id(),
                        home: 7,
                        original: 1,
                        cell: cell.clone(),
                        template: Arc::clone(store),
                    },
                );
        }
        let count = |lis: &LiveIntervals| -> usize {
            (0..4)
                .map(|block| {
                    lis.block_insns(block)
                        .iter()
                        .filter(|one| one.what.as_ref().is_some_and(|w| matches!(w.dests.as_slice(), [Loc::Mem(_)])))
                        .count()
                })
                .sum()
        };
        assert_eq!(count(&lis), 2, "premise: a store in each arm");
        spiller.hoist_all_spills(&mut lis, &mut matrix, &body);
        let stores: Vec<(usize, Vec<u32>)> = (0..4)
            .flat_map(|block| {
                lis.block_insns(block)
                    .iter()
                    .filter(|one| one.what.as_ref().is_some_and(|w| matches!(w.dests.as_slice(), [Loc::Mem(_)])))
                    .map(move |one| (block, one.uses.clone()))
                    .collect::<Vec<_>>()
            })
            .collect();
        stores
    }

    /// The stores after the low and the high byte defs of one pair hold
    /// different values of it, but both sit in one value number of its main
    /// range: recorded as mergeable spills they were taken for equal, and
    /// `hoistAllSpills` dropped one (lz4c -Oz returned 0x3131, crc16 -Oz
    /// 0xf7f). A whole def's store is recorded.
    #[test]
    fn test_a_store_after_a_lane_def_is_not_a_mergeable_spill() {
        use crate::model::ir::Imm;
        let mov = |at: i64, dest: Held, defines: Vec<u32>, uses: Vec<u32>, lanes: bool| {
            let what = Semantics {
                name: Some("add".into()),
                dests: vec![Loc::Held(dest)],
                sources: vec![Loc::Imm(Imm { value: 5, width: 1, address: None })],
                ..Semantics::new(Operation::Unary)
            };
            let mut one = Insn::new(at, Some((at, at + 1)), Some(what), defines, uses);
            if lanes {
                one.def_lanes = vec![(1, llrm_lir::valuelanes::ValueLanes::at(dest.offset, dest.width))];
            }
            Arc::new(one)
        };
        let read = |at: i64| {
            let what = Semantics {
                name: Some("mov".into()),
                dests: vec![Loc::Held(Held { value: 2, width: 2, offset: 0 })],
                sources: vec![Loc::Held(Held { value: 1, width: 2, offset: 0 })],
                ..Semantics::new(Operation::Move)
            };
            Arc::new(Insn::new(at, Some((at, at + 1)), Some(what), vec![2], vec![1]))
        };
        let recorded = |lanes: bool| {
            let width = if lanes { 1 } else { 2 };
            let mut insns = vec![mov(0, Held { value: 1, width, offset: 0 }, vec![1], vec![], lanes)];
            if lanes {
                insns.push(mov(1, Held { value: 1, width, offset: 1 }, vec![1], vec![], lanes));
            }
            insns.push(read(2));
            let body = LirBody::new(
                "lanes",
                0,
                vec![crate::model::lir::Block::from(LirBlock::new(0, insns))],
                IndexMap::default(),
                IndexMap::default(),
            );
            let mut lis = LiveIntervals::new(&body);
            for value in 1..=2 {
                let li = lis.compute_virt_reg_interval(value);
                lis.insert_interval(li);
            }
            let mut matrix =
                LiveRegMatrix::new(RegisterInfo::new(Regs(&llrm_x86_m16::REGISTER_INFO)), Box::new(NoFixed));
            let mut frame = Frame::new(0);
            let classes = RegisterClasses::m16();
            let tii = super::super::tii::X86InstrInfo {
                bits: 16,
                classes: &classes,
                basic_semantics: false,
                address_reference_milliweight: 3000,
                fold_spill: None,
                folds_subreg_spills: false,
            };
            let tables = Rc::new(Tables::default());
            tables.widths.borrow_mut().insert(1, 2);
            let order_of = |_: u32| Vec::new();
            let mut spiller =
                InlineSpiller::new(&mut frame, &tii, Regs(&llrm_x86_m16::REGISTER_INFO), &order_of, tables);
            let (env, original) = (Env, Default::default());
            let mut vrai = VirtRegAuxInfo::new(&env, &original);
            let (mut shrunk, mut made) = (Vec::new(), Vec::new());
            let ctx = SpillContext { lis: &mut lis, matrix: &mut matrix, vrai: &mut vrai, shrunk: &mut shrunk };
            spiller.spill(ctx, 1, &mut made);
            let stores = lis.block_insns(0).iter().filter(|one| one.spill_store).count();
            (spiller.stored.len(), stores)
        };
        let (whole_recorded, whole_stores) = recorded(false);
        assert_eq!((whole_recorded, whole_stores), (1, 1), "premise: a whole def's store is recorded");
        let (lane_recorded, lane_stores) = recorded(true);
        assert_eq!((lane_recorded, lane_stores), (0, 2), "two stores, none recorded");
    }

    /// A def of one byte of a spilled pair writes that byte to its place in
    /// the slot and nothing else: the rest of the pair is in the slot already.
    /// It reloaded the whole pair before the def and stored the whole pair
    /// after (lz4c -O2: a preheader `ld c,#0` cost two loads and two stores).
    #[test]
    fn test_a_def_of_one_lane_of_a_spilled_pair_stores_that_lane_only() {
        use crate::model::ir::Imm;
        let mov = |at: i64, dest: Held, partial: bool| {
            let what = Semantics {
                name: Some("add".into()),
                dests: vec![Loc::Held(dest)],
                sources: vec![Loc::Imm(Imm { value: 5, width: 1, address: None })],
                ..Semantics::new(Operation::Unary)
            };
            let mut one = Insn::new(at, Some((at, at + 1)), Some(what), vec![1], vec![]);
            one.def_lanes = vec![(1, llrm_lir::valuelanes::ValueLanes::at(dest.offset, dest.width))];
            if partial {
                one.partial_defs = vec![1];
            } else {
                one.undef_super = true;
            }
            Arc::new(one)
        };
        let read = Arc::new({
            let what = Semantics {
                name: Some("mov".into()),
                dests: vec![Loc::Held(Held { value: 2, width: 2, offset: 0 })],
                sources: vec![Loc::Held(Held { value: 1, width: 2, offset: 0 })],
                ..Semantics::new(Operation::Move)
            };
            Insn::new(2, Some((2, 3)), Some(what), vec![2], vec![1])
        });
        let insns = vec![
            mov(0, Held { value: 1, width: 1, offset: 0 }, false),
            mov(1, Held { value: 1, width: 1, offset: 1 }, true),
            read,
        ];
        let body = LirBody::new(
            "lanes",
            0,
            vec![crate::model::lir::Block::from(LirBlock::new(0, insns))],
            IndexMap::default(),
            IndexMap::default(),
        );
        let mut lis = LiveIntervals::new(&body);
        for value in 1..=2 {
            let li = lis.compute_virt_reg_interval(value);
            lis.insert_interval(li);
        }
        let mut matrix = LiveRegMatrix::new(RegisterInfo::new(Regs(&llrm_x86_m16::REGISTER_INFO)), Box::new(NoFixed));
        let mut frame = Frame::new(0);
        let classes = RegisterClasses::m16();
        let tii = Renamed(crate::greedy::tii::X86InstrInfo {
            bits: 16,
            classes: &classes,
            basic_semantics: false,
            address_reference_milliweight: 3000,
            fold_spill: None,
            folds_subreg_spills: false,
        });
        let tables = Rc::new(Tables::default());
        tables.widths.borrow_mut().insert(1, 2);
        let order_of = |_: u32| Vec::new();
        let mut spiller = InlineSpiller::new(&mut frame, &tii, Regs(&llrm_x86_m16::REGISTER_INFO), &order_of, tables);
        let (env, original) = (Env, Default::default());
        let mut vrai = VirtRegAuxInfo::new(&env, &original);
        let (mut shrunk, mut made) = (Vec::new(), Vec::new());
        let ctx = SpillContext { lis: &mut lis, matrix: &mut matrix, vrai: &mut vrai, shrunk: &mut shrunk };
        spiller.spill(ctx, 1, &mut made);
        let insns = lis.block_insns(0);
        let last_store = insns.iter().rposition(|one| one.spill_store).expect("the defs store");
        let reloads = insns[..last_store].iter().filter(|one| one.spill_reload).count();
        let lanes: Vec<Option<u32>> = insns
            .iter()
            .filter(|one| one.spill_store)
            .map(|one| {
                let what = one.what.as_ref().expect("a store has semantics");
                match what.dests.as_slice() {
                    [Loc::Mem(cell)] => crate::greedy::tii::lane_offset(cell),
                    other => panic!("a store to {other:?}"),
                }
            })
            .collect();
        assert_eq!(reloads, 0, "no def reloads the pair");
        assert_eq!(lanes, vec![Some(0), Some(1)], "each def stores its byte");
    }

    /// `mov cl, 5` of a spilled dword the rest of which is undefined was a byte
    /// store into the dword's slot, and the dword load after it waited for the
    /// store to leave the store buffer (known_loads_walks m32 -O2: a third of
    /// its cycles). The pin defines the register and stores all of it, with no
    /// reload before the def.
    #[test]
    fn test_a_byte_def_of_a_spilled_dword_stores_the_dword() {
        use crate::model::ir::Imm;
        let mov = |at: i64, dest: Held, source: Loc, uses: Vec<u32>| {
            let what = Semantics {
                name: Some("mov".into()),
                dests: vec![Loc::Held(dest)],
                sources: vec![source],
                ..Semantics::new(Operation::Move)
            };
            Arc::new(Insn::new(at, Some((at, at + 1)), Some(what), vec![dest.value], uses))
        };
        let insns = vec![
            mov(0, Held { value: 1, width: 1, offset: 0 }, Loc::Imm(Imm { value: 5, width: 1, address: None }), vec![]),
            mov(1, Held { value: 2, width: 4, offset: 0 }, Loc::Held(Held { value: 1, width: 4, offset: 0 }), vec![1]),
        ];
        let body = LirBody::new(
            "byte",
            0,
            vec![crate::model::lir::Block::from(LirBlock::new(0, insns))],
            IndexMap::default(),
            IndexMap::default(),
        );
        let mut lis = LiveIntervals::new(&body);
        for value in 1..=2 {
            let li = lis.compute_virt_reg_interval(value);
            lis.insert_interval(li);
        }
        let registers = Regs(&llrm_x86_m32::REGISTER_INFO);
        let mut matrix = LiveRegMatrix::new(RegisterInfo::new(registers), Box::new(NoFixed));
        let mut frame = Frame::new(0);
        let classes = RegisterClasses::of(&llrm_x86_m32::M32);
        let tii = crate::greedy::tii::X86InstrInfo {
            bits: 32,
            classes: &classes,
            basic_semantics: false,
            address_reference_milliweight: 1000,
            fold_spill: None,
            folds_subreg_spills: false,
        };
        let tables = Rc::new(Tables::default());
        tables.widths.borrow_mut().insert(1, 4);
        let order_of = |_: u32| Vec::new();
        let mut spiller = InlineSpiller::new(&mut frame, &tii, registers, &order_of, tables);
        let (env, original) = (Env, Default::default());
        let mut vrai = VirtRegAuxInfo::new(&env, &original);
        let (mut shrunk, mut made) = (Vec::new(), Vec::new());
        let ctx = SpillContext { lis: &mut lis, matrix: &mut matrix, vrai: &mut vrai, shrunk: &mut shrunk };
        spiller.spill(ctx, 1, &mut made);
        let written = |one: &Arc<Insn>| match one.what.as_ref()?.dests.as_slice() {
            [Loc::Mem(cell)] => Some(cell.width),
            _ => None,
        };
        let insns = lis.block_insns(0);
        assert_eq!(insns.iter().filter_map(written).collect::<Vec<_>>(), [4], "the store is as wide as the slot");
        let def = insns.iter().position(|one| written(one).is_some()).expect("the def stores");
        assert!(!insns[..def].iter().any(|one| one.spill_reload), "the rest is undefined: nothing to reload");
    }

    /// A reload the spiller made names its destination by the width it was
    /// made at, which can be a byte of a pair; spilling that clone in turn took
    /// the reload for a write of part of the register, and reloaded the pair
    /// before it (lz4c -O2: two reloads into one register, the first dead).
    #[test]
    fn test_spilling_a_reload_does_not_reload_before_it() {
        let reload = Arc::new({
            let what = Semantics {
                name: Some("RELOAD16".into()),
                dests: vec![Loc::Held(Held { value: 1, width: 1, offset: 0 })],
                sources: vec![Loc::Mem(llrm_lir::Mem::new(Some(llrm_lir::Addr::new(llrm_lir::Space::Frame, 2)), 1))],
                ..Semantics::new(Operation::Move)
            };
            let mut one = Insn::new(0, Some((0, 1)), Some(what), vec![1], vec![]);
            one.spill_reload = true;
            one
        });
        let read = Arc::new({
            let what = Semantics {
                name: Some("mov".into()),
                dests: vec![Loc::Held(Held { value: 2, width: 2, offset: 0 })],
                sources: vec![Loc::Held(Held { value: 1, width: 2, offset: 0 })],
                ..Semantics::new(Operation::Move)
            };
            Insn::new(1, Some((1, 2)), Some(what), vec![2], vec![1])
        });
        let body = LirBody::new(
            "reload",
            0,
            vec![crate::model::lir::Block::from(LirBlock::new(0, vec![reload, read]))],
            IndexMap::default(),
            IndexMap::default(),
        );
        let mut lis = LiveIntervals::new(&body);
        for value in 1..=2 {
            let li = lis.compute_virt_reg_interval(value);
            lis.insert_interval(li);
        }
        let mut matrix = LiveRegMatrix::new(RegisterInfo::new(Regs(&llrm_x86_m16::REGISTER_INFO)), Box::new(NoFixed));
        let mut frame = Frame::new(0);
        let classes = RegisterClasses::m16();
        let tii = Renamed(crate::greedy::tii::X86InstrInfo {
            bits: 16,
            classes: &classes,
            basic_semantics: false,
            address_reference_milliweight: 3000,
            fold_spill: None,
            folds_subreg_spills: false,
        });
        let tables = Rc::new(Tables::default());
        tables.widths.borrow_mut().insert(1, 2);
        let order_of = |_: u32| Vec::new();
        let mut spiller = InlineSpiller::new(&mut frame, &tii, Regs(&llrm_x86_m16::REGISTER_INFO), &order_of, tables);
        let (env, original) = (Env, Default::default());
        let mut vrai = VirtRegAuxInfo::new(&env, &original);
        let (mut shrunk, mut made) = (Vec::new(), Vec::new());
        let ctx = SpillContext { lis: &mut lis, matrix: &mut matrix, vrai: &mut vrai, shrunk: &mut shrunk };
        spiller.spill(ctx, 1, &mut made);
        let before_store =
            lis.block_insns(0).iter().take_while(|one| !one.spill_store).filter(|one| one.spill_reload).count();
        assert_eq!(before_store, 1, "the reload that was there, and no other before the store");
    }

    /// The home `%3` (a sibling of `%2`, both copies of `%1`, live together) is
    /// spilled to: `%1`'s when `%1` has one value, its own when `%1` is
    /// defined twice and the siblings may hold two.
    fn sibling_home(redefined: bool) -> (u32, u32) {
        use crate::model::ir::Imm;
        let word = |value: u32| Loc::Held(Held { value, width: 2, offset: 0 });
        let mov = |at: i64, dest: Loc, source: Loc, defines: Vec<u32>, uses: Vec<u32>| {
            let what = Semantics {
                name: Some("mov".into()),
                dests: vec![dest],
                sources: vec![source],
                ..Semantics::new(Operation::Move)
            };
            Arc::new(Insn::new(at, Some((at, at + 1)), Some(what), defines, uses))
        };
        let imm = |value| Loc::Imm(Imm { value, width: 2, address: None });
        let ret = Semantics { name: Some("ret".into()), ..Semantics::new(Operation::Return) };
        let mut insns = vec![mov(0, word(1), imm(5), vec![1], vec![])];
        if redefined {
            insns.push(mov(1, word(1), imm(6), vec![1], vec![]));
        }
        insns.push(mov(2, word(2), word(1), vec![2], vec![1]));
        insns.push(mov(3, word(3), word(1), vec![3], vec![1]));
        insns.push(mov(4, Loc::Mem(Mem::new(Some(Addr::new(Space::Segment, 0)), 2)), word(2), vec![], vec![2]));
        insns.push(mov(5, Loc::Mem(Mem::new(Some(Addr::new(Space::Segment, 2)), 2)), word(3), vec![], vec![3]));
        insns.push(Arc::new(Insn::new(6, Some((6, 7)), Some(ret), vec![], vec![])));
        let body = LirBody::new(
            "siblings",
            0,
            vec![crate::model::lir::Block::from(LirBlock::new(0, insns))],
            IndexMap::default(),
            IndexMap::default(),
        );
        let mut lis = LiveIntervals::new(&body);
        for value in 1..=3 {
            let li = lis.compute_virt_reg_interval(value);
            lis.insert_interval(li);
        }
        let mut matrix = LiveRegMatrix::new(RegisterInfo::new(Regs(&llrm_x86_m16::REGISTER_INFO)), Box::new(NoFixed));
        matrix.vrm.set_is_split_from_reg(2, 1);
        matrix.vrm.set_is_split_from_reg(3, 1);
        let mut frame = Frame::new(0);
        let classes = RegisterClasses::m16();
        let tii = super::super::tii::X86InstrInfo {
            bits: 16,
            classes: &classes,
            basic_semantics: false,
            address_reference_milliweight: 3000,
            fold_spill: None,
            folds_subreg_spills: false,
        };
        let order_of = |_: u32| Vec::new();
        let mut spiller = InlineSpiller::new(
            &mut frame,
            &tii,
            Regs(&llrm_x86_m16::REGISTER_INFO),
            &order_of,
            Rc::new(Tables::default()),
        );
        spiller.original = 1;
        spiller.reg = 3;
        let (two, three) = (lis.get_interval(2).range.clone(), lis.get_interval(3).range.clone());
        assert!(two.overlaps(&three), "premise: the siblings are live together");
        spiller.homed.insert(1, vec![(2, two)]);
        (spiller.shared_key(&lis, Some(&three)), 3)
    }

    /// Siblings of an original of one value are spilled to its home where they
    /// overlap, as the pin shares one slot among the descendants of `Original`
    /// (`InlineSpiller::spill`, `VRM.getStackSlot(Original)`). They each had a
    /// home of their own: quicksort.nib -O2 stored `a`, a copy of its argument,
    /// to a second slot and reloaded it twice in the swap block.
    #[test]
    fn test_siblings_of_an_original_of_one_value_share_its_home() {
        assert_eq!(sibling_home(false).0, 1);
    }

    /// An original of two values shares its home too: the pin's slot is the
    /// original's whatever its values, and an IV's reload took a second cell
    /// (stft_single -O2: `mov si,[bp-2]; mov [bp-4],si`, one store a trip).
    #[test]
    fn test_siblings_of_an_original_of_two_values_share_its_home() {
        assert_eq!(sibling_home(true).0, 1);
    }

    /// Two equal stores of one value, one in each arm of a diamond whose head
    /// runs as often as both arms together, become one store at the end of the
    /// head, from the sibling that is live there (`hoistAllSpills`).
    #[test]
    fn test_equal_stores_in_both_arms_become_one_in_the_head() {
        assert_eq!(stores_after_hoisting(4), vec![(0, vec![2])], "one store, in the head, of the sibling");
    }

    /// The only sibling live in the head is named at another width than the
    /// cell: a store reading it would sit in a register of another class
    /// ("value has no register", x_life at m16, floats.print_float). The
    /// stores stay in the arms.
    #[test]
    fn test_a_sibling_of_another_width_is_no_source_for_a_hoisted_store() {
        assert_eq!(stores_after_hoisting(2).len(), 2, "both arm stores stay");
    }

    /// `%2` is a copy of `%1`, which lives on, and is spilled: the copy folds
    /// to a store of `%1`. The pin records that store as a mergeable spill
    /// (`InlineSpiller.cpp#L1058`); it was not recorded, so `hoistAllSpills`
    /// never saw it and bintree.nib -O2 kept a store dominated by another
    /// (+300 memory operands).
    #[test]
    fn test_a_copy_folded_to_a_store_is_a_mergeable_spill() {
        use crate::model::ir::Imm;
        let word = |value: u32| Loc::Held(Held { value, width: 2, offset: 0 });
        let mov = |at: i64, dest: Loc, source: Loc, defines: Vec<u32>, uses: Vec<u32>| {
            let what = Semantics {
                name: Some("mov".into()),
                dests: vec![dest],
                sources: vec![source],
                ..Semantics::new(Operation::Move)
            };
            Arc::new(Insn::new(at, Some((at, at + 1)), Some(what), defines, uses))
        };
        let imm = Loc::Imm(Imm { value: 5, width: 2, address: None });
        let global = Loc::Mem(Mem::new(Some(Addr::new(Space::Segment, 0)), 2));
        let ret = Semantics { name: Some("ret".into()), ..Semantics::new(Operation::Return) };
        let insns = vec![
            mov(0, word(1), imm, vec![1], vec![]),
            mov(1, word(2), word(1), vec![2], vec![1]),
            mov(2, global, word(2), vec![], vec![2]),
            mov(3, Loc::Mem(Mem::new(Some(Addr::new(Space::Segment, 2)), 2)), word(1), vec![], vec![1]),
            Arc::new(Insn::new(4, Some((4, 5)), Some(ret), vec![], vec![])),
        ];
        let body = LirBody::new(
            "copyspill",
            0,
            vec![crate::model::lir::Block::from(LirBlock::new(0, insns))],
            IndexMap::default(),
            IndexMap::default(),
        );
        let mut lis = LiveIntervals::new(&body);
        for value in 1..=2 {
            let li = lis.compute_virt_reg_interval(value);
            lis.insert_interval(li);
        }
        let mut matrix = LiveRegMatrix::new(RegisterInfo::new(Regs(&llrm_x86_m16::REGISTER_INFO)), Box::new(NoFixed));
        matrix.vrm.set_is_split_from_reg(2, 1);
        let mut frame = Frame::new(0);
        let classes = RegisterClasses::m16();
        let tii = super::super::tii::X86InstrInfo {
            bits: 16,
            classes: &classes,
            basic_semantics: false,
            address_reference_milliweight: 3000,
            fold_spill: None,
            folds_subreg_spills: false,
        };
        let tables = Rc::new(Tables::default());
        for value in 1..=2 {
            tables.orders.borrow_mut().insert(value, vec![RegId::AX]);
            tables.widths.borrow_mut().insert(value, 2);
        }
        let order_of = |_: u32| Vec::new();
        let mut spiller = InlineSpiller::new(&mut frame, &tii, Regs(&llrm_x86_m16::REGISTER_INFO), &order_of, tables);
        let (env, original) = (Env, Default::default());
        let mut vrai = VirtRegAuxInfo::new(&env, &original);
        let (mut shrunk, mut made) = (Vec::new(), Vec::new());
        let ctx = SpillContext { lis: &mut lis, matrix: &mut matrix, vrai: &mut vrai, shrunk: &mut shrunk };
        spiller.spill(ctx, 2, &mut made);
        assert_eq!(spiller.stored.len(), 1, "the store %1 -> home is a mergeable spill");
    }

    /// jpeg_single -Os: `sar eax, 4; mov ecx, eax; mov [slot], ecx` where the
    /// pin-shaped spill stored `rax`: the 8-byte copy a split leaves could not
    /// fold into the 4-byte cell, so the store went through a register copy.
    #[test]
    fn test_a_copy_of_a_zero_extended_value_moves_only_its_cell() {
        let classes = RegisterClasses::m16();
        let tii = crate::greedy::tii::X86InstrInfo {
            bits: 64,
            classes: &classes,
            basic_semantics: false,
            address_reference_milliweight: 3000,
            fold_spill: None,
            folds_subreg_spills: false,
        };
        assert!(tii.write_zero_extends(4, 8) && !tii.write_zero_extends(2, 8) && !tii.write_zero_extends(4, 4));
        let wide = |value| Held { value, width: 8, offset: 0 };
        let copy = x87(0, Operation::Move, "mov", vec![Loc::Held(wide(2))], vec![Loc::Held(wide(1))], vec![2], vec![1]);
        let narrowed = copy_at_width(&tii, &copy, 2, 4);
        let what = narrowed.what.as_ref().unwrap();
        assert!(matches!(&what.dests[..], [Loc::Held(held)] if held.value == 2 && held.width == 4), "{what:?}");
        assert!(matches!(&what.sources[..], [Loc::Held(held)] if held.value == 1 && held.width == 4), "{what:?}");
        let other =
            x87(0, Operation::Move, "mov", vec![Loc::Held(wide(3))], vec![Loc::Held(wide(1))], vec![3], vec![1]);
        assert_eq!(copy_at_width(&tii, &other, 2, 4).id(), other.id(), "a copy of another value is left as it is");
    }

    /// known_loads_walks -O3 on m16 ("could not place every range"): a byte
    /// piece of a dword original was spilled first and fixed the home's cell
    /// at one byte; its dword snippet, spilled in the same call, then had no
    /// cell it fits and the spill failed. The home's cell is the widest of the
    /// registers spilled.
    #[test]
    fn test_a_byte_piece_and_its_dword_snippet_spill_to_one_cell() {
        let sized = |value, width| Held { value, width, offset: 0 };
        let global = Loc::Mem(Mem::new(Some(Addr::new(Space::Segment, 0)), 1));
        let insns = vec![
            x87(0, Operation::Move, "mov", vec![Loc::Held(sized(2, 1))], vec![global.clone()], vec![2], vec![]),
            x87(
                1,
                Operation::Move,
                "mov",
                vec![Loc::Held(sized(3, 4))],
                vec![Loc::Held(sized(2, 4))],
                vec![3],
                vec![2],
            ),
            x87(
                2,
                Operation::Binary,
                "add",
                vec![Loc::Held(sized(4, 4))],
                vec![Loc::Held(sized(3, 4)), Loc::Held(sized(3, 4))],
                vec![4],
                vec![3],
            ),
            x87(3, Operation::Move, "mov", vec![global], vec![Loc::Held(sized(4, 4))], vec![], vec![4]),
        ];
        let body =
            LirBody::new("piece", 0, vec![LirBlock::new(0, insns).into()], IndexMap::default(), IndexMap::default());
        let mut lis = LiveIntervals::new(&body);
        for value in 2..=4 {
            let li = lis.compute_virt_reg_interval(value);
            lis.insert_interval(li);
        }
        let mut matrix = LiveRegMatrix::new(RegisterInfo::new(Regs(&llrm_x86_m16::REGISTER_INFO)), Box::new(NoFixed));
        matrix.vrm.set_is_split_from_reg(2, 1);
        matrix.vrm.set_is_split_from_reg(3, 1);
        let mut frame = Frame::new(0);
        let classes = RegisterClasses::m16();
        let tii = super::super::tii::X86InstrInfo {
            bits: 32,
            classes: &classes,
            basic_semantics: false,
            address_reference_milliweight: 3000,
            fold_spill: None,
            folds_subreg_spills: false,
        };
        let tables = Rc::new(Tables::default());
        for (value, width) in [(1, 4), (2, 1), (3, 4), (4, 4)] {
            tables.orders.borrow_mut().insert(value, vec![RegId::AX]);
            tables.widths.borrow_mut().insert(value, width);
        }
        let order_of = |_: u32| Vec::new();
        let mut spiller = InlineSpiller::new(&mut frame, &tii, Regs(&llrm_x86_m16::REGISTER_INFO), &order_of, tables);
        let (env, original) = (Env, Default::default());
        let mut vrai = VirtRegAuxInfo::new(&env, &original);
        let (mut shrunk, mut made) = (Vec::new(), Vec::new());
        let ctx = SpillContext { lis: &mut lis, matrix: &mut matrix, vrai: &mut vrai, shrunk: &mut shrunk };
        spiller.spill(ctx, 2, &mut made);
        assert!(!spiller.failed(), "the byte piece's dword snippet found no cell");
    }
}
