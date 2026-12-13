//! `MFunction` -> `LirBody`: what greedy reads of a spike function.

use llrm_codegen::greedy::shadow::{Mode, decide_with_split};
use llrm_codegen::greedy::tii::TargetInstrInfo;
use llrm_lir::registers::{RegId, Regs};
use llrm_lir::{Loc, Operation};
use llrm_spike_mf::regalloc::{Target, eliminate_phis, two_address};
use llrm_spike_mf::tolir::{from_lir, to_lir};
use llrm_spike_mf::{Block, Inst, Kind, MFunction, Operand, Reg};

/// Three allocatable registers, one reserved, all lost to a call.
struct Flat;

const REGISTERS: [RegId; 3] = [RegId::EBX, RegId::ECX, RegId::EDX];

impl Target for Flat {
    type Class = ();

    fn meet(
        _: (),
        _: (),
    ) -> Option<()> {
        Some(())
    }

    fn any() {}

    fn candidates(_: ()) -> Vec<RegId> {
        REGISTERS.to_vec()
    }

    fn view(
        root: RegId,
        _: (),
    ) -> RegId {
        root
    }

    fn root(register: RegId) -> RegId {
        register
    }

    fn reserved(root: RegId) -> bool {
        root == RegId::ESP
    }

    fn flags_register() -> Option<RegId> {
        Some(RegId::EDX)
    }

    fn caller_saved() -> Vec<RegId> {
        REGISTERS.to_vec()
    }

    fn spill_store(
        _: (),
        register: Reg,
        slot: i32,
    ) -> Option<Inst> {
        Some(Inst::new(Kind::Op("st"), vec![Operand::Frame(slot), Operand::Use(register)]))
    }

    fn spill_load(
        _: (),
        register: Reg,
        slot: i32,
    ) -> Option<Inst> {
        Some(Inst::new(Kind::Op("ld"), vec![Operand::Def(register), Operand::Frame(slot)]))
    }
}

/// `csr_cost_at_size` is the speed cost unless a target states its own: every
/// implementer that states none allocates at -Os as it did.
#[test]
fn the_cost_at_size_of_a_target_with_none_of_its_own_is_its_cost() {
    assert_eq!(<Flat as Target>::csr_cost_at_size(), <Flat as Target>::csr_cost());
    assert_eq!(<Bytes as Target>::csr_cost_at_size(), <Bytes as Target>::csr_cost());
    assert_eq!(<HighFirst as Target>::csr_cost_at_size(), <HighFirst as Target>::csr_cost());
}

fn regs() -> Regs {
    Regs(&llrm_x86_m16::REGISTER_INFO)
}

fn v(n: u32) -> Reg {
    Reg::Virt(n)
}

fn op(
    name: &'static str,
    operands: Vec<Operand>,
) -> Inst {
    Inst::new(Kind::Op(name), operands)
}

fn branch(to: u32) -> Inst {
    let mut inst = op("branch", vec![Operand::Block(to)]);
    inst.terminator = true;
    inst
}

fn ret() -> Inst {
    let mut inst = op("ret", vec![]);
    inst.terminator = true;
    inst.barrier = true;
    inst
}

fn call() -> Inst {
    let mut inst = op("call", vec![Operand::Symbol("f".into(), 0)]);
    inst.call = true;
    inst
}

/// A value read in a loop and again after a call that destroys every register.
fn across_a_call(reads: usize) -> MFunction<()> {
    let mut f = MFunction::<()>::new("across");
    f.classes = vec![(); 3];
    let mut entry = Block { id: 0, ..Block::default() };
    entry.insts.push(op("load", vec![Operand::Def(v(0))]));
    entry.insts.push(op("load", vec![Operand::Def(v(1))]));
    let mut body = Block { id: 1, ..Block::default() };
    for _ in 0..reads {
        body.insts.push(op("add", vec![Operand::Def(v(1)), Operand::Use(v(1)), Operand::Use(v(0))]));
    }
    body.insts.push(branch(1));
    let mut exit = Block { id: 2, ..Block::default() };
    exit.insts.push(call());
    exit.insts.push(op("add", vec![Operand::Def(v(2)), Operand::Use(v(1)), Operand::Use(v(0))]));
    exit.insts.push(op("store", vec![Operand::Use(v(2))]));
    exit.insts.push(ret());
    f.blocks = vec![entry, body, exit];
    f
}

fn lowered(mut f: MFunction<()>) -> MFunction<()> {
    eliminate_phis(&mut f);
    two_address(&mut f);
    f
}

/// A target that answers a refusal with another allocator showed nothing: arm64
/// ran its linear scan for jpeg_single at -Os (+19%) and only stderr said so.
/// The refusal is recorded with the function and the reason.
#[test]
fn test_a_function_greedy_refuses_is_recorded() {
    let mut f = across_a_call(1);
    f.name = "refused_for_a_phi".into();
    f.blocks[2].phis.push(llrm_spike_mf::Phi { result: v(2), incoming: vec![(0, v(0)), (1, v(1))] });
    assert!(llrm_spike_mf::tolir::allocate_greedy::<Flat>(&mut f, regs(), false).is_err());
    let seen: Vec<_> =
        llrm_spike_mf::tolir::take_refusals().into_iter().filter(|r| r.function == "refused_for_a_phi").collect();
    assert_eq!(seen.len(), 1, "{seen:?}");
    assert!(!seen[0].retried && seen[0].why.contains("phi"), "{seen:?}");
}

/// Greedy takes no phi and no tie; the converter says so rather than hand it
/// a body it would refuse.
#[test]
fn test_a_function_with_a_phi_is_refused() {
    let mut f = across_a_call(1);
    f.blocks[2].phis.push(llrm_spike_mf::Phi { result: v(2), incoming: vec![(0, v(0)), (1, v(1))] });
    assert!(to_lir::<Flat>(&f, regs()).is_err());
}

/// The blocks, edges, calls and physical operands greedy reads.
#[test]
fn test_the_converted_body_has_the_cfg_the_calls_and_the_pins() {
    let mut f = across_a_call(2);
    // `rcall` leaves its result in ebx; the block reads it.
    f.blocks[2].insts.insert(1, op("get", vec![Operand::Def(v(2)), Operand::Use(Reg::Phys(RegId::EBX))]));
    f.blocks[2].insts[0].operands.push(Operand::Def(Reg::Phys(RegId::EBX)));
    let converted = to_lir::<Flat>(&lowered(f), regs()).expect("converts");
    let body = &converted.body;
    assert_eq!(body.blocks.len(), 3);
    assert_eq!(*body.blocks[0].succ, vec![1], "falls through to the loop");
    assert_eq!(*body.blocks[1].succ, vec![1, 2], "branches back and falls out");
    let call = &body.blocks[2].insns[0];
    assert_eq!(call.what.as_ref().map(|w| w.op), Some(Operation::Call));
    assert_eq!(call.clobbers.len(), 3, "a call loses every register: {call:?}");
    assert_eq!(call.delivers.len(), 1, "the register it leaves its result in is delivered");
    let read = &body.blocks[2].insns[1];
    assert_eq!(read.requires.len(), 1, "the read of ebx requires it");
    assert_eq!(read.requires[0].1, RegId::EBX);
    assert_eq!(read.uses, vec![call.defines[0]], "and reads the value the call delivered");
    assert_eq!(converted.order(call.defines[0]), vec![RegId::EBX], "a pinned value takes only its register");
    assert!(converted.unspillable.contains(&call.defines[0]));
    // The instruction's own ordinal is its `at`: the way back to the MFunction.
    assert_eq!(converted.origin[(read.at / 2) as usize], (2, 1));
}

/// A tied operand is read and written by one instruction, as an x86 two-address
/// form is: the value is live through it, not defined twice.
#[test]
fn test_a_tied_operand_is_one_value_read_and_written() {
    let converted = to_lir::<Flat>(&lowered(across_a_call(1)), regs()).expect("converts");
    let add = &converted.body.blocks[1].insns[0];
    assert_eq!(add.defines, vec![2]);
    assert!(add.uses.contains(&2) && add.uses.contains(&1), "{add:?}");
    assert!(matches!(add.what.as_ref().map(|w| &w.dests[0]), Some(Loc::Held(held)) if held.value == 2));
}

/// The spike allocator stores and reloads `function`'s spilled values in the
/// code it leaves: its count of `st` and `ld` instructions.
fn spike_slot_traffic(mut f: MFunction<()>) -> (usize, usize) {
    llrm_spike_mf::spill::allocate_spilling::<Flat>(&mut f, 100).expect("the spike allocator fits it");
    let count =
        |name| f.blocks.iter().flat_map(|block| &block.insts).filter(|inst| inst.kind == Kind::Op(name)).count();
    (count("st"), count("ld"))
}

