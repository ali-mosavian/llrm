//! Moves a constant or a spill reload a loop makes on every trip to the
//! loop's entry.
//!
//! # How it works
//! The pin's post-allocation MachineLICM (`HoistRegionPostRA`, `ProcessMI`,
//! `HoistPostRA` of
//! [MachineLICM.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineLICM.cpp#L602)).
//! After allocation an instruction reads no value the loop
//! changes only if it reads no register at all, so what it moves is an
//! instruction that makes a constant (`mov r, imm`, the address of a symbol,
//! a zeroing `xorps x, x`, a `push imm / pop es`) or reloads a spill slot the
//! loop does not store, into a register that the loop defines nowhere else
//! and that no block of the loop is entered with a live value in. The
//! instruction goes to the end of the block before the loop, before its jump.
//! Where the loop's one entering block also leaves elsewhere, the edge gets a
//! block (`getOrCreatePreheader`), but not at -Os (DEVIATE EDGE-SPLIT-OS). A
//! loop entered from several blocks is left as it is, as the pin leaves it.
//!
//! The early MachineLICM leaves the same constant in the loop when a phi in
//! an exit block takes it (`HasLoopPHIUse`, which rejects every exit block):
//! `for (...) if (c) return 0; return 1;` makes the `0` in the loop and
//! returns it in `eax` from the exit. Allocation then names that phi's value
//! `eax` alone, and this pass hoists the `xor eax, eax`.
//!
//! # Example
//! `safe` of queens -O1, the zero returned from inside the loop:
//!
//! ```text
//!   loop:  mov r8d, [rdi]                 pre:   xor eax, eax
//!          xor eax, eax            =>     loop:  mov r8d, [rdi]
//!          sub r8d, edx                          sub r8d, edx
//!          je  exit                              je  exit
//! ```
//!
//! # Runs
//! After `peephole` (spill traffic is final), before `schedule`, at every -O
//! level but -O0. `LLRM_DEBUG=traffic` prints the frame traffic by cause first.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;

use llrm_lir::registers::{RegId, Regs};

use crate::analysis::frequency::Frequency;
use crate::analysis::intervals;
use crate::analysis::loops;
use crate::backend::classes::RegisterClasses;
use crate::backend::edges;
use crate::backend::frame::Frame;
use crate::backend::lanes::Lanes;
use crate::backend::liveness;
use crate::model::ir::{self, Loc, Mem, Operation, Space};
use crate::model::lir::{Block, Insn, LirBody};
use crate::model::passes::LIRTransform;
use crate::support::hash::IndexMap;

pub struct PostRaLicm {
    /// Whose spill slots a reload may come from; none where there is no frame.
    pub frame: Option<Rc<RefCell<Frame>>>,
    pub classes: Rc<RegisterClasses>,
    /// -Os, -Oz: no edge gets a block (DEVIATE EDGE-SPLIT-OS).
    pub size: bool,
}

impl LIRTransform for PostRaLicm {
    fn class_name(&self) -> &'static str {
        "PostRaLicm"
    }

    fn name(&self) -> &str {
        "postralicm"
    }

    fn transform(
        &mut self,
        body: LirBody,
    ) -> Result<LirBody, String> {
        let spills = self.frame.as_ref().map(|frame| frame.borrow().capacities.clone()).unwrap_or_default();
        llrm_support::debug!("traffic", "{} {:?}", body.name, traffic_by_cause(&body));
        Ok(hoisted(&body, &self.classes, &spills, self.size))
    }
}

/// The frame bytes `mem` names, `[from, to)`, when it is a whole frame cell.
fn cell(mem: &Mem) -> Option<(i64, i64)> {
    let addr = mem.addr?;
    (addr.space == Space::Frame
        && addr.base == RegId::None.iced()
        && mem.through == ir::FRAME
        && mem.base.is_none()
        && mem.index.is_none()
        && mem.index_through == RegId::None)
        .then(|| (addr.disp + mem.offset, addr.disp + mem.offset + i64::from(mem.width.max(1))))
}

/// What a hoistable instruction loads its register from.
enum Source {
    Constant,
    /// The bytes of a spill slot.
    Reload(i64, i64),
}