/// Where the spike allocator spills a value that crosses a call for its whole
/// range, greedy keeps it in a register in the loop and reloads it after the
/// call (lz4's call-crossing ranges, 52 slot stores). Record mode never
/// splits, so Simple mode shows it.
#[test]
fn test_greedy_splits_a_range_the_spike_allocator_spills_whole() {
    let f = lowered(across_a_call(4));
    let (spike_stores, spike_loads) = spike_slot_traffic(f.clone());
    let converted = to_lir::<Flat>(&f, regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let whole = decide_with_split(&inputs, Mode::Simple, false).expect("allocates");
    let split = decide_with_split(&inputs, Mode::Simple, true).expect("allocates");
    assert!(spike_loads >= 4, "premise: the spike allocator reloads in the loop ({spike_stores} st, {spike_loads} ld)");
    assert!(
        split.report.reloads < spike_loads,
        "reloads: spike {spike_loads}, greedy whole {} split {}",
        whole.report.reloads,
        split.report.reloads
    );
    assert!(split.report.reloads < whole.report.reloads);
    assert!(
        split.report.stores < spike_stores && split.report.stores < whole.report.stores,
        "stores: spike {spike_stores}, greedy whole {} split {}",
        whole.report.stores,
        split.report.stores
    );
}

/// Record mode only notes what to spill and writes nothing, so a split (which
/// edits the function) is off in it (`decide_with_split`): the reason the test
/// above runs in Simple mode.
#[test]
fn test_record_mode_never_splits() {
    let converted = to_lir::<Flat>(&lowered(across_a_call(4)), regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let plain = decide_with_split(&inputs, Mode::Record, false).expect("allocates");
    let asked = decide_with_split(&inputs, Mode::Record, true).expect("allocates");
    assert_eq!(plain.spilled, asked.spilled);
    assert_eq!(plain.report.signature, asked.report.signature);
}

/// One pair root with two byte lanes (`rs1` = `rc2` + `rc3`, as `ebx` = `bl` +
/// `bh`): a byte class names the root, and each byte value takes a lane of it.
struct Bytes;

impl Target for Bytes {
    type Class = ();

    fn meet(
        _: (),
        _: (),
    ) -> Option<()> {
        Some(())
    }

    fn any() {}

    fn candidates(_: ()) -> Vec<RegId> {
        vec![RegId::EBX]
    }

    fn view(
        _: RegId,
        _: (),
    ) -> RegId {
        RegId::BL
    }

    fn root(register: RegId) -> RegId {
        regs().root(register)
    }

    fn reserved(_: RegId) -> bool {
        false
    }

    fn caller_saved() -> Vec<RegId> {
        vec![]
    }
}

/// Two byte values live together fit the two lanes of one pair root. If a
/// value held its whole root (`_whole`), the second would find none.
#[test]
fn test_two_byte_values_take_the_two_lanes_of_one_root() {
    let mut f = MFunction::<()>::new("lanes");
    f.classes = vec![(); 3];
    let mut block = Block { id: 0, ..Block::default() };
    block.insts.push(op("load", vec![Operand::Def(v(0))]));
    block.insts.push(op("load", vec![Operand::Def(v(1))]));
    block.insts.push(op("add", vec![Operand::Def(v(2)), Operand::Use(v(0)), Operand::Use(v(1))]));
    block.insts.push(op("store", vec![Operand::Use(v(2))]));
    block.insts.push(ret());
    f.blocks = vec![block];
    let converted = to_lir::<Bytes>(&f, regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let decided = decide_with_split(&inputs, Mode::Simple, true).expect("allocates");
    let place = |value| decided.placed.iter().find(|(v, _)| *v == value).map(|(_, r)| *r);
    assert_eq!(decided.report.stats.failed, 0, "{:?}", decided.placed);
    assert_ne!(place(1), place(2), "the two bytes are live together: {:?}", decided.placed);
    assert!(decided.spilled.is_empty(), "{:?}", decided.spilled);
}

/// The control of the test above: a third byte live with two others finds no
/// lane, so the two lanes are the whole capacity and not an artefact of the
/// toy file.
#[test]
fn test_a_third_byte_value_live_with_two_finds_no_lane() {
    let mut f = MFunction::<()>::new("crowd");
    f.classes = vec![(); 4];
    let mut block = Block { id: 0, ..Block::default() };
    for n in 0..3 {
        block.insts.push(op("load", vec![Operand::Def(v(n))]));
    }
    block.insts.push(op("add", vec![Operand::Def(v(3)), Operand::Use(v(0)), Operand::Use(v(1))]));
    block.insts.push(op("add", vec![Operand::Def(v(3)), Operand::Use(v(3)), Operand::Use(v(2))]));
    block.insts.push(op("store", vec![Operand::Use(v(3))]));
    block.insts.push(ret());
    f.blocks = vec![block];
    let converted = to_lir::<Bytes>(&f, regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let decided = decide_with_split(&inputs, Mode::Simple, false).expect("allocates");
    assert!(
        decided.report.stats.failed > 0 || !decided.spilled.is_empty() || decided.report.reloads > 0,
        "three live bytes fit two lanes: {:?}",
        decided.placed
    );
}

/// A byte pinned to one lane leaves the other to a value live over it. The
/// pin was the whole root, so `bl` held in `bh`'s way too.
#[test]
fn test_a_pin_to_one_lane_leaves_the_other_lane() {
    let mut f = MFunction::<()>::new("pinned");
    f.classes = vec![(); 2];
    let mut block = Block { id: 0, ..Block::default() };
    block.insts.push(op("load", vec![Operand::Def(v(0))]));
    block.insts.push(op("set", vec![Operand::Def(Reg::Phys(RegId::BL))]));
    block.insts.push(op("add", vec![Operand::Def(v(1)), Operand::Use(v(0)), Operand::Use(Reg::Phys(RegId::BL))]));
    block.insts.push(op("store", vec![Operand::Use(v(1))]));
    block.insts.push(ret());
    f.blocks = vec![block];
    let converted = to_lir::<Bytes>(&f, regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let decided = decide_with_split(&inputs, Mode::Simple, false).expect("allocates");
    let held = decided.placed.iter().find(|(value, _)| *value == 1).map(|(_, register)| *register);
    assert_eq!(held, Some(RegId::BH), "{:?}", decided.placed);
    assert_eq!(decided.report.reloads, 0);
}

/// A byte class that names its registers, high lane first.
struct HighFirst;

impl Target for HighFirst {
    type Class = ();

    fn meet(
        _: (),
        _: (),
    ) -> Option<()> {
        Some(())
    }

    fn any() {}

    fn candidates(_: ()) -> Vec<RegId> {
        vec![RegId::BH, RegId::BL]
    }

    fn view(
        root: RegId,
        _: (),
    ) -> RegId {
        root
    }

    fn root(register: RegId) -> RegId {
        regs().root(register)
    }

    fn reserved(_: RegId) -> bool {
        false
    }

    fn caller_saved() -> Vec<RegId> {
        vec![]
    }
}

/// A target orders its byte registers (the 6502: index registers, scratch
/// cells, kept cells, then `a`); the order of the file's `@bytes` replaced it,
/// so a value took the file's first lane and not the class's.
#[test]
fn test_a_byte_value_takes_its_classs_first_register() {
    let mut f = MFunction::<()>::new("order");
    f.classes = vec![(); 2];
    let mut block = Block { id: 0, ..Block::default() };
    block.insts.push(op("load", vec![Operand::Def(v(0))]));
    block.insts.push(op("store", vec![Operand::Use(v(0))]));
    block.insts.push(ret());
    f.blocks = vec![block];
    let converted = to_lir::<HighFirst>(&f, regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let decided = decide_with_split(&inputs, Mode::Simple, false).expect("allocates");
    assert_eq!(decided.placed.iter().find(|(v, _)| *v == 1).map(|(_, r)| *r), Some(RegId::BH), "{:?}", decided.placed);
}

/// A register set in one block and read in the next, with a value that lives
/// only between them. The converter began every block with no memory of the
/// registers, so the read became a fresh input and the set a dead def: the
/// register looked free in between and the value took `ebx` (first in its
/// order), clobbering what the next block reads.
fn set_here_read_there() -> MFunction<()> {
    let mut f = MFunction::<()>::new("flow");
    f.classes = vec![(); 2];
    let mut first = Block { id: 0, ..Block::default() };
    first.insts.push(op("set", vec![Operand::Def(Reg::Phys(RegId::EBX))]));
    first.insts.push(op("load", vec![Operand::Def(v(0))]));
    first.insts.push(op("store", vec![Operand::Use(v(0))]));
    first.insts.push(branch(1));
    let mut second = Block { id: 1, ..Block::default() };
    second.insts.push(op("get", vec![Operand::Def(v(1)), Operand::Use(Reg::Phys(RegId::EBX))]));
    second.insts.push(op("store", vec![Operand::Use(v(1))]));
    second.insts.push(ret());
    f.blocks = vec![first, second];
    f
}

#[test]
fn test_a_register_set_in_one_block_is_held_to_its_read_in_the_next() {
    let converted = to_lir::<Flat>(&lowered(set_here_read_there()), regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let decided = decide_with_split(&inputs, Mode::Simple, true)
        .expect("greedy refused: the set and the read are two pinned values meeting in ebx");
    let place = |value| decided.placed.iter().find(|(v, _)| *v == value).map(|(_, r)| *r);
    assert_eq!(decided.report.stats.failed, 0, "{:?}", decided.placed);
    assert!(place(1).is_some_and(|r| r != RegId::EBX), "the value between the set and the read: {:?}", decided.placed);
}

/// A register read in a later block and set on no path to it is live on entry;
/// one set on every path is not.
#[test]
fn test_only_a_register_read_before_any_set_is_an_input() {
    let mut f = set_here_read_there();
    f.blocks[1].insts.insert(1, op("get", vec![Operand::Def(v(1)), Operand::Use(Reg::Phys(RegId::ECX))]));
    let converted = to_lir::<Flat>(&lowered(f), regs()).expect("converts");
    let pinned = |register| converted.body.pins.iter().find(|(_, r)| **r == register).map(|(v, _)| *v).unwrap();
    assert!(converted.body.inputs.contains(&pinned(RegId::ECX)));
    assert!(!converted.body.inputs.contains(&pinned(RegId::EBX)));
}

/// An incoming pair that is read first and a byte of the same cell written
/// later (`take`: `x` arrives in `rs1`, then `rc2` carries a call argument)
/// are never live together: the 6502's kernels do this, and it must allocate.
#[test]
fn test_a_pair_read_then_one_of_its_bytes_set_allocates() {
    let mut f = set_here_read_there();
    f.blocks[0].insts[0] = op("get", vec![Operand::Def(v(1)), Operand::Use(Reg::Phys(RegId::EBX))]);
    f.blocks[1].insts[0] = op("set", vec![Operand::Def(Reg::Phys(RegId::BL))]);
    f.blocks[1].insts.insert(1, op("get", vec![Operand::Def(v(1)), Operand::Use(Reg::Phys(RegId::BL))]));
    let converted = to_lir::<Flat>(&lowered(f), regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    assert!(decide_with_split(&inputs, Mode::Simple, true).is_some(), "the pair is dead before its byte is set");
}

/// A pair set and then read as a byte is one cell seen two ways, live
/// together: greedy refuses the function rather than place a value in it.
#[test]
fn test_a_pair_set_then_read_as_a_byte_is_refused() {
    let mut f = set_here_read_there();
    f.blocks[1].insts[0] = op("get", vec![Operand::Def(v(1)), Operand::Use(Reg::Phys(RegId::BL))]);
    let converted = to_lir::<Flat>(&lowered(f), regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    assert!(decide_with_split(&inputs, Mode::Simple, true).is_none());
}

/// A split makes new values, and the class of each is its parent's: the rewrite
/// back to a machine function reads the parent of every value it did not
/// start with. Inline mode edits the function; the table of parents was not
/// returned, so a clone had no class to be written with.
#[test]
fn test_every_clone_a_split_makes_names_its_parent() {
    struct Frame(llrm_spike_mf::tolir::SpikeFrame);
    let f = lowered(across_a_call(4));
    let converted = to_lir::<Flat>(&f, regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let mut frame = Frame(llrm_spike_mf::tolir::SpikeFrame::of(&f));
    let decided = decide_with_split(&inputs, Mode::Inline { frame: &mut frame.0 }, true).expect("allocates");
    let first = f.classes.len() as u32 + 1 + converted.body.pins.len() as u32;
    let clones: Vec<u32> = decided.placed.iter().map(|(v, _)| *v).filter(|v| *v >= first).collect();
    assert!(!clones.is_empty(), "premise: the split made new values: {:?}", decided.placed);
    for clone in clones {
        assert!(decided.parents.contains_key(&clone), "clone {clone} has no parent: {:?}", decided.parents);
    }
}

/// What greedy left, checked on its own terms: at every instruction the
/// virtual registers live together hold distinct registers of `Flat`, and
/// none is live across a call (which loses them all).
fn assert_allocated(
    function: &MFunction<()>,
    assignment: &llrm_spike_mf::regalloc::Assignment,
) {
    use std::collections::BTreeSet;
    let virt = |operand: &Operand| match operand {
        Operand::Def(Reg::Virt(v)) | Operand::Use(Reg::Virt(v)) => Some(*v),
        _ => None,
    };
    let succ = llrm_spike_mf::regalloc::successors(function);
    let mut live_in: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); function.blocks.len()];
    let mut changed = true;
    while changed {
        changed = false;
        for b in (0..function.blocks.len()).rev() {
            let mut live: BTreeSet<u32> = succ[b].iter().flat_map(|to| live_in[*to].iter().copied()).collect();
            for inst in function.blocks[b].insts.iter().rev() {
                for operand in &inst.operands {
                    if let (Operand::Def(Reg::Virt(v)), true) = (operand, true) {
                        live.remove(v);
                    }
                }
                for operand in &inst.operands {
                    if let Operand::Use(Reg::Virt(v)) = operand {
                        live.insert(*v);
                    }
                }
            }
            if live != live_in[b] {
                live_in[b] = live;
                changed = true;
            }
        }
    }
    for b in 0..function.blocks.len() {
        let mut live: BTreeSet<u32> = succ[b].iter().flat_map(|to| live_in[*to].iter().copied()).collect();
        for inst in function.blocks[b].insts.iter().rev() {
            let defs: Vec<u32> =
                inst.operands.iter().filter(|o| matches!(o, Operand::Def(_))).filter_map(virt).collect();
            let together: Vec<u32> = live.iter().copied().chain(defs.iter().copied()).collect();
            for (i, one) in together.iter().enumerate() {
                for other in &together[i + 1..] {
                    if one != other {
                        assert_ne!(
                            assignment.0[*one as usize], assignment.0[*other as usize],
                            "v{one} and v{other} are live together in block {b} at {:?}",
                            inst.kind
                        );
                    }
                }
            }
            if inst.call {
                assert!(
                    live.iter().all(|v| defs.contains(v)),
                    "v{:?} lives across a call in block {b}",
                    live.difference(&defs.iter().copied().collect())
                );
            }
            for d in &defs {
                live.remove(d);
            }
            for operand in &inst.operands {
                if let Operand::Use(Reg::Virt(v)) = operand {
                    live.insert(*v);
                }
            }
        }
    }
}

fn rewritten(f: &MFunction<()>) -> llrm_spike_mf::tolir::Rewritten<()> {
    rewritten_with(f, false)
}

fn rewritten_with(
    f: &MFunction<()>,
    join: bool,
) -> llrm_spike_mf::tolir::Rewritten<()> {
    let mut converted = to_lir::<Flat>(f, regs()).expect("converts");
    if join {
        converted.coalesce(regs(), false);
    }
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let mut frame = llrm_spike_mf::tolir::SpikeFrame::of(f);
    let decided = decide_with_split(&inputs, Mode::Inline { frame: &mut frame }, true).expect("allocates");
    from_lir::<Flat>(f, &converted, &decided, regs()).expect("writes back")
}

/// A function that needs no spill comes back as it went in, with a register
/// for each value.
#[test]
fn test_a_function_that_needs_no_spill_comes_back_unchanged() {
    let f = lowered(set_here_read_there());
    let back = rewritten(&f);
    assert_eq!(format!("{:?}", back.function.blocks), format!("{:?}", f.blocks));
    assert_eq!(back.function.classes.len(), f.classes.len());
    assert!(back.slots.is_empty());
    assert_allocated(&back.function, &back.assignment);
}

/// A value live across a call lives in a slot there: the way back writes the
/// spill and the reload the target states, the registers hold, and a slot is
/// named for each (the emitter reads only these).
#[test]
fn test_what_greedy_spills_across_a_call_comes_back_as_stores_and_loads() {
    let f = lowered(across_a_call(4));
    let back = rewritten(&f);
    assert_allocated(&back.function, &back.assignment);
    // the control: the checker sees every value in one register
    let crowded = llrm_spike_mf::regalloc::Assignment(vec![RegId::EBX; back.assignment.0.len()]);
    let caught = std::panic::catch_unwind(|| assert_allocated(&back.function, &crowded));
    assert!(caught.is_err(), "the checker accepts values live together in one register");
    let count = |name| back.function.blocks.iter().flat_map(|b| &b.insts).filter(|i| i.kind == Kind::Op(name)).count();
    assert!(count("st") > 0 && count("ld") > 0, "{:?}", back.function.blocks);
    let slot_operands: std::collections::BTreeSet<i32> = back
        .function
        .blocks
        .iter()
        .flat_map(|b| &b.insts)
        .flat_map(|i| &i.operands)
        .filter_map(|o| if let Operand::Frame(slot) = o { Some(*slot) } else { None })
        .collect();
    assert_eq!(slot_operands, back.slots.iter().map(|(slot, _)| *slot).collect());
}

/// A block no path reaches may read what nothing defines. Greedy asserts that
/// every use has a reaching def, so the converter keeps such a block out of its
/// way and the way back returns it as it was (`spt`, a differential seed with
/// two such blocks, panicked "Use not jointly dominated by defs").
#[test]
fn test_a_block_no_path_reaches_is_kept_as_it_was() {
    let mut f = set_here_read_there();
    let mut stray = Block { id: 2, ..Block::default() };
    stray.insts.push(op("store", vec![Operand::Use(v(2))]));
    stray.insts.push(ret());
    f.classes.push(());
    f.blocks.push(stray);
    let f = lowered(f);
    let back = rewritten(&f);
    assert_eq!(format!("{:?}", back.function.blocks[2]), format!("{:?}", f.blocks[2]));
    assert_allocated(&back.function, &back.assignment);
}

/// A value copied into a register the next instruction reads, and read again
/// after it: without the coalescer it overlaps the register's pinned range and
/// lives elsewhere, copying in on every pass. Joined into the pinned value it
/// is the register, and the copy goes (the 6502's `COPY x, i` before an
/// indexed load: sum4 spent `txa; tay` and `clc; adc #1` where `inx` fits).
#[test]
fn test_a_copy_into_a_pinned_register_joins_into_it() {
    let mut f = MFunction::<()>::new("join");
    f.classes = vec![(); 1];
    let mut only = Block { id: 0, ..Block::default() };
    only.insts.push(op("load", vec![Operand::Def(v(0))]));
    only.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(Reg::Phys(RegId::EBX)), Operand::Use(v(0))]));
    only.insts.push(op("get", vec![Operand::Def(Reg::Phys(RegId::ECX)), Operand::Use(Reg::Phys(RegId::EBX))]));
    only.insts.push(op("store", vec![Operand::Use(v(0))]));
    only.insts.push(ret());
    f.blocks = vec![only];
    let f = lowered(f);
    let copies = |back: &llrm_spike_mf::tolir::Rewritten<()>| {
        back.function.blocks[0].insts.iter().filter(|inst| inst.kind == Kind::Copy).count()
    };
    assert_eq!(copies(&rewritten_with(&f, false)), 1, "premise: the copy stays without the coalescer");
    let joined = rewritten_with(&f, true);
    assert_eq!(copies(&joined), 0, "{:?}", joined.function.blocks[0].insts);
    let store = joined.function.blocks[0].insts.iter().find(|inst| inst.kind == Kind::Op("store")).unwrap();
    assert_eq!(store.operands, vec![Operand::Use(Reg::Phys(RegId::EBX))], "the value is the register now");
}

/// A value copied from the register an argument arrives in joins into that
/// register's pinned value, not the other way: the argument's range then keeps
/// other values out of the register. Joined the other way round the value was
/// an ordinary one with the register as its only choice, and values placed
/// before it took the register's cells: crc16's pointer spilled with 26 cells
/// free.
#[test]
fn test_a_value_copied_from_an_argument_register_stays_the_register() {
    let mut f = MFunction::<()>::new("arg");
    f.classes = vec![(); 1];
    let mut only = Block { id: 0, ..Block::default() };
    only.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(v(0)), Operand::Use(Reg::Phys(RegId::EBX))]));
    only.insts.push(op("store", vec![Operand::Use(v(0))]));
    only.insts.push(ret());
    f.blocks = vec![only];
    let f = lowered(f);
    let mut converted = to_lir::<Flat>(&f, regs()).expect("converts");
    converted.coalesce(regs(), false);
    let pinned: Vec<u32> = converted.body.pins.keys().copied().collect();
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let decided =
        decide_with_split(&inputs, Mode::Inline { frame: &mut llrm_spike_mf::tolir::SpikeFrame::of(&f) }, true)
            .expect("allocates");
    let survivors: Vec<u32> =
        decided.edited.as_ref().unwrap().blocks[0].insns.iter().flat_map(|i| i.uses.clone()).collect();
    assert!(survivors.iter().all(|value| pinned.contains(value)), "the store reads {survivors:?}, pinned {pinned:?}");
}

/// A value taken from the register an argument arrives in and put back after a
/// call: the call clobbers the register, so the value cannot be the register
/// across it. The coalescer joined it into the register anyway (the call
/// wrote no pinned value) and `rotv`'s `x` came back from a clobbered `rc2`:
/// `rotl 1 by 15` gave 0x4000 where 0x8000 was due.
#[test]
fn test_a_value_across_a_call_is_not_joined_into_a_register_the_call_clobbers() {
    let mut f = MFunction::<()>::new("keep");
    f.classes = vec![(); 1];
    let mut only = Block { id: 0, ..Block::default() };
    only.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(v(0)), Operand::Use(Reg::Phys(RegId::EBX))]));
    only.insts.push(call());
    only.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(Reg::Phys(RegId::EBX)), Operand::Use(v(0))]));
    only.insts.push(op("get", vec![Operand::Def(v(0)), Operand::Use(Reg::Phys(RegId::EBX))]));
    only.insts.push(ret());
    f.blocks = vec![only];
    let f = lowered(f);
    let back = rewritten_with(&f, true);
    let count = |name| back.function.blocks.iter().flat_map(|b| &b.insts).filter(|i| i.kind == Kind::Op(name)).count();
    assert!(
        count("st") > 0 && count("ld") > 0,
        "the value is kept in a slot across the call: {:?}",
        back.function.blocks[0].insts
    );
}

/// A call writes a pair and each of its bytes in one instruction: that is not
/// two values meeting in a register. Greedy refused every function that named
/// both (`pass`, `put`: a pointer argument in `rs1`, a byte in `rc2`).
#[test]
fn test_a_call_that_clobbers_a_pair_and_its_byte_is_no_conflict() {
    let mut f = MFunction::<()>::new("both");
    f.classes = vec![(); 2];
    let mut only = Block { id: 0, ..Block::default() };
    only.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(v(0)), Operand::Use(Reg::Phys(RegId::EBX))]));
    only.insts.push(call());
    only.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(Reg::Phys(RegId::BL)), Operand::Use(v(0))]));
    only.insts.push(op("get", vec![Operand::Def(v(1)), Operand::Use(Reg::Phys(RegId::BL))]));
    only.insts.push(op("store", vec![Operand::Use(v(1))]));
    only.insts.push(ret());
    f.blocks = vec![only];
    let converted = to_lir::<Flat>(&lowered(f), regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    assert!(decide_with_split(&inputs, Mode::Simple, true).is_some(), "greedy refused the function");
}

/// A call that reads a pair as an argument and clobbers its bytes meets the
/// pair's range at the call itself, not before it (`put`'s memcpy call).
#[test]
fn test_a_call_that_reads_a_pair_and_clobbers_its_byte_is_no_conflict() {
    let mut f = MFunction::<()>::new("reads");
    f.classes = vec![(); 1];
    let mut only = Block { id: 0, ..Block::default() };
    only.insts.push(op("set", vec![Operand::Def(Reg::Phys(RegId::EBX))]));
    let mut with_argument = call();
    with_argument.operands.push(Operand::Use(Reg::Phys(RegId::EBX)));
    only.insts.push(with_argument);
    only.insts.push(op("set", vec![Operand::Def(Reg::Phys(RegId::BL))]));
    only.insts.push(op("get", vec![Operand::Def(v(0)), Operand::Use(Reg::Phys(RegId::BL))]));
    only.insts.push(op("store", vec![Operand::Use(v(0))]));
    only.insts.push(ret());
    f.blocks = vec![only];
    let converted = to_lir::<Flat>(&lowered(f), regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    assert!(decide_with_split(&inputs, Mode::Simple, true).is_some(), "greedy refused the function");
}

/// A call that reads a pair, clobbers it, and returns in one of its bytes: the
/// pair's argument range and the call's clobber of it are one range by the time
/// the result's range starts at the call, so the clobber was no longer "a range
/// of its own" and the result looked like a second value meeting in the
/// register. Greedy refused bench_nbody -Os, bintree, grep, wc_mixed
/// ("greedy refused"): `PIN-CONFLICT` at every call returning in a byte it also
/// clobbered.
#[test]
fn test_a_call_that_reads_a_pair_and_returns_in_its_byte_is_no_conflict() {
    let mut f = MFunction::<()>::new("returns");
    f.classes = vec![(); 1];
    let mut only = Block { id: 0, ..Block::default() };
    only.insts.push(op("set", vec![Operand::Def(Reg::Phys(RegId::EBX))]));
    let mut with_result = call();
    with_result.operands.push(Operand::Use(Reg::Phys(RegId::EBX)));
    with_result.operands.push(Operand::Def(Reg::Phys(RegId::BL)));
    only.insts.push(with_result);
    only.insts.push(op("get", vec![Operand::Def(v(0)), Operand::Use(Reg::Phys(RegId::BL))]));
    only.insts.push(op("store", vec![Operand::Use(v(0))]));
    only.insts.push(ret());
    f.blocks = vec![only];
    let converted = to_lir::<Flat>(&lowered(f), regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    assert!(decide_with_split(&inputs, Mode::Simple, true).is_some(), "greedy refused the function");
}

/// A value copied out of a pair is not joined into the pair when one of its
/// bytes is written while the value lives: the join would make the value hold
/// the byte's cell. crc16's pointer, joined into `rs1` while `rc3` carried a
/// loop counter, spilled with 26 cells free (and the byte's range was the
/// coalescer's blind spot: it sees two unrelated pinned values).
#[test]
fn test_a_value_is_not_joined_into_a_pair_whose_byte_is_written_while_it_lives() {
    let mut f = MFunction::<()>::new("lanes");
    f.classes = vec![(); 1];
    let mut only = Block { id: 0, ..Block::default() };
    only.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(v(0)), Operand::Use(Reg::Phys(RegId::EBX))]));
    only.insts.push(op("set", vec![Operand::Def(Reg::Phys(RegId::BL))]));
    only.insts.push(op("use", vec![Operand::Use(Reg::Phys(RegId::BL))]));
    only.insts.push(op("store", vec![Operand::Use(v(0))]));
    only.insts.push(ret());
    f.blocks = vec![only];
    let back = rewritten_with(&lowered(f), true);
    let store = back.function.blocks[0].insts.iter().find(|inst| inst.kind == Kind::Op("store")).unwrap();
    assert!(matches!(store.operands[0], Operand::Use(Reg::Virt(_))), "{:?}", back.function.blocks[0].insts);
}

/// Spill code that overwrites a register (the 6502's stack-mode spill is
/// `ldy #n; sta (rc0),y`) is written after greedy has chosen registers: a value
/// held in `y` across a spill would be lost. No virtual value is offered a
/// register the spill overwrites.
#[test]
fn test_no_value_is_offered_a_register_the_spill_code_overwrites() {
    struct Clobbering;
    impl Target for Clobbering {
        type Class = ();
        fn meet(
            _: (),
            _: (),
        ) -> Option<()> {
            Some(())
        }
        fn any() {}
        fn candidates(_: ()) -> Vec<RegId> {
            vec![RegId::EBX, RegId::ECX]
        }
        fn view(
            root: RegId,
            _: (),
        ) -> RegId {
            root
        }
        fn root(register: RegId) -> RegId {
            register
        }
        fn reserved(root: RegId) -> bool {
            root == RegId::ESP
        }
        fn caller_saved() -> Vec<RegId> {
            Vec::new()
        }
        fn spill_clobbers() -> Vec<RegId> {
            vec![RegId::EBX]
        }
    }
    let converted = to_lir::<Clobbering>(&lowered(set_here_read_there()), regs()).expect("converts");
    assert_eq!(converted.order(1), vec![RegId::ECX]);
}