/// What `one` loads into one register, if it does nothing else (`ProcessMI`):
/// a constant, by an instruction with no register operand but its one explicit
/// definition (`HasNonInvariantUse` is false) that `IsLICMCandidate` accepts,
/// or a spill slot (`isLoadFromStackSlot` and `isSpillSlotObjectIndex`). Any
/// register the pin's function may define counts, a segment register too; `cs`
/// and `ss` are never loaded so.
fn candidate(
    one: &Insn,
    regs: Regs,
    classes: &RegisterClasses,
    spills: &IndexMap<i64, i64>,
) -> Option<Source> {
    let what = one.what.as_ref()?;
    let source = match what.sources.as_slice() {
        [Loc::Mem(mem)] if what.op == Operation::Move => {
            let (from, to) = cell(mem)?;
            spills.contains_key(&from).then_some(Source::Reload(from, to))?
        }
        [Loc::Imm(_)] if what.op == Operation::Move => Source::Constant,
        _ if zeroes(what) => Source::Constant,
        _ => return None,
    };
    let [Loc::Reg(into)] = what.dests.as_slice() else { return None };
    let root = ir::root(into.register);
    let segment = regs.is_segment(root) && !regs.is_code_segment(root) && !regs.is_stack_segment(root);
    (what.target.is_none()
        && !what.indirect
        && one.call.is_none()
        && one.group.is_none()
        && !one.volatile()
        && !one.spill_store
        && one.clobbers.is_empty()
        && one.clobbers_high.is_empty()
        && one.requires.is_empty()
        && one.delivers.is_empty()
        && one.spread.is_empty()
        && (segment || classes.available.contains(&root)))
    .then_some(source)
}

/// `xor r, r`, `pcmpeqd r, r`: a constant made by an instruction that reads
/// only its register (the pin's `MOV32r0`, `V_SET0`, `V_SETALLONES` read
/// nothing).
fn zeroes(what: &crate::model::ir::Semantics) -> bool {
    matches!(
        (what.dests.as_slice(), what.name.as_deref()),
        ([Loc::Reg(into)], Some("xor" | "sub" | "pxor" | "xorps" | "xorpd" | "pcmpeqd"))
            if !what.sources.is_empty()
                && what.sources.iter().all(|source| matches!(source, Loc::Reg(from) if from.register == into.register))
    )
}

/// Where each block stands.
fn places(blocks: &[Block]) -> BTreeMap<i64, usize> {
    blocks.iter().enumerate().map(|(position, block)| (block.at, position)).collect()
}