/// The first use of a callee-saved register costs a save and a restore, and
/// a range that has not been split yet is split rather than take it
/// (`tryAssignCSRFirstTime`). A cost that never reached greedy would leave the
/// range whole, whatever the register costs.
#[test]
fn test_the_cost_of_a_first_use_of_a_callee_saved_register_reaches_greedy() {
    struct Saver;
    impl Target for Saver {
        type Class = ();
        fn meet(
            _: (),
            _: (),
        ) -> Option<()> {
            Some(())
        }
        fn any() {}
        fn candidates(_: ()) -> Vec<RegId> {
            vec![RegId::EBX, RegId::ECX]
        }
        fn view(
            root: RegId,
            _: (),
        ) -> RegId {
            root
        }
        fn root(register: RegId) -> RegId {
            register
        }
        fn reserved(root: RegId) -> bool {
            root == RegId::ESP
        }
        fn caller_saved() -> Vec<RegId> {
            vec![RegId::ECX]
        }
        fn spill_store(
            _: (),
            register: Reg,
            slot: i32,
        ) -> Option<Inst> {
            Some(Inst::new(Kind::Op("st"), vec![Operand::Frame(slot), Operand::Use(register)]))
        }
        fn spill_load(
            _: (),
            register: Reg,
            slot: i32,
        ) -> Option<Inst> {
            Some(Inst::new(Kind::Op("ld"), vec![Operand::Def(register), Operand::Frame(slot)]))
        }
    }
    let splits_with = |cost: u32| {
        let f = lowered(across_a_call(1));
        let mut converted = to_lir::<Saver>(&f, regs()).expect("converts");
        converted.tri.csr_first_use_cost = cost;
        let order = |value: u32| converted.order(value);
        let inputs = converted.inputs(regs(), &order);
        let mut frame = llrm_spike_mf::tolir::SpikeFrame::of(&f);
        let decided = decide_with_split(&inputs, Mode::Inline { frame: &mut frame }, true).expect("allocates");
        (decided.parents.len(), decided.placed.iter().filter(|(_, r)| *r == RegId::EBX).count())
    };
    assert_eq!(splits_with(0), splits_with(0), "the control: the answer does not depend on chance");
    assert_ne!(splits_with(0), splits_with(1_000), "the cost never changed what greedy did");
}

/// A literal live across a call is made again where it is read, not stored and
/// loaded. The spiller puts that copy of the definition beside the read; the
/// way back wrote the read's own instruction in its place and refused it
/// ("a spill with no cell": 558 refusals in 300 differential programs).
#[test]
fn test_a_literal_made_again_after_a_call_comes_back_as_the_literal() {
    let mut f = MFunction::<()>::new("literal");
    f.classes = vec![(); 3];
    let mut entry = Block { id: 0, ..Block::default() };
    let mut literal = op("ldi", vec![Operand::Def(v(0)), Operand::Imm(7)]);
    literal.rematerializable = true;
    entry.insts.push(literal);
    entry.insts.push(op("load", vec![Operand::Def(v(1))]));
    entry.insts.push(call());
    entry.insts.push(op("add", vec![Operand::Def(v(2)), Operand::Use(v(1)), Operand::Use(v(0))]));
    entry.insts.push(op("store", vec![Operand::Use(v(2))]));
    entry.insts.push(ret());
    f.blocks = vec![entry];
    let back = rewritten(&lowered(f));
    let insts: Vec<&Inst> = back.function.blocks.iter().flat_map(|b| &b.insts).collect();
    let literals = insts.iter().filter(|i| i.kind == Kind::Op("ldi")).count();
    // the one before the call is gone: nothing reads it
    assert_eq!(literals, 1, "{insts:?}");
    let call_at = insts.iter().position(|i| i.call).unwrap();
    assert_eq!(insts[call_at + 1].kind, Kind::Op("ldi"), "{insts:?}");
    for ldi in insts.iter().filter(|i| i.kind == Kind::Op("ldi")) {
        assert!(matches!(ldi.operands.as_slice(), [Operand::Def(_), Operand::Imm(7)]), "{ldi:?}");
    }
    assert_allocated(&back.function, &back.assignment);
    every_read_is_set(&back.function).unwrap();
}

/// Every virtual register an instruction reads is set by one.
fn every_read_is_set(function: &MFunction<()>) -> Result<(), String> {
    let mut set = std::collections::BTreeSet::new();
    let mut read = std::collections::BTreeSet::new();
    for inst in function.blocks.iter().flat_map(|b| &b.insts) {
        for operand in &inst.operands {
            match operand {
                Operand::Def(Reg::Virt(n)) => {
                    set.insert(*n);
                }
                Operand::Use(Reg::Virt(n)) => {
                    read.insert(*n);
                }
                _ => {}
            }
        }
    }
    match read.difference(&set).next() {
        Some(n) => Err(format!("%{n} is read and never set")),
        None => Ok(()),
    }
}

/// A target whose copies, spills and reloads overwrite the status flags (the
/// 6502's `lda`), and which says so: a compare and the instruction that reads
/// its flags are one instruction to greedy.
struct Flags;

impl Target for Flags {
    type Class = ();

    fn meet(
        _: (),
        _: (),
    ) -> Option<()> {
        Some(())
    }
    fn any() {}
    fn candidates(_: ()) -> Vec<RegId> {
        REGISTERS.to_vec()
    }
    fn view(
        root: RegId,
        _: (),
    ) -> RegId {
        root
    }
    fn root(register: RegId) -> RegId {
        register
    }
    fn reserved(root: RegId) -> bool {
        root == RegId::ESP
    }
    fn caller_saved() -> Vec<RegId> {
        REGISTERS.to_vec()
    }
    fn reads_flags_set_just_before(inst: &Inst) -> bool {
        inst.reads_flags
    }
    fn spill_store(
        _: (),
        register: Reg,
        slot: i32,
    ) -> Option<Inst> {
        Some(Inst::new(Kind::Op("st"), vec![Operand::Frame(slot), Operand::Use(register)]))
    }
    fn spill_load(
        _: (),
        register: Reg,
        slot: i32,
    ) -> Option<Inst> {
        Some(Inst::new(Kind::Op("ld"), vec![Operand::Def(register), Operand::Frame(slot)]))
    }
}

/// A reload for the instruction that reads the flags of a compare stood
/// between the two, and overwrote the flags: a conditional move took the wrong
/// side (differential seed 212, `RELOAD` between a `CMP` and its `CMOV`).
#[test]
fn test_nothing_stands_between_a_compare_and_the_instruction_that_reads_its_flags() {
    let mut f = MFunction::<()>::new("flags");
    f.classes = vec![(); 6];
    let mut entry = Block { id: 0, ..Block::default() };
    for n in 0..4 {
        entry.insts.push(op("load", vec![Operand::Def(v(n))]));
    }
    entry.insts.push(call());
    let mut compare = op("cmp", vec![Operand::Use(v(0))]);
    compare.sets_flags = true;
    entry.insts.push(compare);
    let mut select = op("cmov", vec![Operand::Def(v(4)), Operand::Use(v(1)), Operand::Use(v(2))]);
    select.reads_flags = true;
    entry.insts.push(select);
    entry.insts.push(op("add", vec![Operand::Def(v(5)), Operand::Use(v(4)), Operand::Use(v(3))]));
    entry.insts.push(op("store", vec![Operand::Use(v(5))]));
    entry.insts.push(ret());
    f.blocks = vec![entry];
    let f = lowered(f);
    let mut converted = to_lir::<Flags>(&f, regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let mut frame = llrm_spike_mf::tolir::SpikeFrame::of(&f);
    let decided = decide_with_split(&inputs, Mode::Inline { frame: &mut frame }, true).expect("allocates");
    let back = from_lir::<Flags>(&f, &converted, &decided, regs()).expect("writes back");
    let insts = &back.function.blocks[0].insts;
    let read = insts.iter().position(|i| i.reads_flags).unwrap();
    assert!(insts[read - 1].sets_flags, "{insts:?}");
    converted.coalesce(regs(), false);
}

/// A literal made again stands beside whatever instruction needs it, and
/// carries that instruction's position. Beside another literal, the way back
/// took the neighbour for its source and wrote the neighbour's immediate:
/// `ldi 0` came back as `ldi 3` (seed 850269 of the 6502 difftest: 171 for
/// 129).
#[test]
fn test_a_literal_made_again_beside_another_literal_keeps_its_own_immediate() {
    use llrm_codegen::model::ir::Held;
    let mut f = MFunction::<()>::new("neighbours");
    f.classes = vec![(); 2];
    let mut entry = Block { id: 0, ..Block::default() };
    let mut seven = op("ldi", vec![Operand::Def(v(0)), Operand::Imm(7)]);
    seven.rematerializable = true;
    entry.insts.push(seven);
    entry.insts.push(op("ldi", vec![Operand::Def(v(1)), Operand::Imm(9)]));
    entry.insts.push(op("store", vec![Operand::Use(v(0))]));
    entry.insts.push(op("store", vec![Operand::Use(v(1))]));
    entry.insts.push(ret());
    f.blocks = vec![entry];
    let f = lowered(f);
    let converted = to_lir::<Flat>(&f, regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let mut frame = llrm_spike_mf::tolir::SpikeFrame::of(&f);
    let mut decided = decide_with_split(&inputs, Mode::Inline { frame: &mut frame }, true).expect("allocates");
    let edited = decided.edited.as_mut().expect("an edited body");
    edited
        .blocks[0]
        .insns
        .edit(
            |insns| {
                let nine = insns.iter().position(|one| one.defines == [2]).expect("the second literal");
                let seven = insns.iter().position(|one| one.defines == [1]).expect("the first literal");
                let mut again = (*insns[seven]).clone();
                again.at = insns[nine].at;
                again.covers = Some((again.at, again.at));
                again.defines = vec![3];
                again.spill_reload = true;
                again.rematerialized = true;
                let what = again.what.as_mut().expect("semantics");
                what.dests = vec![Loc::Held(Held { value: 3, width: 1, offset: 0 })];
                let store = insns.iter().position(|one| one.uses == [1]).expect("the read");
                insns[store] = insns[store].renamed(&|name| if name == 1 { 3 } else { name });
                insns.insert(nine + 1, std::sync::Arc::new(again));
            },
        );
    let back = from_lir::<Flat>(&f, &converted, &decided, regs()).expect("writes back");
    let literals: Vec<i64> = back
        .function
        .blocks
        .iter()
        .flat_map(|b| &b.insts)
        .filter(|i| i.kind == Kind::Op("ldi"))
        .filter_map(|i| i.operands.iter().find_map(|o| if let Operand::Imm(n) = o { Some(*n as i64) } else { None }))
        .collect();
    assert_eq!(literals, vec![7, 9, 7], "{literals:?}");
}

/// A symbol and the literal 0 are two literals. The converter wrote both as
/// `Imm 0`, so a zero made again came back as the symbol's address: a loop
/// variable that starts at 0 started at `_s` (llrm-z80 on tests/run/c
/// `copy_runs`: 481909 for 929463).
#[test]
fn test_a_zero_made_again_is_not_taken_for_a_symbol() {
    use llrm_codegen::model::ir::Held;
    let mut f = MFunction::<()>::new("symbol_and_zero");
    f.classes = vec![(); 2];
    let mut entry = Block { id: 0, ..Block::default() };
    let mut address = op("ldi", vec![Operand::Def(v(0)), Operand::Symbol("s".into(), 0)]);
    address.rematerializable = true;
    let mut zero = op("ldi", vec![Operand::Def(v(1)), Operand::Imm(0)]);
    zero.rematerializable = true;
    entry.insts.extend([address, zero]);
    entry.insts.push(op("store", vec![Operand::Use(v(0))]));
    entry.insts.push(op("store", vec![Operand::Use(v(1))]));
    entry.insts.push(ret());
    f.blocks = vec![entry];
    let f = lowered(f);
    let converted = to_lir::<Flat>(&f, regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let mut frame = llrm_spike_mf::tolir::SpikeFrame::of(&f);
    let mut decided = decide_with_split(&inputs, Mode::Inline { frame: &mut frame }, true).expect("allocates");
    let edited = decided.edited.as_mut().expect("an edited body");
    edited
        .blocks[0]
        .insns
        .edit(
            |insns| {
                let address = insns.iter().position(|one| one.defines == [1]).expect("the symbol");
                let zero = insns.iter().position(|one| one.defines == [2]).expect("the zero");
                let mut again = (*insns[zero]).clone();
                again.at = insns[address].at;
                again.covers = Some((again.at, again.at));
                again.defines = vec![3];
                again.spill_reload = true;
                again.rematerialized = true;
                again.what.as_mut().expect("semantics").dests = vec![Loc::Held(Held { value: 3, width: 1, offset: 0 })];
                let store = insns.iter().position(|one| one.uses == [2]).expect("the read");
                insns[store] = insns[store].renamed(&|name| if name == 2 { 3 } else { name });
                insns.insert(address + 1, std::sync::Arc::new(again));
            },
        );
    let back = from_lir::<Flat>(&f, &converted, &decided, regs()).expect("writes back");
    let literals: Vec<String> = back
        .function
        .blocks
        .iter()
        .flat_map(|b| &b.insts)
        .filter(|i| i.kind == Kind::Op("ldi"))
        .filter_map(|i| {
            i.operands
                .iter()
                .find_map(
                    |o| match o {
                        Operand::Imm(n) => Some(n.to_string()),
                        Operand::Symbol(name, _) => Some(name.clone()),
                        _ => None,
                    },
                )
        })
        .collect();
    assert_eq!(literals, ["s", "0", "0"], "{literals:?}");
}

/// A function states no branch odds, so greedy's block frequencies took every
/// edge as 1 in 2 and a loop body ran 1.0 times per entry: spill weights
/// treated loop code as cold (6502 `lz4` grew cycles by 545 over the spike
/// allocator). The edge that stays in a loop is 31 in 32, as LLVM's loop branch
/// heuristic.
#[test]
fn test_a_loop_body_runs_many_times_per_entry() {
    let mut f = MFunction::<()>::new("counted");
    f.classes = vec![(); 3];
    let mut entry = Block { id: 0, ..Block::default() };
    entry.insts.push(op("load", vec![Operand::Def(v(0))]));
    entry.insts.push(branch(1));
    let mut body = Block { id: 1, ..Block::default() };
    body.insts.push(op("add", vec![Operand::Def(v(1)), Operand::Use(v(0)), Operand::Use(v(0))]));
    let mut again = op("br", vec![Operand::Block(1), Operand::Block(2)]);
    again.terminator = true;
    body.insts.push(again);
    let mut exit = Block { id: 2, ..Block::default() };
    exit.insts.push(op("store", vec![Operand::Use(v(1))]));
    exit.insts.push(ret());
    f.blocks = vec![entry, body, exit];
    let converted = to_lir::<Flat>(&lowered(f), regs()).expect("converts");
    let freq = llrm_codegen::liveness::blockfrequency::MachineBlockFrequencyInfo::of(&converted.body);
    let loop_body = freq.get_block_freq_relative_to_entry_block(1);
    assert!(loop_body >= 8.0, "the loop body runs {loop_body} times per entry");
}

/// Three registers, and an `inc` that encodes shorter in the last.
struct IncInLast;

impl Target for IncInLast {
    type Class = ();

    fn meet(
        _: (),
        _: (),
    ) -> Option<()> {
        Some(())
    }

    fn any() {}

    fn candidates(_: ()) -> Vec<RegId> {
        REGISTERS.to_vec()
    }

    fn view(
        root: RegId,
        _: (),
    ) -> RegId {
        root
    }

    fn root(register: RegId) -> RegId {
        register
    }

    fn reserved(_: RegId) -> bool {
        false
    }

    fn caller_saved() -> Vec<RegId> {
        vec![]
    }

    fn operand_cost(
        inst: &Inst,
        _: usize,
        register: RegId,
    ) -> u32 {
        // `inc` is cheapest in the last register, `neg` in the middle one
        let cheapest = match inst.kind {
            Kind::Op("inc") => RegId::EDX,
            Kind::Op("neg") => RegId::ECX,
            _ => return 0,
        };
        u32::from(register != cheapest)
    }
}

/// A target says an instruction is cheaper in one register (the 6502's `inc`
/// is `inx` in `x` and `clc; adc #1` in `a`); greedy took the first register
/// of the class (`ebx` here) and never asked, as `getRegAllocationHints` of
/// Thumb2 does for its 16-bit encodings.
#[test]
fn test_a_value_an_instruction_is_cheaper_with_takes_that_register() {
    let mut f = MFunction::<()>::new("inc");
    f.classes = vec![(); 1];
    let mut block = Block { id: 0, ..Block::default() };
    block.insts.push(op("load", vec![Operand::Def(v(0))]));
    block.insts.push(op("inc", vec![Operand::Def(v(0)), Operand::Use(v(0))]));
    block.insts.push(op("store", vec![Operand::Use(v(0))]));
    block.insts.push(ret());
    f.blocks = vec![block];
    let converted = to_lir::<IncInLast>(&lowered(f), regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let decided = decide_with_split(&inputs, Mode::Simple, false).expect("allocates");
    let held = decided.placed.iter().find(|(value, _)| *value == 1).map(|(_, register)| *register);
    assert_eq!(held, Some(RegId::EDX), "{:?}", decided.placed);
}

/// The register an instruction prices lowest is the hint, whatever the
/// instruction is called: `neg` is cheapest in `ecx`, not in the last register.
#[test]
fn test_the_hint_is_the_register_the_instruction_costs_least_in() {
    let mut f = MFunction::<()>::new("neg");
    f.classes = vec![(); 1];
    let mut block = Block { id: 0, ..Block::default() };
    block.insts.push(op("load", vec![Operand::Def(v(0))]));
    block.insts.push(op("neg", vec![Operand::Def(v(0)), Operand::Use(v(0))]));
    block.insts.push(op("store", vec![Operand::Use(v(0))]));
    block.insts.push(ret());
    f.blocks = vec![block];
    let converted = to_lir::<IncInLast>(&lowered(f), regs()).expect("converts");
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let decided = decide_with_split(&inputs, Mode::Simple, false).expect("allocates");
    let held = decided.placed.iter().find(|(value, _)| *value == 1).map(|(_, register)| *register);
    assert_eq!(held, Some(RegId::ECX), "{:?}", decided.placed);
}

/// The coalescer joins the values of a loop's phi copies and renames the
/// instructions; a hint kept by value named the value `inc` had before the
/// join, which no instruction held any more, so it never reached the allocator
/// (6502 corpus: the hook changed no row). Every register a hint names must be
/// one that an instruction holds.
#[test]
fn test_a_hint_names_a_value_its_instruction_holds_after_the_coalescer() {
    use llrm_codegen::greedy::tii::TargetInstrInfo;
    let mut f = MFunction::<()>::new("counted");
    f.classes = vec![(); 3];
    let mut entry = Block { id: 0, ..Block::default() };
    entry.insts.push(op("load", vec![Operand::Def(v(0))]));
    entry.insts.push(branch(1));
    let mut body = Block { id: 1, ..Block::default() };
    body.phis.push(llrm_spike_mf::Phi { result: v(1), incoming: vec![(0, v(0)), (1, v(2))] });
    body.insts.push(op("inc", vec![Operand::Def(v(2)), Operand::Use(v(1))]));
    let mut again = op("br", vec![Operand::Block(1), Operand::Block(2)]);
    again.terminator = true;
    body.insts.push(again);
    let mut exit = Block { id: 2, ..Block::default() };
    exit.insts.push(op("store", vec![Operand::Use(v(2))]));
    exit.insts.push(ret());
    f.blocks = vec![entry, body, exit];
    let mut converted = to_lir::<IncInLast>(&lowered(f), regs()).expect("converts");
    converted.coalesce(regs(), false);
    let mut named = 0;
    for block in &converted.body.blocks {
        for insn in block.insns.iter() {
            let held: Vec<u32> = insn.uses.iter().chain(&insn.defines).copied().collect();
            for (value, _) in converted.tii.preferred_registers(insn) {
                named += 1;
                assert!(held.contains(&value), "hint names v{value}, the instruction holds {held:?}");
            }
        }
    }
    assert!(named > 0, "no hint reached an instruction");
}

/// Two registers are all a narrow class allows; a wide class has three. A
/// target with `DECLINE` refuses a join that narrows a class.
struct Narrowing<const DECLINE: bool>;

impl<const DECLINE: bool> Target for Narrowing<DECLINE> {
    type Class = bool;

    fn meet(
        a: bool,
        b: bool,
    ) -> Option<bool> {
        Some(a || b)
    }

    fn any() -> bool {
        false
    }

    fn candidates(narrow: bool) -> Vec<RegId> {
        if narrow { vec![RegId::EBX, RegId::ECX] } else { REGISTERS.to_vec() }
    }

    fn view(
        root: RegId,
        _: bool,
    ) -> RegId {
        root
    }

    fn root(register: RegId) -> RegId {
        register
    }

    fn reserved(_: RegId) -> bool {
        false
    }

    fn caller_saved() -> Vec<RegId> {
        vec![]
    }

    fn larger_order(order: &[RegId]) -> Option<Vec<RegId>> {
        (order.len() < REGISTERS.len()).then(|| REGISTERS.to_vec())
    }

    fn operand_cost(
        inst: &Inst,
        operand: usize,
        register: RegId,
    ) -> u32 {
        // `dec` is cheapest in the register the narrow class lacks, as the
        // 6502's is on a zero-page cell
        match (DECLINE, inst.kind, inst.operands.get(operand)) {
            (true, Kind::Op("dec"), Some(Operand::Use(_))) => {
                if register == RegId::EDX {
                    1
                } else {
                    3
                }
            }
            _ => 0,
        }
    }
}

/// A copy of a wide value into a narrow class (the 6502's compare takes `a`,
/// `x` or `y`) joined the two, and the joined value took the narrow class for
/// its whole range: it could not sit in the register the code after the
/// compare keeps busy and went to a slot (6502 strrchr: `tay; sty s_...`,
/// +52 cycles; this pin's coalescer joins it, and greedy splits it again).
#[test]
fn test_a_copy_into_a_narrow_class_does_not_narrow_the_value_that_lives_past_it() {
    let mut f = MFunction::<bool>::new("narrowing");
    f.classes = vec![false, true];
    let mut block = Block { id: 0, ..Block::default() };
    block.insts.push(op("load", vec![Operand::Def(v(0))]));
    block.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(v(1)), Operand::Use(v(0))]));
    block.insts.push(op("compare", vec![Operand::Use(v(1))]));
    block.insts.push(op("set", vec![Operand::Def(Reg::Phys(RegId::EBX)), Operand::Def(Reg::Phys(RegId::ECX))]));
    block.insts.push(op("get", vec![Operand::Use(Reg::Phys(RegId::EBX)), Operand::Use(Reg::Phys(RegId::ECX))]));
    block.insts.push(op("store", vec![Operand::Use(v(0))]));
    block.insts.push(ret());
    f.blocks = vec![block];
    let mut converted = to_lir::<Narrowing<false>>(&f, regs()).expect("converts");
    converted.coalesce(regs(), false);
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let decided = decide_with_split(&inputs, Mode::Simple, true).expect("allocates");
    assert_eq!((decided.report.stores, decided.report.reloads), (0, 0), "{:?}", decided.placed);
}

/// Every use of a value is a compare, so the joins narrow it to the compare
/// class for its whole range; a block between the two compares keeps both
/// narrow registers busy. Only a copy around each compare, with the stretch
/// between them in the wide class (`recomputeRegClass` over a piece with no
/// compare, `SingleInstrs` in the block split), keeps it out of a slot (6502
/// strrchr: `tay; sty s_...`, +3 B and +52 cycles a trip).
#[test]
fn test_a_value_whose_every_use_is_narrow_lives_between_them_in_the_wide_class() {
    let mut f = MFunction::<bool>::new("narrowing");
    f.classes = vec![false, true, true];
    let mut first = Block { id: 0, ..Block::default() };
    first.insts.push(op("load", vec![Operand::Def(v(0))]));
    first.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(v(1)), Operand::Use(v(0))]));
    first.insts.push(op("compare", vec![Operand::Use(v(1))]));
    first.insts.push(branch(1));
    let mut middle = Block { id: 1, ..Block::default() };
    middle.insts.push(op("set", vec![Operand::Def(Reg::Phys(RegId::EBX)), Operand::Def(Reg::Phys(RegId::ECX))]));
    middle.insts.push(op("get", vec![Operand::Use(Reg::Phys(RegId::EBX)), Operand::Use(Reg::Phys(RegId::ECX))]));
    middle.insts.push(branch(2));
    let mut last = Block { id: 2, ..Block::default() };
    last.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(v(2)), Operand::Use(v(0))]));
    last.insts.push(op("compare", vec![Operand::Use(v(2))]));
    last.insts.push(ret());
    f.blocks = vec![first, middle, last];
    let mut converted = to_lir::<Narrowing<false>>(&f, regs()).expect("converts");
    converted.coalesce(regs(), false);
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let decided = decide_with_split(&inputs, Mode::Simple, true).expect("allocates");
    assert_eq!((decided.report.stores, decided.report.reloads), (0, 0), "{:?}", decided.placed);
}