/// `body` with each constant and each spill reload a loop makes on every trip
/// made before the loop.
pub fn hoisted(
    body: &LirBody,
    classes: &RegisterClasses,
    spills: &IndexMap<i64, i64>,
    size: bool,
) -> LirBody {
    let graph = &body.blocks;
    let mut found = loops::loops(graph, Some(body.entry));
    if found.is_empty() {
        return body.clone();
    }
    let regs = body.regs();
    let mut index = places(&body.blocks);
    let predecessors = loops::predecessors(&graph);
    let (mut live_into, _, _) = liveness::live_into(body);
    // DEVIATE POSTRALICM-INNER (owner arm64, exit 2027-03-27): the pin has the
    // outermost loops alone on its worklist (MachineLICM.cpp#L420). A constant
    // or reload that an outer loop cannot give up then runs on every trip of
    // the inner one: m16 quicksort -O2 +6.2% instructions, no cell better.
    // Outer loops first: what leaves one is not looked at again inside it.
    found.sort_by_key(|one| std::cmp::Reverse(one.body.len()));
    let mut out = body.clone();
    for one in &found {
        let entries = predecessors[&one.header].iter().copied().filter(|at| !one.body.contains(at)).collect::<Vec<_>>();
        let [entry] = entries.as_slice() else { continue };
        // `getOrCreatePreheader`: the edge from a block that also leaves
        // elsewhere is split, once something moves.
        let splits = out.blocks[index[entry]].succ != [one.header];
        if splits && !edges::may_split_for_size(size, None, Default::default()) {
            continue;
        }
        // `RUDefs`: what the blocks seen so far are entered with live, and
        // what their instructions write. `RUClobbers`: written twice.
        let mut defined = Lanes::default();
        let mut clobbered = Lanes::default();
        let mut candidates: Vec<(usize, usize, Lanes, Source)> = Vec::new();
        // `StoredFIs`, as the frame bytes stored.
        let mut stored: Vec<(i64, i64)> = Vec::new();
        let mut known = true;
        'scan: for at in &one.body {
            defined = defined.or(&live_into[at]);
            for (place, insn) in out.blocks[index[at]].insns.iter().enumerate() {
                let Some(effect) = liveness::effect(regs, body.bits, insn) else {
                    known = false;
                    break 'scan;
                };
                clobbered = clobbered.or(&defined.and(&effect.writes));
                defined = defined.or(&effect.writes);
                let places = insn.what.iter().flat_map(|what| &what.dests);
                stored.extend(places.filter_map(|place| if let Loc::Mem(mem) = place { cell(mem) } else { None }));
                if let Some(source) = candidate(insn, regs, classes, spills) {
                    candidates.push((index[at], place, effect.writes, source));
                }
            }
        }
        if !known {
            continue;
        }
        // A candidate's lanes are written by it alone, and are live into no
        // block of the loop that comes before it (a block later in the loop
        // is entered with its value, made earlier on the trip).
        let moved = candidates
            .into_iter()
            .filter(|(block, place, writes, source)| {
                if let Source::Reload(from, to) = source {
                    if stored.iter().any(|(start, end)| start < to && from < end) {
                        return false;
                    }
                }
                let flags = writes.flag_part();
                let made = writes.minus(&flags);
                !made.is_empty()
                    && made.is_disjoint(&clobbered)
                    && (flags.is_empty()
                        || flags.is_disjoint(&live_into[&one.header])
                            && flags_dead_after(
                                &out.blocks,
                                &index,
                                &live_into,
                                *block,
                                *place,
                                &flags,
                                regs,
                                body.bits,
                            ))
            })
            .collect::<Vec<_>>();
        if moved.is_empty() {
            continue;
        }
        let taken =
            moved.iter().map(|(block, place, ..)| Arc::clone(&out.blocks[*block].insns[*place])).collect::<Vec<_>>();
        let mut before = *entry;
        if splits {
            let Some((split, made)) = edges::split(&out, *entry, one.header) else { continue };
            out = split;
            before = made;
            live_into.insert(made, live_into[&one.header].clone());
        }
        for block in out.blocks.iter_mut().filter(|block| one.body.contains(&block.at)) {
            let kept = block.insns.iter().filter(|insn| !taken.iter().any(|one| Arc::ptr_eq(one, insn)));
            *block = block.with_insns(kept.map(Arc::clone).collect());
        }
        index = places(&out.blocks);
        let block = &mut out.blocks[index[&before]];
        let mut insns = block.insns.to_vec();
        let jumps = insns.last().and_then(|last| last.what.as_ref()).is_some_and(|what| what.op == Operation::Jump);
        let end = insns.len() - usize::from(jumps);
        insns.splice(end..end, taken);
        *block = block.with_insns(insns);
    }
    out
}

/// Whether the flags `flags` that the instruction at (`block`, `place`) sets
/// are dead after it (`MO.isDead()` of the pin's implicit definition): the
/// instructions after it write them before any reads them, or the block's
/// successors are not entered with them live.
#[allow(clippy::too_many_arguments)]
fn flags_dead_after(
    blocks: &[Block],
    index: &BTreeMap<i64, usize>,
    live_into: &crate::support::hash::IndexMap<i64, Lanes>,
    block: usize,
    place: usize,
    flags: &Lanes,
    regs: llrm_lir::registers::Regs,
    bits: u32,
) -> bool {
    for later in &blocks[block].insns[place + 1..] {
        let Some(effect) = liveness::effect(regs, bits, later) else { return false };
        if !effect.all_reads().is_disjoint(flags) {
            return false;
        }
        if flags.is_subset(&effect.writes) {
            return true;
        }
    }
    blocks[block].succ.iter().all(|to| index.contains_key(to) && live_into[to].is_disjoint(flags))
}