/// The same value in one block: no region or block to split around, so the
/// piece around each compare comes from `tryInstructionSplit` (6502 strrchr's
/// loop body is one block).
#[test]
fn test_a_value_whose_every_use_is_narrow_is_split_around_each_instruction_in_one_block() {
    let mut f = MFunction::<bool>::new("narrowing");
    f.classes = vec![false, true, true];
    let mut block = Block { id: 0, ..Block::default() };
    block.insts.push(op("load", vec![Operand::Def(v(0))]));
    block.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(v(1)), Operand::Use(v(0))]));
    block.insts.push(op("compare", vec![Operand::Use(v(1))]));
    block.insts.push(op("set", vec![Operand::Def(Reg::Phys(RegId::EBX)), Operand::Def(Reg::Phys(RegId::ECX))]));
    block.insts.push(op("get", vec![Operand::Use(Reg::Phys(RegId::EBX)), Operand::Use(Reg::Phys(RegId::ECX))]));
    block.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(v(2)), Operand::Use(v(0))]));
    block.insts.push(op("compare", vec![Operand::Use(v(2))]));
    block.insts.push(ret());
    f.blocks = vec![block];
    let mut converted = to_lir::<Narrowing<false>>(&f, regs()).expect("converts");
    converted.coalesce(regs(), false);
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let decided = decide_with_split(&inputs, Mode::Simple, true).expect("allocates");
    assert_eq!((decided.report.stores, decided.report.reloads), (0, 0), "{:?}", decided.placed);
}

/// Two registers are all a narrow class allows; the wide class prefers a third.
struct Bundled;

impl Target for Bundled {
    type Class = bool;

    fn meet(
        a: bool,
        b: bool,
    ) -> Option<bool> {
        Some(a || b)
    }

    fn any() -> bool {
        false
    }

    fn candidates(narrow: bool) -> Vec<RegId> {
        if narrow { vec![RegId::EBX, RegId::ECX] } else { vec![RegId::EDX, RegId::EBX, RegId::ECX] }
    }

    fn view(
        root: RegId,
        _: bool,
    ) -> RegId {
        root
    }

    fn root(register: RegId) -> RegId {
        register
    }

    fn reserved(_: RegId) -> bool {
        false
    }

    fn caller_saved() -> Vec<RegId> {
        vec![]
    }

    fn larger_order(order: &[RegId]) -> Option<Vec<RegId>> {
        (order.len() < 3).then(|| vec![RegId::EDX, RegId::EBX, RegId::ECX])
    }

    fn reads_flags_set_just_before(inst: &Inst) -> bool {
        inst.reads_flags
    }

    fn spill_store(
        _: bool,
        register: Reg,
        slot: i32,
    ) -> Option<Inst> {
        Some(Inst::new(Kind::Op("st"), vec![Operand::Frame(slot), Operand::Use(register)]))
    }

    fn spill_load(
        _: bool,
        register: Reg,
        slot: i32,
    ) -> Option<Inst> {
        Some(Inst::new(Kind::Op("ld"), vec![Operand::Def(register), Operand::Frame(slot)]))
    }
}

/// The compare and the instruction that reads its flags are one instruction to
/// greedy, and it names the reader's operands too. It named the compare's
/// alone, so a piece only the bundle names was widened to the larger class and
/// the reader read a register its class does not allow (6502 seed 116: `lda
/// #1` held in `a` across the compare's own `lda`, 157 for 19).
#[test]
fn test_a_bundle_names_the_operands_of_the_instruction_that_reads_its_flags() {
    let mut f = MFunction::<bool>::new("bundled");
    f.classes = vec![false, true, false, false];
    let mut block = Block { id: 0, ..Block::default() };
    block.insts.push(op("load", vec![Operand::Def(v(0))]));
    block.insts.push(op("load", vec![Operand::Def(v(2))]));
    block.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(v(1)), Operand::Use(v(0))]));
    block.insts.push(op("set", vec![Operand::Def(Reg::Phys(RegId::EBX)), Operand::Def(Reg::Phys(RegId::ECX))]));
    block.insts.push(op("get", vec![Operand::Use(Reg::Phys(RegId::EBX)), Operand::Use(Reg::Phys(RegId::ECX))]));
    let mut compare = op("cmp", vec![Operand::Use(v(2))]);
    compare.sets_flags = true;
    block.insts.push(compare);
    let mut select = op("cmov", vec![Operand::Def(v(3)), Operand::Use(v(1))]);
    select.reads_flags = true;
    block.insts.push(select);
    block.insts.push(op("store", vec![Operand::Use(v(3))]));
    block.insts.push(ret());
    f.blocks = vec![block];
    let mut converted = to_lir::<Bundled>(&f, regs()).expect("converts");
    converted.coalesce(regs(), false);
    let bundle = converted
        .body
        .blocks
        .iter()
        .flat_map(|b| b.insns.iter())
        .find(|i| i.what.as_ref().and_then(|w| w.name.as_deref()) == Some("BUNDLE"))
        .expect("the compare and its reader are one instruction");
    // the reader's operand is the value coalesced from v0 and v1 (narrow), and
    // the bundle says so
    let narrow = converted.tii.operand_orders(bundle).into_iter().filter(|(_, order)| order.len() == 2).count();
    assert_eq!(narrow, 1, "{:?}", converted.tii.operand_orders(bundle));
}

/// A counter `dec`ed in place and compared: the compare copy would join it
/// into the narrow class, which has no memory, and the `dec` loses its memory
/// form (6502 fib: `dec rc2` became `ldy rc5; dey; sty rc5; cpy #0`, +5 B).
/// A target whose rule weighs what the narrowed value's other instructions
/// save (`TargetRegisterInfo::shouldCoalesce`) keeps the copy.
fn counter(narrows: bool) -> usize {
    let mut f = MFunction::<bool>::new("counter");
    f.classes = vec![false, true];
    let mut block = Block { id: 0, ..Block::default() };
    block.insts.push(op("load", vec![Operand::Def(v(0))]));
    if narrows {
        block.insts.push(op("dec", vec![Operand::Def(v(0)), Operand::Use(v(0))]));
    }
    block.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(v(1)), Operand::Use(v(0))]));
    block.insts.push(op("compare", vec![Operand::Use(v(1))]));
    block.insts.push(op("store", vec![Operand::Use(v(0))]));
    block.insts.push(ret());
    f.blocks = vec![block];
    let mut converted = to_lir::<Narrowing<true>>(&f, regs()).expect("converts");
    converted.coalesce(regs(), false);
    converted.body.blocks.iter().flat_map(|b| b.insns.iter()).filter(|i| i.copy_of().is_some()).count()
}

#[test]
fn test_a_target_can_decline_a_join_that_takes_a_memory_form_from_a_value() {
    assert_eq!(counter(true), 1, "the copy into the narrow class was joined");
}

/// The same rule joins where the value has no memory form to lose.
/// The `dec` and the compare copy in different blocks, one of them in a loop.
fn counter_in_a_loop(dec_in_loop: bool) -> usize {
    let mut f = MFunction::<bool>::new("counter");
    f.classes = vec![false, true];
    let mut entry = Block { id: 0, ..Block::default() };
    entry.insts.push(op("load", vec![Operand::Def(v(0))]));
    let mut body = Block { id: 1, ..Block::default() };
    let dec = op("dec", vec![Operand::Def(v(0)), Operand::Use(v(0))]);
    let copy =
        [Inst::new(Kind::Copy, vec![Operand::Def(v(1)), Operand::Use(v(0))]), op("compare", vec![Operand::Use(v(1))])];
    if dec_in_loop {
        entry.insts.extend(copy);
        body.insts.push(dec);
    } else {
        entry.insts.push(dec);
        body.insts.extend(copy);
    }
    body.insts.push(branch(1));
    let mut exit = Block { id: 2, ..Block::default() };
    exit.insts.push(op("store", vec![Operand::Use(v(0))]));
    exit.insts.push(ret());
    f.blocks = vec![entry, body, exit];
    let mut converted = to_lir::<Narrowing<true>>(&f, regs()).expect("converts");
    converted.coalesce(regs(), false);
    converted.body.blocks.iter().flat_map(|b| b.insns.iter()).filter(|i| i.copy_of().is_some()).count()
}

/// The same instructions, the same rule: only the block frequencies differ.
/// The memory form is worth keeping where the `dec` runs more often than the
/// copy would.
#[test]
fn test_the_frequency_of_the_blocks_decides_a_join_that_takes_a_memory_form() {
    assert_eq!(counter_in_a_loop(true), 1, "the copy outside the loop was joined");
    assert_eq!(counter_in_a_loop(false), 0, "the copy in the loop was kept");
}

#[test]
fn test_a_join_that_takes_no_memory_form_goes_ahead() {
    assert_eq!(counter(false), 0, "the copy was kept");
}

/// A copy a split puts at the top of a block stands beside no instruction, so
/// it was numbered 0 and written back from the function's first instruction:
/// when that was the copy out of an argument register, the new value was
/// copied out of the register too, `Copy [clone <- ebx]` (6502 lz4: a byte
/// copied from a pair, `Symbol rc35 is undefined`).
#[test]
fn test_a_copy_a_split_makes_at_a_block_top_does_not_copy_the_argument_register() {
    let mut f = across_a_call(4);
    f.blocks[0].insts[0] = Inst::new(Kind::Copy, vec![Operand::Def(v(0)), Operand::Use(Reg::Phys(RegId::EBX))]);
    // an empty block on the loop's exit edge, where a split puts its copy
    f.blocks.insert(2, Block { id: 3, ..Block::default() });
    let mut f = lowered(f);
    llrm_spike_mf::tolir::allocate_greedy::<Flat>(&mut f, regs(), false).expect("allocates");
    let reads_argument = f
        .blocks
        .iter()
        .flat_map(|block| &block.insts)
        .filter(|inst| {
            inst.kind == Kind::Copy && inst.operands.iter().any(|o| matches!(o, Operand::Use(Reg::Phys(RegId::EBX))))
        })
        .count();
    assert_eq!(reads_argument, 1, "{f:#?}");
}

/// Two classes with the same registers in a different order; a value of the
/// second costs twice as much to spill (a pair of bytes next to a byte).
struct Scaled;

impl Target for Scaled {
    type Class = u8;

    fn meet(
        one: u8,
        other: u8,
    ) -> Option<u8> {
        (one == other).then_some(one)
    }

    fn any() -> u8 {
        0
    }

    fn candidates(class: u8) -> Vec<RegId> {
        if class == 0 { vec![RegId::EBX, RegId::ECX] } else { vec![RegId::ECX, RegId::EBX] }
    }

    fn view(
        root: RegId,
        _: u8,
    ) -> RegId {
        root
    }

    fn root(register: RegId) -> RegId {
        register
    }

    fn reserved(root: RegId) -> bool {
        root == RegId::ESP
    }

    fn caller_saved() -> Vec<RegId> {
        vec![RegId::EBX, RegId::ECX]
    }

    fn spill_weight_scale(order: &[RegId]) -> f32 {
        if order[0] == RegId::ECX { 2.0 } else { 1.0 }
    }

    fn spill_store(
        _: u8,
        register: Reg,
        slot: i32,
    ) -> Option<Inst> {
        Some(Inst::new(Kind::Op("st"), vec![Operand::Frame(slot), Operand::Use(register)]))
    }

    fn spill_load(
        _: u8,
        register: Reg,
        slot: i32,
    ) -> Option<Inst> {
        Some(Inst::new(Kind::Op("ld"), vec![Operand::Def(register), Operand::Frame(slot)]))
    }
}

/// Three values read alike in a loop over two registers: one is spilled. The
/// value that costs more to spill (`v{dear}`, class 1) was spilled in two of
/// the three shapes as the weights ignored the class (z80: a pair spill is 12 B
/// against 6 for a byte).
#[test]
fn test_a_value_that_costs_more_to_spill_keeps_its_register() {
    for dear in 0..3u32 {
        let mut f = MFunction::<u8>::new("scaled");
        f.classes = (0..3).map(|n| u8::from(n == dear)).collect();
        let mut entry = Block { id: 0, ..Block::default() };
        for n in 0..3 {
            entry.insts.push(op("load", vec![Operand::Def(v(n))]));
        }
        let mut body = Block { id: 1, ..Block::default() };
        for n in 0..3 {
            body.insts.push(op("store", vec![Operand::Use(v(n))]));
        }
        body.insts.push(branch(1));
        f.blocks = vec![entry, body];
        let assignment = llrm_spike_mf::tolir::allocate_greedy::<Scaled>(&mut f, regs(), false).expect("allocates");
        // a spilled value is rewritten into pieces; the kept one is still its
        // own register
        let kept = f.blocks[0].insts.iter().any(|i| i.operands.first() == Some(&Operand::Def(v(dear))));
        drop(assignment);
        assert!(kept, "v{dear} costs twice to spill and was spilled");
    }
}

/// A constant materialised for a call stood under no place, so its row (and
/// the compare's line before it) covered it: the argument of a call was listed
/// under the line of the branch before the block (6502 -O0, c.c line 3 for
/// the `lda #10` of line 5). One that feeds an unlocated instruction that
/// feeds a located one takes that one's place too.
#[test]
fn an_unlocated_instruction_takes_the_place_of_the_one_it_feeds() {
    let mut f = MFunction::<()>::new("places");
    let mut call = op("call", vec![Operand::Use(v(1))]);
    call.origin = 5;
    let mut block = Block { id: 0, ..Block::default() };
    block.insts =
        vec![op("const", vec![Operand::Def(v(0))]), op("add", vec![Operand::Def(v(1)), Operand::Use(v(0))]), call];
    f.blocks = vec![block];
    f.place_unlocated();
    let origins: Vec<u32> = f.blocks[0].insts.iter().map(|one| one.origin).collect();
    assert_eq!(origins, vec![5, 5, 5]);
}

/// Every unlocated instruction took a neighbour's place, so a bare jump at a
/// block top and what follows the last located instruction were listed under
/// a source line the pin gives line 0.
#[test]
fn an_unlocated_instruction_that_feeds_nothing_stays_unplaced() {
    let mut f = MFunction::<()>::new("places");
    let mut call = op("call", vec![]);
    call.origin = 5;
    let mut block = Block { id: 0, ..Block::default() };
    block.insts = vec![op("jump", vec![]), op("const", vec![Operand::Def(v(0))]), call, op("tail", vec![])];
    f.blocks = vec![block];
    f.place_unlocated();
    let origins: Vec<u32> = f.blocks[0].insts.iter().map(|one| one.origin).collect();
    assert_eq!(origins, vec![0, 0, 5, 0]);
}

/// A copy the allocator adds (a tied use, a phi's incoming value) stood under
/// no source place, so the line table put its row under the line before it.
#[test]
fn a_copy_added_for_an_instruction_or_a_phi_has_the_origin_of_its_neighbour() {
    let mut f = MFunction::<()>::new("copies");
    f.classes = vec![(); 3];
    let mut add = op("add", vec![Operand::Def(v(1)), Operand::Use(v(0)), Operand::Use(v(0))]);
    add.ties = vec![(0, 1)];
    add.origin = 7;
    let mut entry = Block { id: 0, ..Block::default() };
    entry.insts.push(op("load", vec![Operand::Def(v(0))]));
    entry.insts.push(add);
    let mut jump = branch(1);
    jump.origin = 8;
    entry.insts.push(jump);
    let mut next = Block { id: 1, ..Block::default() };
    next.phis.push(llrm_spike_mf::Phi { result: v(2), incoming: vec![(0, v(1))] });
    next.insts.push(ret());
    f.blocks = vec![entry, next];
    let f = lowered(f);
    for block in &f.blocks {
        for inst in block.insts.iter().filter(|inst| inst.kind == Kind::Copy) {
            let beside = block.insts.iter().find(|one| one.origin != 0).map(|one| one.origin);
            if block.id == 0 {
                assert_ne!(inst.origin, 0, "copy {:?} has no place beside {beside:?}", inst.operands);
            }
        }
    }
}

/// The coalescer makes an instruction again where a copy was (the literal for
/// a second loop value) and the clone shares the original's `at`. The
/// scheduler put the originals back by `at`, so both came back as the first:
/// two definitions of one value, the other never set (arm64 `phi_zero`).
#[test]
fn test_the_scheduler_puts_back_each_instruction_not_the_first_with_its_position() {
    use llrm_codegen::model::ir::Held;
    let mut f = MFunction::<()>::new("clones");
    f.classes = vec![(); 3];
    let mut entry = Block { id: 0, ..Block::default() };
    let mut zero = op("ldi", vec![Operand::Def(v(0)), Operand::Imm(0)]);
    zero.rematerializable = true;
    entry.insts.push(zero);
    entry.insts.push(op("store", vec![Operand::Use(v(0))]));
    entry.insts.push(ret());
    f.blocks = vec![entry];
    let f = lowered(f);
    let mut converted = to_lir::<Flat>(&f, regs()).expect("converts");
    let mut body = converted.body.clone();
    body.blocks[0]
        .insns
        .edit(
            |insns| {
                let mut again = (*insns[0]).clone();
                again.defines = vec![3];
                again.what.as_mut().expect("semantics").dests = vec![Loc::Held(Held { value: 3, width: 1, offset: 0 })];
                insns.insert(1, std::sync::Arc::new(again));
            },
        );
    converted.body = body;
    converted.schedule(&f, regs());
    let defined: Vec<u32> = converted.body.blocks[0].insns.iter().flat_map(|one| one.defines.clone()).collect();
    assert!(defined.contains(&1) && defined.contains(&3), "both definitions survive: {defined:?}");
}

/// One value read by `reads` instructions over several blocks, then copied
/// `copies` times: every join priced all of the surviving value's uses again,
/// so the pricing cost `copies x reads` operand visits (the 6502's `switch`
/// spent 38% of its compile in it). The uses are summed by kind once, and the
/// instructions a join rewrites move from one value's sum to the other's.
#[test]
fn test_pricing_the_joins_of_a_value_does_not_read_its_uses_again() {
    let (blocks, per_block, copies) = (6, 10, 10);
    let reads = blocks * per_block;
    let mut f = MFunction::<()>::new("hot");
    f.classes = vec![(); 1 + copies];
    let mut all = Vec::new();
    for id in 0..blocks as u32 {
        let mut block = Block { id, ..Block::default() };
        if id == 0 {
            block.insts.push(op("load", vec![Operand::Def(v(0))]));
        }
        for _ in 0..per_block {
            block.insts.push(op("store", vec![Operand::Use(v(0))]));
        }
        if id + 1 < blocks as u32 {
            block.insts.push(branch(id + 1));
        } else {
            for copy in 1..=copies as u32 {
                block.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(v(copy)), Operand::Use(v(0))]));
                block.insts.push(op("store", vec![Operand::Use(v(copy))]));
            }
            block.insts.push(ret());
        }
        all.push(block);
    }
    f.blocks = all;
    let f = lowered(f);
    let mut converted = to_lir::<Flat>(&f, regs()).expect("converts");
    let before = llrm_spike_mf::tolir::operand_visits();
    converted.coalesce(regs(), false);
    let visits = llrm_spike_mf::tolir::operand_visits() - before;
    assert_eq!(converted.joined().iter().count(), copies, "premise: every copy joins");
    assert!(visits <= copies, "{visits} operand scans for {reads} reads and {copies} joins");
}

/// `x = add y, y` tied to its first source copied only the tied use: `y` was
/// read again by the add, stayed live beside `x`, and the two could not share
/// a register (`move.l (a0), d1; move.l d1, d0; add.l d1, d0` for `y + y`,
/// 8 B in the m68k seeds). The pin reads the copy for every use of the source
/// (`processTiedPairs`).
#[test]
fn test_a_tied_instruction_reads_the_copy_for_every_use_of_its_source() {
    let mut f = MFunction::<()>::new("double");
    f.classes = vec![(); 2];
    let mut entry = Block { id: 0, ..Block::default() };
    entry.insts.push(op("load", vec![Operand::Def(v(0))]));
    let mut add = op("add", vec![Operand::Def(v(1)), Operand::Use(v(0)), Operand::Use(v(0))]);
    add.ties = vec![(0, 1)];
    entry.insts.push(add);
    entry.insts.push(op("store", vec![Operand::Use(v(1))]));
    entry.insts.push(ret());
    f.blocks = vec![entry];
    let f = lowered(f);
    let add = f.blocks[0].insts.iter().find(|inst| matches!(inst.kind, Kind::Op("add"))).expect("the add");
    assert_eq!(add.operands, vec![Operand::Def(v(1)), Operand::Use(v(1)), Operand::Use(v(1))], "{:?}", add.operands);
}

/// A value copied from another and live across a call is stored from the
/// other's register; the copy goes (`TargetInstrInfo::foldMemoryOperand`:
/// "straight COPY may fold as load/store"). arm64 `jpeg_single` -Os kept `mov
/// x10, x9; str x10, [sp, #88]` fifteen times where the pin stores `x9`.
#[test]
fn test_a_copy_whose_value_is_spilled_is_folded_into_the_store() {
    let mut f = MFunction::<()>::new("fold");
    f.classes = vec![(); 3];
    let mut only = Block { id: 0, ..Block::default() };
    only.insts.push(op("load", vec![Operand::Def(v(0))]));
    only.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(v(1)), Operand::Use(v(0))]));
    only.insts.push(op("add", vec![Operand::Def(v(0)), Operand::Use(v(0)), Operand::Use(v(0))]));
    only.insts.push(call());
    only.insts.push(op("add", vec![Operand::Def(v(2)), Operand::Use(v(1)), Operand::Use(v(0))]));
    only.insts.push(op("store", vec![Operand::Use(v(2))]));
    only.insts.push(ret());
    f.blocks = vec![only];
    let f = lowered(f);
    let back = rewritten(&f);
    assert_allocated(&back.function, &back.assignment);
    let insts = &back.function.blocks[0].insts;
    let copies = insts.iter().filter(|inst| inst.kind == Kind::Copy).count();
    assert_eq!(copies, 0, "the copy is the store: {insts:?}");
    assert!(insts.iter().any(|inst| inst.kind == Kind::Op("st")), "{insts:?}");
}

/// Remaking an argument load per value number (`argument_load_defs`) is the
/// x86 TII's alone: the spike targets (6502, z80, m68k) read no cell as
/// invariant by this rule, so their greedy keeps the path the parent had.
/// A body with an unwritten incoming-argument load is one the x86 rule takes.
#[test]
fn test_a_spike_target_takes_no_argument_load_to_remake_per_value_number() {
    use llrm_codegen::greedy::remat::argument_load_insns;
    use llrm_codegen::model::ir::{Addr, Held, Mem, Semantics, Space};
    use llrm_codegen::model::lir::Insn;
    let converted = to_lir::<Flat>(&lowered(across_a_call(1)), regs()).expect("converts");
    let mut body = converted.body.clone();
    let what = Semantics {
        name: Some("mov".into()),
        dests: vec![Loc::Held(Held { value: 900, width: 4, offset: 0 })],
        sources: vec![Loc::Mem(Mem::new(Some(Addr::new(Space::Frame, 8)), 4))],
        ..Semantics::new(Operation::Move)
    };
    let load = std::sync::Arc::new(Insn::new(9000, None, Some(what), vec![900], vec![]));
    body.blocks[0].insns.edit(|insns| insns.insert(0, load));
    assert_eq!(argument_load_insns(&body).len(), 1, "the x86 rule takes this load");
    assert!(converted.tii.argument_load_defs(&body).is_empty(), "the spike TII takes none");
}

/// A block that branches three ways, each way returning.
fn three_ways() -> MFunction<()> {
    let mut f = MFunction::<()>::new("three");
    let mut entry = Block { id: 7, ..Block::default() };
    let mut switch = op("switch", vec![Operand::Block(8), Operand::Block(9), Operand::Block(10)]);
    switch.terminator = true;
    entry.insts.push(switch);
    f.blocks.push(entry);
    for id in 8..=10 {
        f.blocks.push(Block { id, insts: vec![ret()], phis: Vec::new() });
    }
    f
}

fn shares(f: &MFunction<()>) -> Vec<f64> {
    let body = to_lir::<Flat>(f, regs()).expect("converts").body;
    let frequencies = llrm_codegen::liveness::blockfrequency::MachineBlockFrequencyInfo::of(&body);
    (1..4).map(|at| frequencies.get_block_freq_relative_to_entry_block(at)).collect()
}

/// A target that states the IR's branch odds gets them in greedy's block
/// frequencies: a branch the IR makes 90/5/5 was weighed 1/3 each (seed 126,
/// m68k: the hint split cost 0.75 where the pin's was 1.333).
#[test]
fn test_the_odds_a_function_states_are_the_block_frequencies_greedy_sees() {
    let mut f = three_ways();
    assert_eq!(shares(&f).iter().map(|share| (share * 100.0).round()).collect::<Vec<_>>(), [33.0, 33.0, 33.0]);
    let share = |n, d| llrm_mir::blockfrequency::BranchProbability::new(n, d);
    f.odds = Some(
        [((7, 8), (share(90, 100), 0)), ((7, 9), (share(5, 100), 1)), ((7, 10), (share(5, 100), 2))]
            .into_iter()
            .collect(),
    );
    assert_eq!(shares(&f).iter().map(|share| (share * 100.0).round()).collect::<Vec<_>>(), [90.0, 5.0, 5.0]);
}