/// Frame traffic inside loops by cause, weighted by loop depth: the spiller's
/// reloads, stores and rematerializations, and the frame operands of x87 and
/// other instructions. The allocator can reach only the first three.
fn traffic_by_cause(body: &LirBody) -> BTreeMap<&'static str, f64> {
    let deep = intervals::depths(body);
    let busy = Frequency::of(body);
    let mut out = BTreeMap::new();
    for block in &body.blocks {
        let depth = deep.get(&block.at).copied().unwrap_or(0);
        if depth == 0 {
            continue;
        }
        for one in &block.insns {
            let Some(what) = &one.what else { continue };
            let frame = what
                .dests
                .iter()
                .chain(&what.sources)
                .any(
                    |place| matches!(
                        place,
                        Loc::Mem(cell) if cell.addr.is_some_and(|addr| addr.space == Space::Frame)
                    ),
                );
            let float = what.op.is_x87();
            let cause = match () {
                _ if one.spill_reload => "reload",
                _ if one.spill_store => "store",
                _ if one.rematerialized => "remat",
                _ if frame && float => "x87-frame",
                _ if frame => "int-frame",
                _ => continue,
            };
            *out.entry(cause).or_insert(0.0) += busy.block(block.at);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use llrm_lir::registers::RegId;

    use crate::model::ir::{Addr, Imm, Loc, Mem, Operation, Reg, Semantics, Space};
    use crate::model::lir::{Insn, LirBlock, LirBody};
    use crate::support::hash::IndexMap;

    fn reg(register: RegId) -> Loc {
        Loc::Reg(Reg { register, width: 2 })
    }

    fn made(
        at: i64,
        op: Operation,
        name: &str,
        dests: Vec<Loc>,
        sources: Vec<Loc>,
    ) -> Arc<Insn> {
        let what = Semantics { name: Some(name.into()), dests, sources, ..Semantics::new(op) };
        Arc::new(Insn::new(at, Some((at, at)), Some(what), Vec::new(), Vec::new()))
    }

    fn set(
        at: i64,
        register: RegId,
        value: i64,
    ) -> Arc<Insn> {
        made(at, Operation::Move, "mov", vec![reg(register)], vec![Loc::Imm(Imm { value, width: 2, address: None })])
    }

    /// `entry: jmp loop; loop: <body> jne loop; ret`.
    fn looping(body: Vec<Arc<Insn>>) -> LirBody {
        let branch = Arc::new(Insn::new(
            0x40,
            Some((0x40, 0x41)),
            Some(Semantics { name: Some("jne".into()), target: Some(0x10), ..Semantics::new(Operation::Branch) }),
            vec![],
            vec![],
        ));
        let leave =
            Arc::new(Insn { reads_complete: true, ..(*made(0x20, Operation::Return, "ret", vec![], vec![])).clone() });
        let block =
            |at: i64, insns: Vec<Arc<Insn>>, succ: Vec<i64>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        LirBody::new(
            "loop",
            0,
            vec![
                block(0, vec![made(0, Operation::Jump, "jmp", vec![], vec![])], vec![0x10]).into(),
                block(0x10, [body, vec![branch]].concat(), vec![0x10, 0x20]).into(),
                block(0x20, vec![leave], vec![]).into(),
            ],
            IndexMap::default(),
            IndexMap::default(),
        )
    }

    /// The registers the instructions of block `at` set.
    fn sets(
        body: &LirBody,
        at: i64,
    ) -> Vec<RegId> {
        let block = body.blocks.iter().find(|one| one.at == at).expect("the block");
        block
            .insns
            .iter()
            .filter_map(|one| match one.what.as_ref()?.dests.as_slice() {
                [Loc::Reg(reg)] => Some(reg.register),
                _ => None,
            })
            .collect()
    }

    fn run(body: &LirBody) -> LirBody {
        run_at(body, false)
    }

    /// With the spill slots `[bp-2]`, a word, and `[bp-8]`, a double word.
    fn run_at(
        body: &LirBody,
        size: bool,
    ) -> LirBody {
        let spills = IndexMap::from_iter([(-2, 2), (-8, 4)]);
        super::hoisted(body, &crate::backend::classes::RegisterClasses::m16(), &spills, size)
    }

    /// The frame cell `[bp+at]`.
    fn slot(
        at: i64,
        width: u32,
    ) -> Loc {
        let addr = Addr::new(Space::Frame, at).in_slot(at);
        Loc::Mem(Mem { through: RegId::BP, disp_width: 2, ..Mem::new(Some(addr), width) })
    }

    fn reload(
        at: i64,
        register: RegId,
        from: i64,
    ) -> Arc<Insn> {
        made(at, Operation::Move, "mov", vec![reg(register)], vec![slot(from, 2)])
    }

    /// `HoistRegionPostRA`: a constant made once in the loop into a register
    /// nothing else in it writes is made ahead of the loop (queens -O1 `safe`
    /// made `xor eax, eax` on every trip: 5,720 of the 6,232 extra
    /// instructions against the pin).
    #[test]
    fn test_a_constant_made_once_in_a_loop_is_made_before_it() {
        let out = run(&looping(vec![set(0x11, RegId::BX, 7)]));
        assert_eq!(sets(&out, 0x10), Vec::<RegId>::new(), "the loop no longer makes it");
        assert_eq!(sets(&out, 0), [RegId::BX], "the entry block does");
    }

    /// What only the inner loop leaves alone goes ahead of it
    /// (POSTRALICM-INNER). The pin leaves it, looking at the outermost loops
    /// alone: quicksort -O2 on m16 reloaded a slot on every inner trip, 10,614
    /// instructions more.
    #[test]
    fn test_a_constant_the_outer_loop_overwrites_leaves_the_inner_one() {
        let branch = |at: i64, to: i64| {
            let what = Semantics { name: Some("jne".into()), target: Some(to), ..Semantics::new(Operation::Branch) };
            Arc::new(Insn::new(at, Some((at, at + 1)), Some(what), vec![], vec![]))
        };
        let block =
            |at: i64, insns: Vec<Arc<Insn>>, succ: Vec<i64>| LirBlock { succ: succ.into(), ..LirBlock::new(at, insns) };
        let mut body = looping(vec![]);
        let (entry, leave) = (body.blocks[0].clone(), body.blocks[2].clone());
        body.blocks = vec![
            entry,
            block(0x10, vec![set(0x10, RegId::CX, 1)], vec![0x14]).into(),
            block(0x14, vec![set(0x14, RegId::BX, 7), branch(0x15, 0x14)], vec![0x14, 0x18]).into(),
            block(0x18, vec![set(0x18, RegId::BX, 9), branch(0x19, 0x10)], vec![0x10, 0x20]).into(),
            leave,
        ]
        .into();
        let out = run(&body);
        assert_eq!(sets(&out, 0x14), Vec::<RegId>::new(), "the inner loop no longer makes it");
        assert_eq!(sets(&out, 0x10), [RegId::BX], "the block before it does");
        assert_eq!((sets(&out, 0), sets(&out, 0x18)), (vec![RegId::CX], vec![RegId::BX]));
    }

    /// A register the loop makes twice is not invariant (`RUClobbers`): the
    /// value the second leaves is read on the next trip after the first
    /// wrote the other.
    #[test]
    fn test_a_register_the_loop_writes_twice_stays_in_it() {
        let out = run(&looping(vec![set(0x11, RegId::CX, 1), set(0x12, RegId::CX, 2)]));
        assert_eq!(sets(&out, 0x10), [RegId::CX, RegId::CX]);
        assert_eq!(sets(&out, 0), Vec::<RegId>::new());
    }

    /// `rep movsd` as real mode has it after allocation: SI, DI and CX in and
    /// out, DS:SI to ES:DI.
    fn rep_movsd(at: i64) -> Arc<Insn> {
        let reg = |register| Loc::Reg(Reg { register, width: 2 });
        let (cx, si, di) = (reg(RegId::CX), reg(RegId::SI), reg(RegId::DI));
        Arc::new(Insn::new(
            at,
            Some((at, at + 3)),
            Some(Semantics {
                name: Some("movsd".into()),
                dests: vec![Loc::Mem(crate::model::ir::Mem::new(None, 0)), si.clone(), di.clone(), cx.clone()],
                sources: vec![cx, si, di, reg(RegId::DS), reg(RegId::ES)],
                ..Semantics::new(Operation::Copy)
            }),
            vec![],
            vec![],
        ))
    }

    /// `rep movsd` advances SI and DI, which the effect rows called written
    /// only "maybe": their `mov si, offset b` left the loop, the second
    /// trip copied from where the first stopped and es_across_copy crashed
    /// (m16, #10677).
    #[test]
    fn test_a_pointer_a_string_move_advances_is_set_in_the_loop() {
        let out = run(&looping(vec![set(0x11, RegId::SI, 100), set(0x12, RegId::DI, 200), rep_movsd(0x13)]));
        assert_eq!(sets(&out, 0x10), [RegId::SI, RegId::DI]);
        assert_eq!(sets(&out, 0), Vec::<RegId>::new());
    }

    /// A spill slot the loop does not store is loaded once: with the reload
    /// left in the loop quicksort/c -O2 ran 3.9% more clocks (m16).
    #[test]
    fn test_a_reload_of_a_slot_the_loop_leaves_alone_is_made_before_it() {
        let out = run(&looping(vec![reload(0x11, RegId::BX, -2)]));
        assert_eq!((sets(&out, 0x10), sets(&out, 0)), (vec![], vec![RegId::BX]));
    }

    /// `StoredFIs`: a store to any byte of the slot keeps its reload in the
    /// loop, and a cell that is no spill slot is never moved.
    #[test]
    fn test_a_reload_of_a_stored_or_unknown_slot_stays_in_the_loop() {
        let store = |to: i64| made(0x12, Operation::Move, "mov", vec![slot(to, 2)], vec![reg(RegId::AX)]);
        for (from, to) in [(-2, -2), (-8, -8), (-8, -7), (-12, -2)] {
            let out = run(&looping(vec![reload(0x11, RegId::BX, from), store(to)]));
            assert_eq!((sets(&out, 0x10), sets(&out, 0)), (vec![RegId::BX], vec![]), "[bp{from}], [bp{to}] stored");
        }
    }

    /// A segment register is loaded once ahead of a loop of string moves:
    /// scroll ran `push DGROUP / pop es` on each of its trips (m16).
    #[test]
    fn test_a_segment_register_a_loop_loads_is_loaded_before_it() {
        let out = run(&looping(vec![set(0x11, RegId::ES, 0x40)]));
        assert_eq!((sets(&out, 0x10), sets(&out, 0)), (vec![], vec![RegId::ES]));
    }

    /// jpeg_fixed's idct reloaded its row pointer, `mov bx, [bp-2]`, on every
    /// trip of the inner loop: the upper half of ebx was live through the
    /// loop, and a register counted as live into it if any of its lanes was,
    /// though the reload writes bx alone.
    #[test]
    fn test_a_word_reload_is_hoisted_while_the_upper_half_is_live() {
        let wide = |register: RegId| Loc::Reg(Reg { register, width: 4 });
        let cell = Loc::Mem(Mem { through: RegId::BX, ..Mem::new(None, 2) });
        let read = made(0x12, Operation::Binary, "add", vec![reg(RegId::AX)], vec![reg(RegId::AX), cell]);
        let mut body = looping(vec![reload(0x11, RegId::BX, -2), read]);
        let after = made(0x1f, Operation::Move, "mov", vec![wide(RegId::EAX)], vec![wide(RegId::EBX)]);
        let last = body.blocks[2].insns[0].clone();
        body.blocks[2] = body.blocks[2].with_insns(vec![after, last]);
        let out = run(&body);
        assert_eq!((sets(&out, 0x10), sets(&out, 0)), (vec![RegId::AX], vec![RegId::BX]));
    }

    /// `getOrCreatePreheader` splits the edge from a block that also leaves
    /// elsewhere, as after a guard the loop had its constant on every trip.
    /// Not at -Os, where the block's jump only grows the code.
    #[test]
    fn test_a_guarded_loop_gets_a_block_for_what_leaves_it() {
        let mut body = looping(vec![set(0x11, RegId::BX, 7)]);
        let guard = Semantics { name: Some("je".into()), target: Some(0x20), ..Semantics::new(Operation::Branch) };
        let mut entry = LirBlock::new(0, vec![Arc::new(Insn::new(0, Some((0, 1)), Some(guard), vec![], vec![]))]);
        entry.succ = vec![0x20, 0x10].into();
        body.blocks[0] = entry.into();
        let out = run(&body);
        assert_eq!(out.blocks.len(), 4, "a block on the edge");
        assert_eq!((sets(&out, 0x10), sets(&out, 0)), (vec![], vec![]), "neither in the loop nor before the guard");
        assert_eq!(sets(&out, out.blocks[1].at), [RegId::BX]);
        assert_eq!(out.blocks[1].succ, [0x10]);
        let small = run_at(&body, true);
        assert_eq!((small.blocks.len(), sets(&small, 0x10)), (3, vec![RegId::BX]));
    }
}