/// An edge a pass made states no odds and takes the share the others leave.
#[test]
fn test_an_edge_with_no_stated_odds_takes_the_share_the_others_leave() {
    let share = |n, d| llrm_mir::blockfrequency::BranchProbability::new(n, d);
    let mut f = three_ways();
    f.odds = Some([((7, 8), (share(50, 100), 0))].into_iter().collect());
    assert_eq!(shares(&f).iter().map(|share| (share * 100.0).round()).collect::<Vec<_>>(), [50.0, 25.0, 25.0]);
}

/// A block put on an edge keeps the edge's odds, and a block that takes over
/// a branch takes its odds.
#[test]
fn test_odds_follow_a_split_edge_and_a_taken_over_branch() {
    let share = |n, d| llrm_mir::blockfrequency::BranchProbability::new(n, d);
    let mut f = three_ways();
    f.odds = Some([((7, 8), (share(90, 100), 0)), ((7, 9), (share(10, 100), 1))].into_iter().collect());
    f.split_odds(7, 8, 11);
    let odds = f.odds.clone().unwrap();
    assert_eq!(odds[&(7, 11)].0, share(90, 100));
    assert_eq!(odds[&(11, 8)].0, llrm_mir::blockfrequency::BranchProbability::get_one());
    assert!(!odds.contains_key(&(7, 8)));
    f.move_odds(7, 12);
    let odds = f.odds.unwrap();
    assert_eq!(odds[&(12, 9)].0, share(10, 100));
    assert!(odds.keys().all(|(from, _)| *from != 7));
}

/// A call whose callee is known to write one register destroys that one: it
/// came out as every caller-saved register, so a value kept across a call to a
/// leaf that never touches it still went to the stack (recpow -Os: six
/// callee-saved saves around a call to a function writing three registers).
#[test]
fn test_a_call_with_known_callee_writes_clobbers_only_those() {
    let mut f = across_a_call(2);
    f.blocks[2].insts[0].call_clobbers = Some(std::sync::Arc::new([RegId::EBX].into_iter().collect()));
    let converted = to_lir::<Flat>(&lowered(f), regs()).expect("converts");
    let call = &converted.body.blocks[2].insns[0];
    assert_eq!(call.clobbers.iter().copied().collect::<Vec<_>>(), vec![RegId::EBX], "{call:?}");
}

/// An instruction `[Def, Use(reserved), Use]` whose tie row numbers the address
/// as the pin does: the reserved register is no source here, so the pair must
/// move with it. Unfixed the pair named source 1 of one source and the tie went
/// unseen (nbody_single's `MOV32jo_WB`, three cells refused).
#[test]
fn test_a_tie_is_numbered_after_a_dropped_reserved_operand() {
    let mut write_back = op("wb", vec![Operand::Def(v(0)), Operand::Use(Reg::Phys(RegId::ESP)), Operand::Use(v(1))]);
    write_back.ties = vec![(0, 2)];
    let mut f = MFunction::<()>::new("wb");
    f.classes = vec![(); 2];
    f.blocks =
        vec![Block { id: 0, insts: vec![op("load", vec![Operand::Def(v(1))]), write_back, ret()], ..Block::default() }];
    let converted = to_lir::<Flat>(&f, regs()).expect("converts");
    let what = converted.body.blocks[0].insns[1].what.as_ref().expect("semantics");
    assert_eq!(what.sources.len(), 1, "the reserved register is no source");
    assert_eq!(what.tied, Some(vec![(0, 0)]));
}

/// The control: with nothing dropped the pair is the operand positions, as the
/// description's row has it.
#[test]
fn test_a_tie_with_nothing_dropped_keeps_its_operand_numbers() {
    let mut add = op("add", vec![Operand::Def(v(0)), Operand::Use(v(1)), Operand::Use(v(2))]);
    add.ties = vec![(0, 2)];
    let mut f = MFunction::<()>::new("add");
    f.classes = vec![(); 3];
    f.blocks = vec![Block {
        id: 0,
        insts: vec![op("load", vec![Operand::Def(v(1))]), op("load", vec![Operand::Def(v(2))]), add, ret()],
        ..Block::default()
    }];
    let converted = to_lir::<Flat>(&f, regs()).expect("converts");
    let what = converted.body.blocks[0].insns[2].what.as_ref().expect("semantics");
    assert_eq!(what.tied, Some(vec![(1, 0)]));
    let plain = op("copy_like", vec![Operand::Def(v(0)), Operand::Use(v(1))]);
    f.blocks[0].insts[2] = plain;
    let converted = to_lir::<Flat>(&f, regs()).expect("converts");
    assert_eq!(converted.body.blocks[0].insns[2].what.as_ref().expect("semantics").tied, None, "no ties: the rows say");
}

/// A diamond whose head writes ebx, an arm that also writes it when
/// `arm_writes`, and a join that reads it.
fn ebx_across_a_diamond(arm_writes: bool) -> MFunction<()> {
    let mut f = MFunction::<()>::new("diamond");
    f.classes = vec![(); 1];
    let mut head = Block { id: 0, ..Block::default() };
    head.insts.push(op("set", vec![Operand::Def(Reg::Phys(RegId::EBX))]));
    head.insts.push(branch(2));
    let mut arm = Block { id: 1, ..Block::default() };
    if arm_writes {
        arm.insts.push(op("set", vec![Operand::Def(Reg::Phys(RegId::EBX))]));
    }
    let mut jump = op("jump", vec![Operand::Block(3)]);
    jump.terminator = true;
    jump.barrier = true;
    arm.insts.push(jump);
    let other = Block { id: 2, ..Block::default() };
    let mut join = Block { id: 3, ..Block::default() };
    join.insts.push(op("get", vec![Operand::Def(v(0)), Operand::Use(Reg::Phys(RegId::EBX))]));
    join.insts.push(ret());
    f.blocks = vec![head, arm, other, join];
    f
}

/// `ssa_pins` read a physical register only in the block that wrote it, so an
/// i64 result's low word copied before a select's split refused the function
/// (f302, f334 of select_of_constants, three levels each). A join sees the one
/// value both paths leave.
#[test]
fn test_a_join_reads_the_physical_register_both_paths_leave() {
    let converted = llrm_spike_mf::tolir::to_ssa_lir::<Flat>(&ebx_across_a_diamond(false), regs()).expect("converts");
    let written = converted.body.blocks[0].insns[0].defines[0];
    let read = &converted.body.blocks[3].insns[0];
    assert_eq!(read.uses, vec![written], "the join reads the head's value");
}

/// The control: where the arms disagree a merge needs a phi, which a physical
/// register has none of here, and the read stays refused by name.
#[test]
fn test_a_join_after_two_different_writes_is_still_refused() {
    let why = match llrm_spike_mf::tolir::to_ssa_lir::<Flat>(&ebx_across_a_diamond(true), regs()) {
        Ok(_) => panic!("converted"),
        Err(why) => why,
    };
    assert!(why.contains("is read in block 3 without a write in it"), "{why}");
}

/// `[compare (sets_flags), save (reads the flags register by name)]`: with
/// `read` the save names it, without it nothing does.
fn compare_then(read: bool) -> MFunction<()> {
    let mut f = MFunction::<()>::new("flags");
    f.classes = vec![(); 2];
    let mut compare = op("cmp", vec![Operand::Use(v(0)), Operand::Use(v(0))]);
    compare.sets_flags = true;
    let save = if read {
        op("save", vec![Operand::Def(v(1)), Operand::Use(Reg::Phys(RegId::EDX))])
    } else {
        op("copy_of", vec![Operand::Def(v(1)), Operand::Use(v(0))])
    };
    f.blocks = vec![Block {
        id: 0,
        insts: vec![op("load", vec![Operand::Def(v(0))]), compare, save, ret()],
        ..Block::default()
    }];
    f
}

/// An instruction that `sets_flags` leaves the flags register a value where a
/// later instruction of its block reads that register by name: the read saw
/// none and was refused as crossing blocks (`CCR_SAVE` in
/// word_compare_branches, at three levels). The value is last in the lists,
/// after the instruction's own.
#[test]
fn test_a_flag_setter_leaves_the_value_a_named_read_sees() {
    let converted = llrm_spike_mf::tolir::to_ssa_lir::<Flat>(&compare_then(true), regs()).expect("converts");
    let insns = &converted.body.blocks[0].insns;
    let (compare, save) = (&insns[1], &insns[2]);
    assert_eq!(compare.defines.len(), 1, "the flags value");
    assert_eq!(save.uses, compare.defines, "the save reads it");
    assert_eq!(compare.delivers.len(), 1);
}

/// The control: with no named read the setter defines nothing, as before.
#[test]
fn test_a_flag_setter_nothing_reads_defines_nothing() {
    let converted = llrm_spike_mf::tolir::to_ssa_lir::<Flat>(&compare_then(false), regs()).expect("converts");
    assert!(converted.body.blocks[0].insns[1].defines.is_empty());
}

/// A word class of four roots whose low bytes all exist, and a byte class
/// that allows only two of them (m68k: every register has a word; `Dr16`
/// allows only the data registers'). The word class prefers the two the
/// byte class lacks.
struct LowBytes;

impl Target for LowBytes {
    /// Whether the class is the byte one.
    type Class = bool;

    fn meet(
        a: bool,
        b: bool,
    ) -> Option<bool> {
        Some(a || b)
    }

    fn any() -> bool {
        false
    }

    fn candidates(byte: bool) -> Vec<RegId> {
        if byte { vec![RegId::EAX, RegId::EBX] } else { vec![RegId::ECX, RegId::EDX, RegId::EAX, RegId::EBX] }
    }

    fn view(
        root: RegId,
        byte: bool,
    ) -> RegId {
        if byte { regs().lane_register(root, 0, 1).expect("a low byte") } else { root }
    }

    fn root(register: RegId) -> RegId {
        regs().root(register)
    }

    fn reserved(_: RegId) -> bool {
        false
    }

    fn caller_saved() -> Vec<RegId> {
        vec![]
    }
}

/// The joins put a byte value inside the word it was copied from; a split of
/// the word around its byte reader took the word class's order, as the reader
/// reads a lane, and the byte read came from `cl`, which its class does not
/// allow (m68k `tst.w %a1`, refused by the encoder; QB suggest.c and gpaint.c
/// with the pin's joins). `getMatchingSuperRegClass` keeps a register only if
/// its lane is in the reader's class.
#[test]
fn test_a_split_read_through_a_lane_keeps_a_register_whose_lane_the_reader_allows() {
    let mut f = MFunction::<bool>::new("lanes");
    f.classes = vec![false, true];
    let mut block = Block { id: 0, ..Block::default() };
    block.insts.push(op("load", vec![Operand::Def(v(0))]));
    block.insts.push(Inst::new(Kind::Copy, vec![Operand::Def(v(1)), Operand::Use(v(0))]));
    block.insts.push(op("set", vec![Operand::Def(Reg::Phys(RegId::EAX)), Operand::Def(Reg::Phys(RegId::EBX))]));
    block.insts.push(op("get", vec![Operand::Use(Reg::Phys(RegId::EAX)), Operand::Use(Reg::Phys(RegId::EBX))]));
    block.insts.push(op("testb", vec![Operand::Use(v(1))]));
    block.insts.push(op("push", vec![Operand::Use(v(0))]));
    block.insts.push(ret());
    f.blocks = vec![block];
    let mut converted = to_lir::<LowBytes>(&f, regs()).expect("converts");
    converted.coalesce(regs(), false);
    let order = |value: u32| converted.order(value);
    let inputs = converted.inputs(regs(), &order);
    let mut frame = llrm_spike_mf::tolir::SpikeFrame::of(&f);
    let decided = decide_with_split(&inputs, Mode::Inline { frame: &mut frame }, true).expect("allocates");
    let back = from_lir::<LowBytes>(&f, &converted, &decided, regs()).expect("writes back");
    let tested: Vec<RegId> = back.function.blocks[0]
        .insts
        .iter()
        .filter(|inst| inst.kind == Kind::Op("testb"))
        .filter_map(|inst| match inst.operands[0] {
            Operand::Use(Reg::Phys(register)) => Some(register),
            Operand::Use(Reg::Virt(value)) => back.assignment.0.get(value as usize).copied(),
            _ => None,
        })
        .collect();
    assert_eq!(tested.len(), 1, "{:?}", back.function.blocks[0].insts);
    assert!(
        [RegId::EAX, RegId::EBX].contains(&regs().root(tested[0])),
        "testb reads {:?}: {:?}",
        tested[0],
        back.function.blocks[0].insts
    );
}
