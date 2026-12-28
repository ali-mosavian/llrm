use std::sync::Arc;

use llrm_lir::registers::RegId;

use super::env::TargetEnv;
use super::{CoalescerEnv, JoinResult, PinnedCopies, join_copy, register_coalescer::State};
use crate::liveness::liveintervals::LiveIntervals;
use crate::model::ir::{Held, Loc, Operation, Semantics};
use crate::model::lir::{Block, Insn, LirBlock, LirBody};
use crate::support::hash::IndexMap;

struct AnyClass;

impl CoalescerEnv for AnyClass {
    fn can_share(
        &self,
        _a: u32,
        _b: u32,
    ) -> bool {
        true
    }
}

fn held(value: u32) -> Loc {
    Loc::Held(Held { value, width: 4, offset: 0 })
}

fn copy(
    dst: u32,
    src: u32,
) -> Arc<Insn> {
    let what = Semantics {
        name: Some("mov".into()),
        dests: vec![held(dst)],
        sources: vec![held(src)],
        ..Semantics::new(Operation::Move)
    };
    Arc::new(Insn::new(0, None, Some(what), vec![dst], vec![src]))
}

/// A definition of `v` from nothing: not a copy.
fn def(v: u32) -> Arc<Insn> {
    let what = Semantics {
        name: Some("mov".into()),
        dests: vec![held(v)],
        sources: vec![Loc::Imm(crate::model::ir::Imm { value: 7, width: 4, address: None })],
        ..Semantics::new(Operation::Move)
    };
    Arc::new(Insn::new(0, None, Some(what), vec![v], vec![]))
}

/// A definition of `v` from a read of memory: not a copy, and not cheap to
/// make again.
fn load(v: u32) -> Arc<Insn> {
    let what = Semantics {
        name: Some("mov".into()),
        dests: vec![held(v)],
        sources: vec![Loc::Mem(crate::model::ir::Mem::new(None, 0))],
        ..Semantics::new(Operation::Move)
    };
    Arc::new(Insn::new(0, None, Some(what), vec![v], vec![]))
}

fn read(v: u32) -> Arc<Insn> {
    Arc::new(Insn::new(0, None, None, vec![], vec![v]))
}

fn body(blocks: &[(&[Arc<Insn>], &[i64])]) -> LirBody {
    let made = blocks
        .iter()
        .enumerate()
        .map(|(at, (insns, succ))| {
            Block::from(LirBlock { succ: succ.to_vec().into(), ..LirBlock::new(at as i64, insns.to_vec()) })
        })
        .collect();
    LirBody::new("joined", 0, made, IndexMap::default(), IndexMap::default())
}

fn names(lis: &LiveIntervals) -> Vec<(Vec<u32>, Vec<u32>)> {
    lis.blocks().iter().flatten().map(|one| (one.defines.clone(), one.uses.clone())).collect()
}

/// The join is right when the intervals it left are the ones a fresh
/// computation makes over the function as edited, and at least one was
/// compared (a check that compares nothing passes anything).
fn assert_consistent(
    lis: &LiveIntervals,
    was: &LirBody,
    at_least: usize,
) {
    assert!(lis.assert_intervals_cover_afresh(&lis.body_like(was)) >= at_least);
}

/// `v1 := def; v2 := mov v1; read v2`: the copy goes and the value is one.
#[test]
fn test_a_copy_between_values_that_do_not_overlap_is_joined_and_removed() {
    let (a, c, r) = (def(1), copy(2, 1), read(2));
    let was = body(&[(&[Arc::clone(&a), Arc::clone(&c), Arc::clone(&r)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    let result = join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Joined);
    let kept = names(&lis);
    assert_eq!(kept.len(), 2, "the copy is gone");
    let survivor = kept[0].0[0];
    assert_eq!(kept[1], (vec![], vec![survivor]), "the read names the value the def does");
    assert!(!lis.has_interval(if survivor == 1 { 2 } else { 1 }), "the absorbed interval is gone");
    assert_consistent(&lis, &was, 1);
}

/// A join renamed the instruction that named the absorbed value into a new
/// one (a new identity, a rebuilt slot index): the pin's `setReg` edits the
/// operand where the instruction stands. Both survivors keep their identity.
#[test]
fn test_a_join_renames_the_instructions_that_name_the_absorbed_value_in_place() {
    let (a, c, r) = (def(1), copy(2, 1), read(2));
    let was = body(&[(&[Arc::clone(&a), Arc::clone(&c), Arc::clone(&r)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id());
    let ids: Vec<u64> = lis.blocks().iter().flatten().map(|one| one.id()).collect();
    assert_eq!(ids, vec![a.id(), r.id()], "the def and the read are the instructions they were");
}

/// `v1 := def; v2 := mov v1` and nothing reads `v2`: the copy is dead, and so
/// then is the definition it alone read. Only the copy went, leaving a `v1`
/// that nothing reads (C5: `eliminateDeadDefs` was not run).
#[test]
fn test_a_dead_copy_takes_the_definition_only_it_read() {
    let (a, c) = (def(1), copy(2, 1));
    let was = body(&[(&[Arc::clone(&a), Arc::clone(&c)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    let result = join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Joined);
    assert!(names(&lis).is_empty(), "both the copy and the def are gone: {:?}", names(&lis));
}

/// `v1 := call; v2 := mov v1` and nothing reads `v2`: the copy goes, the call
/// stays. Run on the sweep's regparm3 matrix callers (#4152) it erased the
/// calls whose delivered value nothing read: wrong output.
#[test]
fn test_a_dead_copy_does_not_take_a_call_that_delivered_its_source() {
    let what = Semantics { name: Some("call".into()), ..Semantics::new(Operation::Call) };
    let mut call = Insn::new(0, None, Some(what), vec![1], vec![]);
    call.delivers = vec![(Held { value: 1, width: 4, offset: 0 }, llrm_lir::registers::RegId::EAX)];
    let (call, c) = (Arc::new(call), copy(2, 1));
    let was = body(&[(&[Arc::clone(&call), Arc::clone(&c)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    let result = join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Joined);
    assert_eq!(names(&lis), vec![(vec![1], vec![])], "the call stays, the copy goes");
}

/// `v25 := mov v24; v25 += v3` (`v3` dies), `v3 := mov v25`, then `v25 += v25`
/// reads that value and writes a new one. Commuting the first add to write `v3`
/// rewrote the second add whole, its definition too, so the value it made was
/// named `v3` and its reader named `v25` (m16 `decode` of a canonical Huffman
/// table: the code of the next bit was read from the wrong register).
#[test]
fn test_commuting_a_def_leaves_a_reader_that_redefines_the_value_alone() {
    let op = |dest: u32, source: u32| {
        let what = Semantics {
            name: Some("add".into()),
            dests: vec![held(dest)],
            sources: vec![held(dest), held(source)],
            ..Semantics::new(Operation::Binary)
        };
        Arc::new(Insn::new(0, None, Some(what), vec![dest], vec![dest, source]))
    };
    let copy_back = copy(3, 25);
    let insns = [load(3), load(24), copy(25, 24), op(25, 3), Arc::clone(&copy_back), op(25, 25), read(25), read(3)];
    let was = body(&[(&insns, &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(3);
    lis.interval(25);
    super::join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), copy_back.id());
    let after = lis.body_like(&was);
    let all: Vec<_> = after.blocks.iter().flat_map(|one| one.insns.iter()).collect();
    let (add, read) = (all[all.len() - 3], all[all.len() - 2]);
    assert_eq!(read.uses, add.defines, "the read of the second add's value names what the add defines");
}

/// `v1` redefined while `v2` (a copy of its first value) is live: the join
/// would make `v2` read the new value. The copy stays and nothing changes.
#[test]
fn test_a_copy_whose_source_is_redefined_while_the_copy_lives_is_not_joined() {
    let (a, c, b, r1, r2) = (load(1), copy(2, 1), load(1), read(1), read(2));
    let insns = [a, Arc::clone(&c), b, r1, r2];
    let was = body(&[(&insns, &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    let result = join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Deferred);
    assert_eq!(names(&lis).len(), 5, "no instruction was erased");
    assert!(lis.has_interval(1) && lis.has_interval(2));
    assert_consistent(&lis, &was, 2);
}

/// `v1 := def; v2 := mov v1; v1 := mov v2; read v1`: after joining, the second
/// copy is an identity too, and goes with the first.
#[test]
fn test_copies_back_and_forth_are_both_removed() {
    let (a, c, back, r) = (def(1), copy(2, 1), copy(1, 2), read(1));
    let was = body(&[(&[a, Arc::clone(&c), back, r], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    assert_eq!(join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id()), JoinResult::Joined);
    let kept = names(&lis);
    assert_eq!(kept.len(), 2, "the def and the read are left: {kept:?}");
    assert_consistent(&lis, &was, 1);
}

/// A copy across a block edge: the value is live through the diamond's arms.
#[test]
fn test_a_copy_in_one_block_for_a_read_in_a_later_one_is_joined() {
    let (a, c, r) = (def(1), copy(2, 1), read(2));
    let was = body(&[(&[Arc::clone(&a), Arc::clone(&c)], &[1, 2]), (&[], &[2]), (&[Arc::clone(&r)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    assert_eq!(join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id()), JoinResult::Joined);
    assert_eq!(names(&lis).len(), 2);
    assert_consistent(&lis, &was, 1);
}

/// The interval with more segments stays (`size()`): `v1` has a hole, `v2` is
/// one segment, so `v2` goes into `v1` although the copy reads `v1`.
#[test]
fn test_the_interval_with_more_segments_is_the_one_that_stays() {
    let (a, ra, b, c, r2, rb) = (def(1), read(1), def(1), copy(2, 1), read(2), read(1));
    let was = body(&[(&[a, ra, b, Arc::clone(&c), r2, rb], &[])]);
    let mut lis = LiveIntervals::new(&was);
    assert!(lis.interval(1).size() > lis.interval(2).size(), "the premise: v1 has the more segments");
    assert_eq!(join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id()), JoinResult::Joined);
    assert!(lis.has_interval(1) && !lis.has_interval(2), "v2 was absorbed");
    assert_consistent(&lis, &was, 1);
}

use super::driver::{MbbPriority, compare_mbb_priority, run};

fn priority(
    block: usize,
    depth: u32,
    is_split: bool,
    connectivity: usize,
) -> MbbPriority {
    MbbPriority { block, depth, is_split, connectivity, carried: 0 }
}

/// `compareMBBPriority`: the deeper loop, then the split edge, then the better
/// connected, then the lower number.
#[test]
fn test_blocks_are_ordered_by_depth_then_split_edge_then_connectivity_then_number() {
    let mut blocks = vec![
        priority(0, 0, false, 2),
        priority(1, 1, false, 2),
        priority(2, 1, true, 2),
        priority(3, 1, false, 4),
        priority(4, 1, false, 4),
    ];
    blocks.sort_by(compare_mbb_priority);
    assert_eq!(blocks.iter().map(|one| one.block).collect::<Vec<_>>(), vec![2, 3, 4, 1, 0]);
}

/// DEVIATE C15: of two blocks the pin orders alike, the one that reads more
/// loop-carried values goes first; depth, split edge and connectivity still
/// rank above it.
#[test]
fn test_a_carried_value_breaks_only_a_tie_of_depth_split_edge_and_connectivity() {
    let carried =
        |block, depth, connectivity, carried| MbbPriority { carried, ..priority(block, depth, false, connectivity) };
    let mut blocks = vec![carried(1, 1, 2, 0), carried(2, 1, 2, 3), carried(3, 1, 4, 0), carried(4, 0, 2, 9)];
    blocks.sort_by(compare_mbb_priority);
    assert_eq!(blocks.iter().map(|one| one.block).collect::<Vec<_>>(), vec![3, 2, 1, 4]);
}

/// A chain of copies in one block is all joined by one round: one value stays.
#[test]
fn test_a_chain_of_copies_is_joined_to_one_value() {
    let (a, c1, c2, r) = (def(1), copy(2, 1), copy(3, 2), read(3));
    let was = body(&[(&[a, c1, c2, r], &[])]);
    let mut lis = LiveIntervals::new(&was);
    let stats = run(&mut lis, &AnyClass, &[0]);
    assert_eq!(stats.joined, 2);
    assert_eq!(stats.left, 0);
    let kept = names(&lis);
    assert_eq!(kept.len(), 2, "{kept:?}");
    assert_eq!(kept[0].0, kept[1].1, "the read names the value the def defines");
    assert_consistent(&lis, &was, 1);
}

/// Asked in the order the copies are tried: `can_share` is called once per
/// attempted join.
struct Recording {
    global: bool,
    asked: std::cell::RefCell<Vec<(u32, u32)>>,
}

impl CoalescerEnv for Recording {
    fn can_share(
        &self,
        a: u32,
        b: u32,
    ) -> bool {
        self.asked.borrow_mut().push((a.min(b), a.max(b)));
        true
    }

    fn joins_global_copies(&self) -> bool {
        self.global
    }
}

/// A target that reads the joins back (wasm's local numbering) got them by
/// matching the kept instructions' operands, which breaks when a pass reshapes
/// an instruction. The coalescer states them: every value of a copy chain
/// stands for the one that survives, and a value no join took stands for
/// itself.
#[test]
fn test_the_join_map_names_the_survivor_of_each_absorbed_value() {
    let (a, c1, c2, r) = (def(1), copy(2, 1), copy(3, 2), read(3));
    let was = body(&[(&[a, c1, c2, r], &[])]);
    let (_, map) = super::env::joined_with_map(&was, &AnyClass, &[0]);
    let survivor = map.survivor(1);
    assert_eq!((map.survivor(2), map.survivor(3)), (survivor, survivor), "{map:?}");
    assert!([1, 2, 3].contains(&survivor), "{survivor}");
    let (a, c, b, r1, r2) = (load(1), copy(2, 1), load(1), read(1), read(2));
    let was = body(&[(&[a, c, b, r1, r2], &[])]);
    let (_, map) = super::env::joined_with_map(&was, &AnyClass, &[0]);
    assert_eq!((map.survivor(1), map.survivor(2)), (1, 2), "a copy left stays two values: {map:?}");
}

/// `RegisterCoalescer` returns at once for a function that exposes
/// `returns_twice`: a copy joined across a `setjmp` merges a variable the first
/// return never set with a predictable one. basic.c's `main` (a `setjmp`) was
/// coalesced like any other function.
#[test]
fn test_a_function_that_returns_twice_keeps_its_copies() {
    let (a, c, r) = (def(1), copy(2, 1), read(2));
    let mut was = body(&[(&[a, c, r], &[])]);
    let (_, joined) = super::env::joined_with_map(&was, &AnyClass, &[0]);
    assert_ne!(joined.survivor(1), 1, "a plain copy joins: {joined:?}");
    was.returns_twice = true;
    let (_, kept) = super::env::joined_with_map(&was, &AnyClass, &[0]);
    assert_eq!((kept.survivor(1), kept.survivor(2)), (1, 2), "{kept:?}");
}

/// wasm and m68k run the pin's coalescer with `JoinGlobalCopies` false
/// (`enableMachineScheduler()` is false there): the copies of a block are
/// tried top-down in one list, terminals last. The translation had only the
/// true path, where a copy local to its block waits for the global ones; the
/// fib loop's head copy was joined in the wrong order (2 copies left in the
/// loop against the pin's 1).
#[test]
fn test_without_join_global_copies_a_local_copy_is_tried_in_block_order() {
    // v2 is local to the block; v3 is read in the next one.
    let was = body(&[(&[def(1), def(5), copy(2, 1), copy(3, 5), read(2)], &[1]), (&[read(3), read(5)], &[])]);
    let first_asked = |global: bool| {
        let env = Recording { global, asked: Default::default() };
        let mut lis = LiveIntervals::new(&was);
        run(&mut lis, &env, &[0, 0]);
        let asked = env.asked.into_inner();
        asked[0]
    };
    assert_eq!(first_asked(true), (3, 5), "global copies first");
    assert_eq!(first_asked(false), (1, 2), "block order");
}

/// A copy that cannot join stays, and the run ends: no round loops forever on
/// it.
#[test]
fn test_a_copy_that_cannot_join_is_left_and_the_run_ends() {
    let (a, c, b, r1, r2) = (load(1), copy(2, 1), load(1), read(1), read(2));
    let was = body(&[(&[a, c, b, r1, r2], &[])]);
    let mut lis = LiveIntervals::new(&was);
    let stats = run(&mut lis, &AnyClass, &[0]);
    assert_eq!((stats.joined, stats.left), (0, 1));
    assert_eq!(names(&lis).len(), 5);
    assert_consistent(&lis, &was, 2);
}

/// Copies across blocks: the copy in a loop and the one after it, both joined.
#[test]
fn test_copies_in_and_after_a_loop_are_joined() {
    let (a, inner, after, r) = (def(1), copy(2, 1), copy(3, 1), read(3));
    let was = body(&[(&[a], &[1]), (&[inner.clone(), read(2)], &[1, 2]), (&[after, r], &[])]);
    let mut lis = LiveIntervals::new(&was);
    let stats = run(&mut lis, &AnyClass, &[0, 1, 0]);
    assert_eq!(stats.left, 0);
    assert!(stats.joined >= 1);
    assert_consistent(&lis, &was, 1);
}

/// Two copies of one value: the first join renames the second copy's source,
/// which gives the instruction a new key. The work list must follow it. A run
/// that looked the stale key up panicked on `d_faces` (`no entry found for
/// key` in `LiveIntervals::instr`).
#[test]
fn test_a_copy_renamed_by_an_earlier_join_is_still_tried() {
    let (a, c1, c2, r2, r3) = (def(1), copy(2, 1), copy(3, 1), read(2), read(3));
    let was = body(&[(&[a, c1, c2, r2, r3], &[])]);
    let mut lis = LiveIntervals::new(&was);
    let stats = run(&mut lis, &AnyClass, &[0]);
    assert_eq!(stats.joined, 2);
    assert_eq!(names(&lis).len(), 3, "{:?}", names(&lis));
    assert_consistent(&lis, &was, 1);
}

/// A parameter is a value defined at the function's entry. Joining it into the
/// value of its copy must leave the body naming the survivor as the parameter:
/// a body that still named the absorbed value gave the survivor an interval
/// with no definition, which the check against a fresh computation caught.
#[test]
fn test_a_parameter_joined_into_its_copy_stays_a_parameter() {
    let (c, r) = (copy(2, 1), read(2));
    let was = LirBody { inputs: [1].into_iter().collect(), ..body(&[(&[Arc::clone(&c), r], &[])]) };
    let mut lis = LiveIntervals::new(&was);
    assert_eq!(join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id()), JoinResult::Joined);
    let after = lis.body_like(&was);
    assert_eq!(after.inputs.len(), 1);
    let survivor = *after.inputs.iter().next().expect("a parameter");
    assert_eq!(names(&lis), vec![(vec![], vec![survivor])], "the read names the parameter");
    assert!(lis.assert_intervals_cover_afresh(&after) >= 1);
}

/// Two parameters, both defined on entry and both live there, are different
/// values: copying the first into the second later does not make them one. They
/// were joined (the copy removed, the two arguments one register) before the
/// entry's definitions stopped counting as phis.
#[test]
fn test_two_parameters_live_on_entry_are_not_joined() {
    let (c, r1, r2, r) = (copy(2, 1), read(1), read(2), read(2));
    let was = LirBody { inputs: [1, 2].into_iter().collect(), ..body(&[(&[r1, r2, Arc::clone(&c), r], &[])]) };
    let mut lis = LiveIntervals::new(&was);
    let result = join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Deferred);
    assert_eq!(names(&lis).len(), 4, "no instruction was erased");
}

/// Two arms each copy their own value into `v2`, read after the join: the
/// copies join (or not) so that every value read is one something defines.
/// (Ported from the old coalescer's
/// `two_copies_into_one_value_leave_every_read_defined`.)
#[test]
fn test_two_copies_into_one_value_leave_every_read_defined() {
    let arm = |value: u32, at: i64| block_at(at, vec![def(value), copy(2, value), jump(0x20)], &[0x20]);
    let was = body_of(vec![arm(61, 0), arm(63, 0x10), block_at(0x20, vec![read(2)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    let stats = super::driver::run(&mut lis, &AnyClass, &[0, 0, 0]);
    assert!(stats.joined >= 1, "premise: something joined: {stats:?}");
    let after = lis.body_like(&was);
    let made: std::collections::BTreeSet<u32> =
        after.blocks.iter().flat_map(|one| one.insns.iter()).flat_map(|one| one.defines.clone()).collect();
    let read: std::collections::BTreeSet<u32> =
        after.blocks.iter().flat_map(|one| one.insns.iter()).flat_map(|one| one.uses.clone()).collect();
    let missing: Vec<u32> = read.difference(&made).copied().collect();
    assert!(missing.is_empty(), "read with nothing defining it: {missing:?}");
    assert!(lis.assert_intervals_cover_afresh(&after) >= 1);
}

/// A joined copy's destination is the address of a later load: the load's
/// memory operand names the surviving value, which something still defines.
#[test]
fn test_a_coalesced_address_keeps_its_memory_operand_defined() {
    use crate::model::ir::Mem;
    let memory = Mem { base: Some(Held { value: 2, width: 2, offset: 0 }), ..Mem::new(None, 2) };
    let what = Semantics {
        name: Some("mov".into()),
        dests: vec![held(3)],
        sources: vec![Loc::Mem(memory)],
        ..Semantics::new(Operation::Move)
    };
    let load = Arc::new(Insn::new(0, None, Some(what), vec![3], vec![2]));
    let was = body(&[(&[def(1), copy(2, 1), load, read(1), read(3)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    let stats = super::driver::run(&mut lis, &AnyClass, &[0]);
    assert!(stats.joined >= 1, "{stats:?}");
    let after = lis.body_like(&was);
    let made: std::collections::BTreeSet<u32> =
        after.blocks.iter().flat_map(|one| one.insns.iter()).flat_map(|one| one.defines.clone()).collect();
    for one in after.blocks.iter().flat_map(|one| one.insns.iter()) {
        for value in one.uses.iter().chain(&one.defines) {
            assert!(made.contains(value), "v{value} is named and defined by nothing");
        }
    }
}

/// Values pinned to different registers are not joined, whatever their
/// intervals: the environment says they cannot share.
#[test]
fn test_values_pinned_to_different_registers_are_not_joined() {
    use llrm_lir::registers::RegId;
    struct Pinned;
    impl CoalescerEnv for Pinned {
        fn can_share(
            &self,
            a: u32,
            b: u32,
        ) -> bool {
            let pin = |value: u32| match value {
                1 => Some(RegId::ES),
                2 => Some(RegId::FS),
                _ => None,
            };
            !matches!((pin(a), pin(b)), (Some(x), Some(y)) if x != y)
        }
    }
    let (c, r) = (copy(2, 1), read(2));
    let was = body(&[(&[def(1), Arc::clone(&c), r], &[])]);
    let mut lis = LiveIntervals::new(&was);
    assert_eq!(join_copy(&mut lis, &Pinned, &mut State::new(), &mut Default::default(), c.id()), JoinResult::Rejected);
    assert_eq!(names(&lis).len(), 3);
}

/// `a, b = b, t` at the end of a loop, as one parallel copy (`gcd`'s
/// `a = b; b = a % b`): after the group `a` is the old `b`, and `b` the new
/// value, both live round the loop. Joining `a` with `b` (the first copy then
/// "an identity") made `a` the new `b`: gcd(1071, 462) printed 0.
fn swap_loop() -> LirBody {
    let (a, b, t, saved) = (4, 3, 5, 12);
    let grouped = |one: Arc<Insn>| {
        let mut made = (*one).clone();
        made.group = Some(2);
        Arc::new(made)
    };
    let step = {
        let what = Semantics {
            name: Some("idiv".into()),
            dests: vec![held(t)],
            sources: vec![held(a), held(b)],
            ..Semantics::new(Operation::Binary)
        };
        Arc::new(Insn::new(0, None, Some(what), vec![t], vec![a, b]))
    };
    let branch = {
        let what = Semantics { name: Some("jne".into()), target: Some(1), ..Semantics::new(Operation::Branch) };
        Arc::new(Insn::new(0, None, Some(what), vec![], vec![]))
    };
    body_of(vec![
        block_at(0, vec![def(a), def(b), jump(1)], &[1]),
        block_at(1, vec![step, copy(saved, b), grouped(copy(a, b)), grouped(copy(b, t)), branch], &[1, 2]),
        block_at(2, vec![read(saved)], &[]),
    ])
}

#[test]
fn test_a_parallel_swap_round_a_loop_is_not_joined_away() {
    let was = swap_loop();
    let mut lis = LiveIntervals::new(&was);
    super::driver::run(&mut lis, &AnyClass, &[0, 1, 0]);
    let after = lis.body_like(&was);
    let loop_copies: Vec<(u32, u32)> = after.blocks[1]
        .insns
        .iter()
        .filter_map(|one| crate::coalescer::pair::full_copy(one).map(|(d, s)| (d.value, s.value)))
        .collect();
    // `a` takes the old `b` while `b` takes `t`: a copy of `b` into something
    // other than `b` itself must remain in the loop, and the exit's saved
    // value must not have become `b`.
    assert!(loop_copies.iter().any(|(dst, src)| src == &3 && dst != &3), "a's copy of b went away: {loop_copies:?}");
    let exit_read = after.blocks[2].insns[0].uses[0];
    assert!(
        loop_copies.iter().any(|(dst, src)| *dst == exit_read && *src == 3) || exit_read != 3,
        "the exit reads b after the loop rewrote it: v{exit_read}, {loop_copies:?}"
    );
}

fn block_at(
    at: i64,
    insns: Vec<Arc<Insn>>,
    succ: &[i64],
) -> LirBlock {
    LirBlock { succ: succ.to_vec().into(), ..LirBlock::new(at, insns) }
}

fn body_of(blocks: Vec<LirBlock>) -> LirBody {
    LirBody::new("joined", 0, blocks.into_iter().map(Block::from).collect(), IndexMap::default(), IndexMap::default())
}

fn jump(target: i64) -> Arc<Insn> {
    let what = Semantics { name: Some("jmp".into()), target: Some(target), ..Semantics::new(Operation::Jump) };
    Arc::new(Insn::new(0, None, Some(what), vec![], vec![]))
}

/// A join verified both ranges and the joined one (`assert(verify())` of
/// LiveInterval.cpp is compiled out of LLVM's release builds): each is linear
/// in the range, so a run of joins was quadratic in the body (`diamond` 800:
/// `LiveRange::verify` 14 M of the coalescer's 86 M). Only
/// `LLRM_CHECK_LIVEINTERVALS` asks.
#[test]
fn test_a_join_does_not_verify_the_ranges() {
    let (a, c, r) = (def(1), copy(2, 1), read(2));
    let was = body(&[(&[a, Arc::clone(&c), r], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    let before = crate::liveness::liverange::verifies();
    assert_eq!(join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id()), JoinResult::Joined);
    assert_eq!(crate::liveness::liverange::verifies() - before, 0, "a join verified a range");
}

/// `v1 := 7; v2 := mov v1; v1 := 7; read v1; read v2`: the join is refused (the
/// source is redefined while the copy lives) and the source is a constant, so
/// the copy becomes `v2 := 7` as LLVM's `reMaterializeDef` makes it. It was
/// left as a copy, one register move that kept both values live.
#[test]
fn test_a_copy_of_a_constant_that_cannot_be_joined_is_made_again() {
    let (a, c, b, r1, r2) = (def(1), copy(2, 1), def(1), read(1), read(2));
    let was = body(&[(&[a, Arc::clone(&c), b, r1, r2], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    let result = join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Joined);
    let kept = names(&lis);
    // The first definition of v1 is read by nothing now: it goes too.
    assert_eq!(kept, [(vec![2], vec![]), (vec![1], vec![]), (vec![], vec![1]), (vec![], vec![2])]);
    assert_consistent(&lis, &was, 2);
}

/// `value := add value, 1`: a read-modify-write.
fn step(value: u32) -> Arc<Insn> {
    let what = Semantics {
        name: Some("add".into()),
        dests: vec![held(value)],
        sources: vec![held(value), Loc::Imm(crate::model::ir::Imm { value: 1, width: 4, address: None })],
        ..Semantics::new(Operation::Nothing)
    };
    Arc::new(Insn::new(0, None, Some(what), vec![value], vec![value]))
}

/// `v := <name> 7`: a constant the target names its own way (wasm
/// `CONST_I32`, m68k `MOVI32ri`).
fn constant_named(
    v: u32,
    name: &str,
) -> Arc<Insn> {
    let what = Semantics {
        name: Some(name.into()),
        dests: vec![held(v)],
        sources: vec![Loc::Imm(crate::model::ir::Imm { value: 7, width: 4, address: None })],
        ..Semantics::new(Operation::Move)
    };
    Arc::new(Insn::new(0, None, Some(what), vec![v], vec![]))
}

/// The shape of queens `place`: `v1 := 7` starts an accumulator and `v2 := v1`
/// an induction variable, both stepped in a loop and diverging. The join is
/// refused (both live in the loop), and the value of `v1` reaching the copy is
/// the constant, so the copy becomes `v2 := 7` as the pin's reMaterializeDef
/// makes it ("Remat: %41 = CONST_I32 0"). With a constant named as x86 names
/// it the shared coalescer already does.
#[test]
fn test_the_induction_start_copied_from_a_loop_carried_constant_is_made_again() {
    let (a, c) = (constant_named(1, "mov"), copy(2, 1));
    let was = body(&[(&[a, Arc::clone(&c)], &[1]), (&[read(2), step(1), step(2)], &[1, 2]), (&[read(1)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    let result = join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Joined);
    let kept = names(&lis);
    assert!(!kept.contains(&(vec![2], vec![1])), "the copy is left: {kept:?}");
}

/// The same loop with the constant a wasm `CONST_I32`: the coalescer asked an
/// x86-named test ("mov") whether it was worth making again, so on every other
/// target no copy of a constant was ever made again, and queens `place` kept
/// `v2 := v1` where the pin has `v2 := CONST_I32 0`. The target's own test
/// (`TargetEnv::remat`, the one the spiller asks) decides.
#[test]
fn test_a_constant_the_target_names_its_own_way_is_made_again() {
    use std::collections::BTreeSet;

    use llrm_lir::registers::RegId;

    use super::PinnedCopies;
    use super::env::TargetEnv;
    let (a, c) = (constant_named(1, "CONST_I32"), copy(2, 1));
    let was = body(&[(&[a, Arc::clone(&c)], &[1]), (&[read(2), step(1), step(2)], &[1, 2]), (&[read(1)], &[])]);
    let palette: BTreeSet<RegId> = [RegId::AX, RegId::BX].into_iter().collect();
    let env = TargetEnv {
        palettes: IndexMap::from_iter([(1, std::rc::Rc::new(palette.clone())), (2, std::rc::Rc::new(palette))]).into(),
        pins: IndexMap::default(),
        size: false,
        keep_pinned: false,
        aliases: Default::default(),
        should_join: None,
        freq: Vec::new(),
        remat: Some(Box::new(|one| one.what.as_ref().is_some_and(|what| what.name.as_deref() == Some("CONST_I32")))),
        remat_wins: None,
        joins_global_copies: false,
        pinned_copies: PinnedCopies::Joined,
        keeps_split_params: false,
        joins_lanes: false,
        joins_loop_carried_first: false,
        regs: None,
        kind_of: None,
        kinds: Default::default(),
        check_kinds: false,
        free_when_unnarrowed: false,
    };
    let mut lis = LiveIntervals::new(&was);
    let result = join_copy(&mut lis, &env, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Joined);
    let kept = names(&lis);
    assert!(!kept.contains(&(vec![2], vec![1])), "the copy is left: {kept:?}");
}

/// The same loop on a target that prices the remat: the constant costs more
/// than the register copy it would replace (6502: `lda #0`, 2 bytes, for
/// `txa`, 1), so the copy stays, where without a price the copy of every
/// constant was made again (lz4 +1 byte on three rows).
#[test]
fn test_a_constant_dearer_than_the_copy_it_replaces_is_not_made_again() {
    use std::collections::BTreeSet;

    use llrm_lir::registers::RegId;

    use super::PinnedCopies;
    use super::env::TargetEnv;
    let (a, c) = (constant_named(1, "CONST_I32"), copy(2, 1));
    let was = body(&[(&[a, Arc::clone(&c)], &[1]), (&[read(2), step(1), step(2)], &[1, 2]), (&[read(1)], &[])]);
    let palette: BTreeSet<RegId> = [RegId::AX, RegId::BX].into_iter().collect();
    let env = TargetEnv {
        palettes: IndexMap::from_iter([(1, std::rc::Rc::new(palette.clone())), (2, std::rc::Rc::new(palette))]).into(),
        pins: IndexMap::default(),
        size: false,
        keep_pinned: false,
        aliases: Default::default(),
        should_join: None,
        freq: Vec::new(),
        remat: Some(Box::new(|one| one.what.as_ref().is_some_and(|what| what.name.as_deref() == Some("CONST_I32")))),
        remat_wins: Some(Box::new(|_, _, _, _, _| false)),
        joins_global_copies: false,
        pinned_copies: PinnedCopies::Joined,
        keeps_split_params: false,
        joins_lanes: false,
        joins_loop_carried_first: false,
        regs: None,
        kind_of: None,
        kinds: Default::default(),
        check_kinds: false,
        free_when_unnarrowed: false,
    };
    let mut lis = LiveIntervals::new(&was);
    join_copy(&mut lis, &env, &mut State::new(), &mut Default::default(), c.id());
    let kept = names(&lis);
    assert!(kept.contains(&(vec![2], vec![1])), "the copy was made a constant again: {kept:?}");
}

/// A copy of a loaded value is not cheap to make again: it stays.
#[test]
fn test_a_copy_of_a_load_that_cannot_be_joined_is_not_made_again() {
    let (a, c, b, r1, r2) = (load(1), copy(2, 1), def(1), read(1), read(2));
    let was = body(&[(&[a, Arc::clone(&c), b, r1, r2], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    let result = join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Deferred);
    assert_eq!(names(&lis).len(), 5);
}

struct ForSize;

impl CoalescerEnv for ForSize {
    fn can_share(
        &self,
        _a: u32,
        _b: u32,
    ) -> bool {
        true
    }

    fn tuned_for_size(&self) -> bool {
        true
    }
}

/// For size the copy of a constant that stays read elsewhere is left a copy:
/// it was a 5-byte move for a 2-byte copy (`regparm3_matrix_22` +18 bytes).
#[test]
fn test_for_size_a_copy_of_a_constant_that_stays_read_is_not_made_again() {
    let (a, c, b, r1, r2) = (def(1), copy(2, 1), def(1), read(1), read(2));
    let was = body(&[(&[a, Arc::clone(&c), b, r1, r2], &[])]);
    let mut lis = LiveIntervals::new(&was);
    let result = join_copy(&mut lis, &ForSize, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Deferred);
    assert_eq!(names(&lis).len(), 5);
}

/// `v2 := mov v1` for a base (BX, BP) and `v3 := mov v1` for an index (SI, DI):
/// each copy alone may join, but once one has, the merged value takes only the
/// base registers. Judged against `v1`'s first palette the second joined too,
/// leaving a value no register could hold: the generated regalloc bodies
/// failed to allocate.
#[test]
fn test_a_join_narrows_the_class_the_next_join_is_judged_against() {
    use std::collections::BTreeSet;

    use llrm_lir::registers::RegId;

    use super::PinnedCopies;
    use super::env::TargetEnv;
    let palette = |registers: &[RegId]| registers.iter().copied().collect::<BTreeSet<_>>();
    let palettes = IndexMap::from_iter([
        (1, std::rc::Rc::new(palette(&[RegId::AX, RegId::BX, RegId::SI]))),
        (2, std::rc::Rc::new(palette(&[RegId::BX, RegId::BP]))),
        (3, std::rc::Rc::new(palette(&[RegId::SI, RegId::DI]))),
    ]);
    let env = TargetEnv {
        joins_global_copies: true,
        pinned_copies: PinnedCopies::Joined,
        keeps_split_params: false,
        joins_lanes: false,
        joins_loop_carried_first: false,
        palettes: palettes.into(),
        pins: IndexMap::default(),
        size: false,
        keep_pinned: false,
        aliases: Default::default(),
        should_join: None,
        freq: Vec::new(),
        remat: None,
        remat_wins: None,
        regs: None,
        kind_of: None,
        kinds: Default::default(),
        check_kinds: false,
        free_when_unnarrowed: false,
    };
    let (base, index) = (copy(2, 1), copy(3, 1));
    // `v1` has two values to `v2`'s one, so the join keeps it as the surviving
    // value (the larger interval is the destination) and its palette is the
    // one that must narrow; the index copy reads its second value.
    let was = body(&[(&[def(1), Arc::clone(&base), read(2), def(1), Arc::clone(&index), read(3), read(1)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    for value in 1..=3 {
        lis.interval(value);
    }
    let mut state = State::new();
    assert_eq!(join_copy(&mut lis, &env, &mut state, &mut Default::default(), base.id()), JoinResult::Joined);
    let index = state.current(index.id());
    assert_eq!(join_copy(&mut lis, &env, &mut state, &mut Default::default(), index), JoinResult::Rejected);
}

/// `v1 := load; v2 := mov v1; v1 := mov v2; v2 := load; read v1; read v2`: the
/// second copy cannot join (`v2` is redefined while its copy `v1` is live),
/// but `v2` holds what `v1` held and `v1` is dead between:
/// `adjustCopiesBackFrom` extends the first `v1` to the copy, and the copy
/// goes. The loop-carried segment of a far pointer in a corpus function kept
/// two such copies a trip (`mov ax, es` at the latch).
#[test]
fn test_a_copy_back_of_a_copy_goes_by_extending_the_first_value() {
    let (first, to, back, redefined) = (load(1), copy(2, 1), copy(1, 2), load(2));
    let (r1, r2) = (read(1), read(2));
    let was = body(&[(
        &[
            Arc::clone(&first),
            Arc::clone(&to),
            Arc::clone(&back),
            Arc::clone(&redefined),
            Arc::clone(&r1),
            Arc::clone(&r2),
        ],
        &[],
    )]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    let result = join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), back.id());
    assert_eq!(result, JoinResult::Joined);
    assert_eq!(
        names(&lis),
        vec![(vec![1], vec![]), (vec![2], vec![1]), (vec![2], vec![]), (vec![], vec![1]), (vec![], vec![2])],
        "only the copy back is gone"
    );
    assert_eq!(lis.interval(1).valnos.iter().filter(|vn| !vn.is_unused()).count(), 1, "one value of v1 is left");
    assert_consistent(&lis, &was, 2);
}

/// `pre: v1 := load` and a one-block loop `v2 := mov v1; read v2; v1 := mov v2`
/// that branches to itself or out: the copy `v2 := mov v1` is redundant on the
/// way round the loop (`v1` holds `v2` after the reverse copy), so
/// `removePartialRedundancy` moves it to the preheader and the loop keeps the
/// reverse copy only. a corpus function kept this pair for the segment of a far
/// pointer, two copies a trip.
#[test]
fn test_a_copy_at_a_loop_entry_that_the_latch_reverses_moves_to_the_preheader() {
    let (first, to, user, back) = (load(1), copy(2, 1), read(2), copy(1, 2));
    // After the loop `v1` is redefined while `v2` is still read: the join of
    // the two intervals fails, which is when the copy is moved instead.
    let (again, kept, after) = (load(1), read(2), read(1));
    let was = body(&[
        (&[Arc::clone(&first)], &[1]),
        (&[Arc::clone(&to), Arc::clone(&user), Arc::clone(&back)], &[1, 2]),
        (&[Arc::clone(&again), Arc::clone(&kept), Arc::clone(&after)], &[]),
    ]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    let copies_before = lis.blocks()[1].iter().filter(|one| one.defines == [2] && one.uses == [1]).count();
    assert_eq!(copies_before, 1, "the premise: the loop holds the copy");
    let result = join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), to.id());
    assert_eq!(result, JoinResult::Joined);
    let in_loop = lis.blocks()[1].iter().filter(|one| one.defines == [2] && one.uses == [1]).count();
    let in_preheader = lis.blocks()[0].iter().filter(|one| one.defines == [2] && one.uses == [1]).count();
    assert_eq!((in_loop, in_preheader), (0, 1), "the copy moved out of the loop");
    assert_consistent(&lis, &was, 2);
}

/// A store of a register to memory, the other half of a spill: not a copy.
fn store(v: u32) -> Arc<Insn> {
    let what = Semantics {
        name: Some("mov".into()),
        dests: vec![Loc::Mem(crate::model::ir::Mem::new(None, 0))],
        sources: vec![held(v)],
        ..Semantics::new(Operation::Move)
    };
    Arc::new(Insn::new(0, None, Some(what), vec![], vec![v]))
}

/// The probe behind `LLRM_COALESCE_WHY` counted a store of a register to memory
/// as a left copy: nightmare_selftest read 68 left copies where the pin's 19
/// were the thing to match, and 13 were copies.
#[test]
fn test_a_store_of_a_register_is_no_left_copy() {
    let (a, c, b, r1, r2) = (load(1), copy(2, 1), load(1), read(1), read(2));
    let was = body(&[(&[a, c, b, r1, r2, store(1), store(2)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    run(&mut lis, &AnyClass, &[0]);
    assert_eq!(super::env::why_left(&mut lis, &AnyClass), vec!["conflict (deferred)"]);
}

/// `v1 := op v1, v2` (tied) is `v1 := load; v1 := mov v3; v1 := add v1, v2;
/// v2 := mov v1; read v2; read v1`: `v2` dies at the `add` and the copy back
/// cannot join (the first `v1` overlaps `v2` with another value). The `add` is
/// commuted to `v2 := add v2, v1`, the readers read `v2` and the copy goes
/// (`removeCopyByCommutingDef`). Without it the copy stayed: a `mov` a trip in
/// the loops of a corpus function.
#[test]
fn test_a_copy_after_a_commutable_two_address_def_goes_by_commuting_it() {
    let (b0, a2, tie, copy_back) = (load(2), load(3), copy(1, 3), copy(2, 1));
    let what = Semantics {
        name: Some("add".into()),
        dests: vec![held(1)],
        sources: vec![held(1), held(2)],
        ..Semantics::new(Operation::Binary)
    };
    let add = Arc::new(Insn::new(0, None, Some(what), vec![1], vec![1, 2]));
    let (r2, r1) = (read(2), read(1));
    let was = body(&[(
        &[
            Arc::clone(&b0),
            Arc::clone(&a2),
            Arc::clone(&tie),
            Arc::clone(&add),
            Arc::clone(&copy_back),
            Arc::clone(&r2),
            Arc::clone(&r1),
        ],
        &[],
    )]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    let result = join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), copy_back.id());
    assert_eq!(result, JoinResult::Joined);
    assert_eq!(
        names(&lis),
        vec![
            (vec![2], vec![]),
            (vec![3], vec![]),
            (vec![1], vec![3]),
            (vec![2], vec![2, 1]),
            (vec![], vec![2]),
            (vec![], vec![2]),
        ],
        "the add writes v2 and reads v1; the copy is gone; both readers read v2"
    );
    assert_consistent(&lis, &was, 2);
}

/// The terminal rule (`applyTerminalRule`, on by default at the pin). A loop
/// that rotates `y2 := y1; y1 := y`: the header copy `v4 := v25` of `y2` has a
/// destination no other copy names, and `v25`'s other copy in the block
/// (`v25 := v1`) is of a value that overlaps it, so the header copy is tried
/// last and the bottom copy joins. Joined first, the header copy stretched
/// `v25` over the body, the bottom copy conflicted and stayed, and x_iir had a
/// `mov` at each end of its loop (one more per trip than the pin).
#[test]
fn test_a_header_copy_of_a_terminal_value_is_tried_after_the_copy_it_overlaps() {
    let (pre25, pre22) = (def(25), def(22));
    let (y2, y1) = (copy(4, 25), copy(1, 22));
    let (read_y2, read_y1, new_y) = (read(4), read(1), def(6));
    let (to22, to25) = (copy(22, 6), copy(25, 1));
    let was = body(&[
        (&[pre25, pre22], &[1]),
        (&[y2, y1, read_y2, read_y1, new_y, to22, Arc::clone(&to25)], &[1, 2]),
        (&[read(25), read(22)], &[]),
    ]);
    let mut lis = LiveIntervals::new(&was);
    run(&mut lis, &AnyClass, &[0, 1, 0]);
    let copies: Vec<(Vec<u32>, Vec<u32>)> = lis.blocks()[1]
        .iter()
        .filter(|one| one.what.as_ref().is_some_and(|what| what.op == Operation::Move) && !one.uses.is_empty())
        .map(|one| (one.defines.clone(), one.uses.clone()))
        .collect();
    assert_eq!(copies, vec![(vec![4], vec![25]), (vec![25], vec![22])], "both copies at the top: {:?}", names(&lis));
}

/// `copy` with its source an undef read: `v2 := mov undef v1`.
fn undef_copy(
    dst: u32,
    src: u32,
) -> Arc<Insn> {
    let mut one = (*copy(dst, src)).clone();
    one.uses.clear();
    one.undefs = vec![src];
    Arc::new(one)
}

/// `v2 := mov undef v1; read v2` (`eliminateUndefCopy`): the copy of nothing
/// becomes `v2 := implicit_def` and is not coalesced. Without the port the
/// copy stayed and spill-weight calculation panicked "Copy from non-existing
/// value" on bench/crc at -O2.
#[test]
fn test_a_copy_of_an_undefined_value_becomes_an_implicit_def() {
    let (c, r) = (undef_copy(2, 1), read(2));
    let was = body(&[(&[Arc::clone(&c), Arc::clone(&r)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    let result = join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Rejected);
    let kept: Vec<_> = lis.blocks().iter().flatten().cloned().collect();
    assert_eq!(kept.len(), 2);
    let name = kept[0].what.as_ref().and_then(|what| what.name.clone());
    assert_eq!(name.as_deref(), Some(crate::processimpdefs::IMPLICIT_DEF), "{:?}", kept[0]);
    assert!(kept[0].uses.is_empty() && kept[0].undefs.is_empty() && kept[0].defines == vec![2]);
    assert_eq!(kept[1].uses, vec![2]);
}

/// `v1 := mov undef v1; read v1`: the same, with one value (the crc shape).
#[test]
fn test_a_copy_of_an_undefined_value_to_itself_becomes_an_implicit_def() {
    let (c, r) = (undef_copy(1, 1), read(1));
    let was = body(&[(&[Arc::clone(&c), Arc::clone(&r)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    let result = join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Rejected);
    let first = lis.blocks().iter().flatten().next().cloned().unwrap();
    assert_eq!(
        first.what.as_ref().and_then(|what| what.name.clone()).as_deref(),
        Some(crate::processimpdefs::IMPLICIT_DEF)
    );
}

struct SubRegisters;

impl CoalescerEnv for SubRegisters {
    fn can_share(
        &self,
        _a: u32,
        _b: u32,
    ) -> bool {
        true
    }

    fn can_share_sub(
        &self,
        _narrow: u32,
        _wide: u32,
    ) -> bool {
        true
    }
}

fn held_at(
    value: u32,
    width: u32,
) -> Loc {
    Loc::Held(Held { value, width, offset: 0 })
}

/// `dst := mov src` between two widths.
fn copy_at(
    dst: (u32, u32),
    src: (u32, u32),
) -> Arc<Insn> {
    let what = Semantics {
        name: Some("mov".into()),
        dests: vec![held_at(dst.0, dst.1)],
        sources: vec![held_at(src.0, src.1)],
        ..Semantics::new(Operation::Move)
    };
    Arc::new(Insn::new(0, None, Some(what), vec![dst.0], vec![src.0]))
}

fn def_at(
    value: u32,
    width: u32,
) -> Arc<Insn> {
    let what = Semantics {
        name: Some("mov".into()),
        dests: vec![held_at(value, width)],
        sources: vec![Loc::Imm(crate::model::ir::Imm { value: 7, width, address: None })],
        ..Semantics::new(Operation::Move)
    };
    Arc::new(Insn::new(0, None, Some(what), vec![value], vec![]))
}

fn read_at(
    value: u32,
    width: u32,
) -> Arc<Insn> {
    let what = Semantics {
        name: Some("use".into()),
        sources: vec![held_at(value, width)],
        ..Semantics::new(Operation::Nothing)
    };
    Arc::new(Insn::new(0, None, Some(what), vec![], vec![value]))
}

/// `value := add value, 1` at one width: a read-modify-write.
fn add_at(
    value: u32,
    width: u32,
) -> Arc<Insn> {
    let what = Semantics {
        name: Some("add".into()),
        dests: vec![held_at(value, width)],
        sources: vec![held_at(value, width), Loc::Imm(crate::model::ir::Imm { value: 1, width, address: None })],
        ..Semantics::new(Operation::Nothing)
    };
    Arc::new(Insn::new(0, None, Some(what), vec![value], vec![value]))
}

/// `v1:4 := def; v2:2 := mov v1:4; read v2:2`, the truncating copy of a
/// sub-register extract (s67 on m68k: 53 of the 89 copies the join left were
/// "width differs"): the copy goes and the read names `v1` at two bytes.
/// Before, a copy between widths was never a pair, so every one stayed.
#[test]
fn test_a_truncating_copy_is_joined_into_the_wide_value() {
    let (wide, c, r) = (def_at(1, 4), copy_at((2, 2), (1, 4)), read_at(2, 2));
    let was = body(&[(&[wide, Arc::clone(&c), r], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    let result = join_copy(&mut lis, &SubRegisters, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Joined);
    let kept = lis.blocks().iter().flatten().cloned().collect::<Vec<_>>();
    assert_eq!(kept.len(), 2, "the copy is gone");
    assert_eq!(kept[1].uses, vec![1], "the read names the wide value");
    assert_eq!(kept[1].what.as_ref().unwrap().sources, vec![held_at(1, 2)], "at the narrow width");
    assert!(!lis.has_interval(2));
    assert_consistent(&lis, &was, 1);
}

/// The any-extend copy `v2:4 := mov v1:2` joins the narrow `v1` into `v2`.
#[test]
fn test_an_extending_copy_is_joined_into_the_wide_value() {
    let (narrow, c, r) = (def_at(1, 2), copy_at((2, 4), (1, 2)), read_at(2, 4));
    let was = body(&[(&[narrow, Arc::clone(&c), r], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    let result = join_copy(&mut lis, &SubRegisters, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Joined);
    let kept = lis.blocks().iter().flatten().cloned().collect::<Vec<_>>();
    assert_eq!((kept[0].defines.clone(), kept[1].uses.clone()), (vec![2], vec![2]));
    assert!(kept[0].partial_defs.is_empty(), "nothing of v2 is live before the narrow def");
    assert_consistent(&lis, &was, 1);
}

/// `v2:2 := add v2:2, 1` after the join reads the wide value it is the low
/// part of: it is a partial def, and the value is live into it
/// (`updateRegDefsUses`, `Reads`).
#[test]
fn test_a_narrow_read_modify_write_of_a_joined_value_is_a_partial_def() {
    let (wide, c, add, r) = (def_at(1, 4), copy_at((2, 2), (1, 4)), add_at(2, 2), read_at(2, 2));
    let was = body(&[(&[wide, Arc::clone(&c), Arc::clone(&add), r], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    let result = join_copy(&mut lis, &SubRegisters, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Joined);
    let kept = lis.blocks().iter().flatten().cloned().collect::<Vec<_>>();
    assert_eq!(kept[1].partial_defs, vec![1]);
    assert_consistent(&lis, &was, 1);
}

/// A pair of two widths is never flipped, whatever the intervals' sizes: the
/// narrow value is the one merged (`!CP.isPartial()`). The wide `v1` is the
/// shorter here.
#[test]
fn test_a_partial_pair_keeps_the_wide_value_whatever_the_sizes() {
    let (wide, c) = (def_at(1, 4), copy_at((2, 2), (1, 4)));
    let was = body(&[(&[wide, Arc::clone(&c), read_at(2, 2), read_at(2, 2), read_at(2, 2)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    join_copy(&mut lis, &SubRegisters, &mut State::new(), &mut Default::default(), c.id());
    let kept = lis.blocks().iter().flatten().cloned().collect::<Vec<_>>();
    assert!(kept.iter().skip(1).all(|one| one.uses == vec![1]), "every read names v1");
}

/// A target whose registers have no low views joins no copy between widths.
#[test]
fn test_a_copy_between_widths_is_left_where_the_target_has_no_sub_registers() {
    let (wide, c, r) = (def_at(1, 4), copy_at((2, 2), (1, 4)), read_at(2, 2));
    let was = body(&[(&[wide, Arc::clone(&c), r], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    let result = join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Rejected);
}

fn env_with_palettes(palettes: &[(u32, &[RegId])]) -> TargetEnv {
    TargetEnv {
        palettes: palettes
            .iter()
            .map(|(value, registers)| (*value, std::rc::Rc::new(registers.iter().copied().collect())))
            .collect::<IndexMap<_, _>>()
            .into(),
        pins: IndexMap::default(),
        size: false,
        keep_pinned: false,
        joins_global_copies: false,
        pinned_copies: PinnedCopies::Joined,
        keeps_split_params: false,
        joins_lanes: true,
        joins_loop_carried_first: false,
        aliases: Default::default(),
        should_join: None,
        freq: Vec::new(),
        regs: Some(body(&[]).regs()),
        kind_of: None,
        kinds: Default::default(),
        check_kinds: false,
        free_when_unnarrowed: false,
        remat: None,
        remat_wins: None,
    }
}

/// A target that names one register id for every width of it (m68k's
/// allocator palettes: `d0` for a byte, a word and a long) hosts a narrow
/// value in the wide one's register. The rule asked for a distinct, narrower id
/// and refused all of them: the 53 of 89 "width differs" copies of s67 stayed
/// and the join changed no byte of it.
#[test]
fn test_a_register_id_shared_by_two_widths_hosts_the_narrow_value() {
    let env = env_with_palettes(&[(1, &[RegId::AX, RegId::BX]), (2, &[RegId::BX, RegId::CX])]);
    assert!(env.can_share_sub(2, 1));
}

/// A narrower view of the same root hosts it too (`ax` is the low part of
/// `eax`); the high byte `ah` is not a low part.
#[test]
fn test_the_low_view_of_a_register_hosts_the_narrow_value_and_the_high_byte_does_not() {
    let env = env_with_palettes(&[(1, &[RegId::EAX]), (2, &[RegId::AX]), (3, &[RegId::AH])]);
    assert!(env.can_share_sub(2, 1));
    assert!(!env.can_share_sub(3, 1));
}

/// `v1` arrives in a pinned register and `v2 := mov v1` is its only reader.
/// The pin joins a copy with a physical register only when it is reserved
/// (`canJoinPhys`); here the copy joined `v2` into the pin, which then held
/// its register to `v2`'s last use: an `i64` through a hidden pointer on Z80
/// had all three pairs held at the first store and failed to allocate.
#[test]
fn test_a_copy_from_a_pinned_argument_is_left_to_the_allocator_when_the_target_says_so() {
    use std::collections::BTreeSet;

    use llrm_lir::registers::RegId;

    use super::PinnedCopies;
    use super::env::TargetEnv;
    let was = body(&[(&[def(1), copy(2, 1), read(2)], &[])]);
    let join = |joins_pinned_copies: bool| {
        let palette: BTreeSet<RegId> = [RegId::AX, RegId::BX].into_iter().collect();
        let env = TargetEnv {
            joins_global_copies: true,
            pinned_copies: if joins_pinned_copies { PinnedCopies::Joined } else { PinnedCopies::Left },
            keeps_split_params: false,
            palettes: IndexMap::from_iter([(1, std::rc::Rc::new(palette.clone())), (2, std::rc::Rc::new(palette))])
                .into(),
            pins: IndexMap::from_iter([(1, RegId::AX)]),
            size: false,
            keep_pinned: true,
            aliases: Default::default(),
            should_join: None,
            freq: Vec::new(),
            joins_lanes: false,
            joins_loop_carried_first: false,
            regs: None,
            kind_of: None,
            kinds: Default::default(),
            check_kinds: false,
            free_when_unnarrowed: false,
            remat: None,
            remat_wins: None,
        };
        let mut lis = LiveIntervals::new(&was);
        lis.interval(1);
        lis.interval(2);
        let copy_id = was.blocks[0].insns[1].id();
        join_copy(&mut lis, &env, &mut State::new(), &mut Default::default(), copy_id)
    };
    assert_eq!(join(true), JoinResult::Joined, "premise: the copy joins when the target allows it");
    assert_eq!(join(false), JoinResult::Rejected, "the copy joined the pin");
}

/// A target with a view of the wide value's high byte.
struct LaneViews;

impl CoalescerEnv for LaneViews {
    fn can_share(
        &self,
        _a: u32,
        _b: u32,
    ) -> bool {
        true
    }

    fn can_share_sub(
        &self,
        _narrow: u32,
        _wide: u32,
    ) -> bool {
        true
    }

    fn can_share_lane(
        &self,
        _narrow: u32,
        _wide: u32,
        _offset: u32,
    ) -> bool {
        true
    }
}

/// `v2:2@1 := mov v1:1` into the byte above the low one, as `read_at` sees it.
fn copy_into_lane(offset: u32) -> Arc<Insn> {
    let what = Semantics {
        name: Some("mov".into()),
        dests: vec![Loc::Held(Held { value: 2, width: 1, offset })],
        sources: vec![held_at(1, 1)],
        ..Semantics::new(Operation::Move)
    };
    Arc::new(Insn::new(0, None, Some(what), vec![2], vec![1]))
}

/// `v2.hi := mov v1` joined v1 into the low byte of v2 (the wide-copy case
/// only knew the low part): a byte copied to the high byte of a pair was named
/// at offset 0, so the pair's two bytes overlapped. The join puts v1's def at
/// byte 1 of v2.
#[test]
fn test_a_copy_into_the_high_byte_joins_the_byte_at_its_offset() {
    let (narrow, c, r) = (def_at(1, 1), copy_into_lane(1), read_at(2, 2));
    let was = body(&[(&[narrow, Arc::clone(&c), r], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    let result = join_copy(&mut lis, &LaneViews, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Joined);
    let kept = lis.blocks().iter().flatten().cloned().collect::<Vec<_>>();
    assert_eq!(kept.len(), 2, "the copy is gone");
    assert_eq!(
        kept[0].what.as_ref().unwrap().dests,
        vec![Loc::Held(Held { value: 2, width: 1, offset: 1 })],
        "the byte def names the high byte of the pair"
    );
}

/// A target with no view of the high byte leaves the copy: the pair needs
/// `can_share_lane`.
#[test]
fn test_without_a_view_of_the_high_byte_the_copy_is_left() {
    let (narrow, c, r) = (def_at(1, 1), copy_into_lane(1), read_at(2, 2));
    let was = body(&[(&[narrow, Arc::clone(&c), r], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.interval(1);
    lis.interval(2);
    let result = join_copy(&mut lis, &SubRegisters, &mut State::new(), &mut Default::default(), c.id());
    assert_eq!(result, JoinResult::Rejected);
}

/// The kept uses of a value, summed by kind for the target's join price, must
/// be the instructions' after every rewrite and erase the joins make
/// (`LLRM_CHECK_USE_SUMMARY`'s check, on in `check_kinds`). A join took the
/// dead definition a copy alone read (C5), moved a copy to a loop's
/// preheader, or extended a value over a copy back, and left a kept list
/// with an instruction that is gone or without the one that replaced it, so
/// the next join was priced on uses that were not there.
#[test]
fn test_the_kept_uses_of_a_value_follow_the_rewrites_and_erases_of_the_joins() {
    let palette: &[(u32, &[RegId])] =
        &[(1, &[RegId::AX, RegId::BX]), (2, &[RegId::AX, RegId::BX]), (3, &[RegId::AX, RegId::BX])];
    let checked = || {
        let mut env = env_with_palettes(palette);
        env.kind_of = Some(Box::new(|_, _| Some(0)));
        env.check_kinds = true;
        env.freq = vec![1.0, 4.0, 1.0];
        env
    };
    // a dead copy and the definition only it read, with a copy after them
    let (a, c, d, e) = (def(1), copy(2, 1), load(3), copy(1, 3));
    let dead_copy = body(&[(&[Arc::clone(&a), Arc::clone(&c), Arc::clone(&d), Arc::clone(&e), read(1)], &[])]);
    // a copy back of a copy
    let (first, to, back, redefined) = (load(1), copy(2, 1), copy(1, 2), load(2));
    let copy_back = body(&[(&[first, to, back, redefined, read(1), read(2)], &[])]);
    // a copy at a loop entry that the latch reverses
    let (first, to, user, back) = (load(1), copy(2, 1), read(2), copy(1, 2));
    let (again, kept, after) = (load(1), read(2), read(1));
    let loop_entry = body(&[(&[first], &[1]), (&[to, user, back], &[1, 2]), (&[again, kept, after], &[])]);
    for (name, was) in [("dead copy", dead_copy), ("copy back", copy_back), ("loop entry", loop_entry)] {
        let env = checked();
        let depth = vec![0; was.blocks.len()];
        let _ = super::env::joined(&was, &env, &depth);
        eprintln!("{name}: kept lists checked at {} prices", env.kinds.borrow().len());
    }
}

/// A kind's kept sum is f32: put and taken at blocks of frequency 1e5 and 0.7
/// (the hot one taken first) it ends near 0.003, not 0, so a kind whose last
/// instruction was taken stayed in the list and the next join was priced on a
/// use that was not there (`LLRM_CHECK_USE_SUMMARY` saw one kind too many).
/// The kind goes with its last instruction.
#[test]
fn test_a_kind_with_no_instruction_left_is_not_kept_at_high_frequency() {
    let palette: &[(u32, &[RegId])] = &[(1, &[RegId::AX, RegId::BX]), (2, &[RegId::AX, RegId::BX])];
    let (first, to, here, there) = (load(1), copy(2, 1), read(1), read(2));
    let was = body(&[(&[first, Arc::clone(&to), here, there], &[1]), (&[read(1)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    lis.track_changes();
    let mut env = env_with_palettes(palette);
    // the probes are the instructions named "use": a kind of their own
    env.kind_of = Some(Box::new(|insn, _| {
        Some(if insn.what.as_ref().is_some_and(|what| what.name.as_deref() == Some("use")) { 1 } else { 0 })
    }));
    env.check_kinds = true;
    env.freq = vec![1.0e5, 0.7];
    assert!(env.should_coalesce(&lis, to.id(), 1, 2), "premise: the kept lists are made");
    for cycle in 0..5 {
        let (hot, cold) = (read_at(1, 4), read_at(1, 4));
        lis.insert_instr_before_at(0, None, Arc::clone(&hot), false);
        lis.insert_instr_before_at(1, None, Arc::clone(&cold), false);
        lis.remove_instr(0, hot.id());
        lis.remove_instr(1, cold.id());
        assert!(env.should_coalesce(&lis, to.id(), 1, 2), "cycle {cycle}");
    }
}

/// `v2:1@l := mov x` with the lane the copy defines named, as tolir will.
fn lane_copy(
    dst: u32,
    offset: u32,
    src: u32,
) -> Arc<Insn> {
    let what = Semantics {
        name: Some("mov".into()),
        dests: vec![Loc::Held(Held { value: dst, width: 1, offset })],
        sources: vec![held_at(src, 1)],
        ..Semantics::new(Operation::Move)
    };
    let mut copy = Insn::new(0, None, Some(what), vec![dst], vec![src]);
    copy.def_lanes = vec![(dst, llrm_lir::valuelanes::ValueLanes::at(offset, 1))];
    // The lane above the first keeps the lanes already defined.
    if offset != 0 {
        copy.partial_defs = vec![dst];
    }
    Arc::new(copy)
}

/// A pair built from two bytes: `v2.lo := v1; v2.hi := v3; read v2`. The
/// whole-value join of the second byte met `v2` live (its low byte) across
/// `v3` and refused, so one byte copy stayed in every pair. Each byte joins
/// into its own lane, and the two copies go.
#[test]
fn test_both_bytes_of_a_pair_join_into_their_lanes() {
    let (d1, d3) = (def_at(1, 1), def_at(3, 1));
    let (lo, hi) = (lane_copy(2, 0, 1), lane_copy(2, 1, 3));
    let was = body(&[(&[d1, d3, Arc::clone(&lo), Arc::clone(&hi), read_at(2, 2)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    for v in 1..=3 {
        lis.interval(v);
    }
    let mut state = State::new();
    for copy in [lo.id(), hi.id()] {
        let result = join_copy(&mut lis, &LaneViews, &mut state, &mut Default::default(), copy);
        assert_eq!(result, JoinResult::Joined);
    }
    let kept = lis.blocks().iter().flatten().cloned().collect::<Vec<_>>();
    assert_eq!(kept.len(), 3, "both copies are gone");
    let dests = |insn: &Arc<Insn>| insn.what.as_ref().unwrap().dests.clone();
    assert_eq!(dests(&kept[0]), vec![Loc::Held(Held { value: 2, width: 1, offset: 0 })]);
    assert_eq!(dests(&kept[1]), vec![Loc::Held(Held { value: 2, width: 1, offset: 1 })]);
}

/// The high byte joins before the low one, while the pair is not yet live at
/// the byte's def: the def still keeps the other lane (the copy it replaces
/// read it). It started the pair, so the low lane was dead there and a
/// reload of the pair was given its registers (lz4c -Oz returned 0x3131).
#[test]
fn test_a_byte_joined_into_a_lane_before_the_pair_is_live_keeps_the_other_lane() {
    let (d1, d3) = (def_at(1, 1), def_at(3, 1));
    let (lo, hi) = (lane_copy(2, 0, 1), lane_copy(2, 1, 3));
    let was = body(&[(&[d1, d3, Arc::clone(&lo), Arc::clone(&hi), read_at(2, 2)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    for v in 1..=3 {
        lis.interval(v);
    }
    let mut state = State::new();
    let result = join_copy(&mut lis, &LaneViews, &mut state, &mut Default::default(), hi.id());
    assert_eq!(result, JoinResult::Joined);
    let kept = lis.blocks().iter().flatten().cloned().collect::<Vec<_>>();
    let definer = kept.iter().find(|insn| insn.def_lanes.iter().any(|(v, _)| *v == 2)).expect("the byte's def");
    assert_eq!(definer.partial_defs, vec![2], "premise: the def is of a lane of the pair; it keeps the rest");
}

/// The high byte is computed before the low one's copy, which starts the pair
/// (`undef_super`). Once the high byte joins its lane the pair is live at the
/// low copy: it must keep the high lane, else the high byte's def reads dead
/// and is deleted (lz4c -Oz returned 0x57b3).
#[test]
fn test_a_lane_def_after_a_joined_lane_keeps_it() {
    let (d3, d1) = (def_at(3, 1), def_at(1, 1));
    let (lo, hi) = (lane_copy(2, 0, 1), lane_copy(2, 1, 3));
    let mut starts = (*lo).clone();
    starts.undef_super = true;
    let lo = Arc::new(starts);
    let was = body(&[(&[d3, d1, Arc::clone(&lo), Arc::clone(&hi), read_at(2, 2)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    for v in 1..=3 {
        lis.interval(v);
    }
    let mut state = State::new();
    let result = join_copy(&mut lis, &LaneViews, &mut state, &mut Default::default(), hi.id());
    assert_eq!(result, JoinResult::Joined);
    let kept = lis.blocks().iter().flatten().cloned().collect::<Vec<_>>();
    let low = kept
        .iter()
        .find(|insn| insn.def_lanes.iter().any(|(_, lanes)| *lanes == llrm_lir::valuelanes::ValueLanes::at(0, 1)))
        .expect("the low copy");
    assert!(!low.undef_super && low.partial_defs == vec![2], "{low:?}");
}

/// The low lane copy of a pair that an earlier join left plain (no
/// `undef_super`, nothing kept) stands over the high lane once that joins:
/// it must keep it too, else the low def is the only one the high lane's
/// readers see and the main range loses the high lane's stretch (lz4c -O2
/// asserted "Inconsistent LiveInterval" in the union).
#[test]
fn test_a_plain_lane_def_keeps_a_lane_joined_after_it() {
    let (d3, d1) = (def_at(3, 1), def_at(1, 1));
    let (lo, hi) = (lane_copy(2, 0, 1), lane_copy(2, 1, 3));
    assert!(!lo.undef_super && !lo.partial_defs.contains(&2), "premise: the low copy keeps nothing");
    let was = body(&[(&[d3, d1, Arc::clone(&lo), Arc::clone(&hi), read_at(2, 2)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    for v in 1..=3 {
        lis.interval(v);
    }
    let mut state = State::new();
    let result = join_copy(&mut lis, &LaneViews, &mut state, &mut Default::default(), hi.id());
    assert_eq!(result, JoinResult::Joined);
    let kept = lis.blocks().iter().flatten().cloned().collect::<Vec<_>>();
    let low = kept
        .iter()
        .find(|insn| insn.def_lanes.iter().any(|(_, lanes)| *lanes == llrm_lir::valuelanes::ValueLanes::at(0, 1)))
        .expect("the low copy");
    assert!(low.partial_defs == vec![2], "{low:?}");
}

/// One instruction defines both bytes of a pair (a LEA's address): once both
/// join their lanes it defines the whole pair. The high lane's copy kept the
/// low one, so the def was marked to read the pair, which nothing defined
/// before it: the pair was live from the function entry and the split of it
/// died on "Cannot overlap different values" (6502, write_through_parameter
/// -O1).
#[test]
fn test_one_instruction_defining_both_bytes_does_not_read_the_pair() {
    let both = Arc::new(Insn::new(0, None, None, vec![1, 3], vec![]));
    let (lo, hi) = (lane_copy(2, 0, 1), lane_copy(2, 1, 3));
    assert!(hi.partial_defs == vec![2], "premise: the high copy keeps the low lane");
    let was = body(&[(&[Arc::clone(&both), Arc::clone(&lo), Arc::clone(&hi), read_at(2, 2)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    for v in 1..=3 {
        lis.interval(v);
    }
    let mut state = State::new();
    for copy in [lo.id(), hi.id()] {
        let result = join_copy(&mut lis, &LaneViews, &mut state, &mut Default::default(), copy);
        assert_eq!(result, JoinResult::Joined);
    }
    let kept = lis.blocks().iter().flatten().cloned().collect::<Vec<_>>();
    let definer = kept.iter().find(|insn| insn.defines.contains(&2)).expect("the def of both bytes");
    assert!(definer.partial_defs.is_empty(), "{definer:?}");
    let at = lis.indexes.get_instruction_index(definer.id());
    assert!(!lis.interval(2).live_at(&at), "live before its def");
}

/// A copy of a pair built by lane defs, the pair still read after it, was
/// refused (whole values with lane defs never joined): the quicksort inner loop
/// of the 6502 at -O2 copied its element address (`lda rc16; sta rc22; lda
/// rc17; sta rc23`) every trip, 2 instructions and 3% of the cycles.
#[test]
fn test_a_whole_copy_of_a_pair_built_by_lane_defs_is_joined() {
    let (d1, d3) = (def_at(1, 1), def_at(3, 1));
    let (lo, hi) = (lane_copy(2, 0, 1), lane_copy(2, 1, 3));
    let whole = copy(4, 2);
    let was = body(&[(&[d1, d3, lo, hi, Arc::clone(&whole), read_at(2, 2), read_at(4, 2)], &[])]);
    let mut lis = LiveIntervals::new(&was);
    for v in 1..=4 {
        lis.interval(v);
    }
    let mut state = State::new();
    let result = join_copy(&mut lis, &LaneViews, &mut state, &mut Default::default(), whole.id());
    assert_eq!(result, JoinResult::Joined, "the copy of the pair stayed");
    let kept = lis.blocks().iter().flatten().cloned().collect::<Vec<_>>();
    assert!(kept.iter().all(|insn| insn.id() != whole.id()), "the copy is gone");
    assert!(kept.iter().all(|insn| !insn.defines.contains(&4) && !insn.uses.contains(&4)), "{kept:?}");
}

/// A byte copied into the low lane of a pair names the same width at the same
/// offset as a copy between two bytes, so it was taken for one: the byte (`al`)
/// shares no palette with the pair (`ax`) whole, and the copy stayed (crc16 -Oz
/// round-tripped a byte through `h`). Its lane def says it is a lane.
#[test]
fn test_a_byte_copied_into_the_low_lane_is_a_lane_copy_not_a_byte_copy() {
    let env = env_with_palettes(&[(1, &[RegId::AL]), (2, &[RegId::AX])]);
    assert!(!env.can_share(1, 2), "premise: the byte and the pair share no registers whole");
    assert!(env.can_share_sub(1, 2), "premise: al is the low byte of ax");
    let lane = lane_copy(2, 0, 1);
    let pair = super::pair::CoalescerPair::set_registers(&lane, &env).expect("a lane of the pair");
    assert!(pair.is_partial() && pair.lane_offset() == 0, "the byte is the pair's low lane");
    assert!(super::pair::full_copy(&lane).is_none(), "a lane def is not a full copy");
}

/// A byte joins the lane of a pair only where some register of the pair's
/// palette has a register of the byte's palette at that offset: `ah` is the
/// byte above `al` in `ax`, and `al` is not. Before, `can_share_lane` had no
/// answer and every copy into a high byte stayed.
#[test]
fn test_a_byte_joins_the_lane_of_the_pair_that_has_that_byte_at_that_offset() {
    let env = env_with_palettes(&[(1, &[RegId::AX]), (2, &[RegId::AH]), (3, &[RegId::AL])]);
    assert!(env.can_share_lane(2, 1, 1), "ah is the byte above al");
    assert!(!env.can_share_lane(3, 1, 1), "al is the low byte, not the high one");
    assert!(env.can_share_sub(3, 1), "premise: al is the low byte of ax");
}

/// A target that does not join lanes says no whatever the registers.
#[test]
fn test_a_target_without_lane_joins_leaves_every_lane_copy() {
    let mut env = env_with_palettes(&[(1, &[RegId::AX]), (2, &[RegId::AH])]);
    env.joins_lanes = false;
    assert!(!env.can_share_lane(2, 1, 1));
}

/// `TargetEnv::should_coalesce` built a `Join` (two palette clones, use-kind
/// sums) for every copy and handed it to a `should_join` that said yes: 13 M of
/// the 88 M the coalescer costs on jpeg_fixed (1839 calls, 7 K instructions
/// each), and on arm64 shellsort 17.6 M of 41 M (571 joins, 31 K each). A
/// target with no opinion builds none, and neither does a join that leaves
/// both values the registers they had (it prices 0, so the rule says yes).
#[test]
fn test_a_target_with_no_opinion_on_a_join_is_not_asked_to_build_one() {
    use std::collections::BTreeSet;

    use llrm_lir::registers::RegId;

    use super::PinnedCopies;
    use super::env::{JOINS_BUILT, TargetEnv};
    let run = |should_join: Option<Box<dyn Fn(&super::env::Join) -> bool>>, free: bool, narrows: bool| {
        let c = copy(2, 1);
        let was = body(&[(&[constant_named(1, "CONST_I32"), Arc::clone(&c)], &[1]), (&[read(2)], &[])]);
        let palette: BTreeSet<RegId> = [RegId::AX, RegId::BX].into_iter().collect();
        let narrower: BTreeSet<RegId> = if narrows { [RegId::AX].into_iter().collect() } else { palette.clone() };
        let env = TargetEnv {
            palettes: IndexMap::from_iter([(1, std::rc::Rc::new(palette)), (2, std::rc::Rc::new(narrower))]).into(),
            pins: IndexMap::default(),
            size: false,
            keep_pinned: false,
            aliases: Default::default(),
            should_join,
            freq: Vec::new(),
            remat: None,
            remat_wins: None,
            joins_global_copies: false,
            pinned_copies: PinnedCopies::Joined,
            keeps_split_params: false,
            joins_lanes: false,
            joins_loop_carried_first: false,
            regs: None,
            kind_of: None,
            kinds: Default::default(),
            check_kinds: false,
            free_when_unnarrowed: free,
        };
        let mut lis = LiveIntervals::new(&was);
        let before = JOINS_BUILT.with(std::cell::Cell::get);
        let result = join_copy(&mut lis, &env, &mut State::new(), &mut Default::default(), c.id());
        assert_eq!(result, JoinResult::Joined);
        JOINS_BUILT.with(std::cell::Cell::get) - before
    };
    let yes = || Some(Box::new(|_: &super::env::Join| true) as Box<dyn Fn(&super::env::Join) -> bool>);
    assert_eq!(run(yes(), false, false), 1, "premise: an opinion is built a join for");
    assert_eq!(run(None, false, false), 0);
    assert_eq!(run(yes(), true, false), 0, "a join that narrows nothing is priced 0 and taken unbuilt");
    assert_eq!(run(yes(), true, true), 1, "a join that takes a register away is priced");
}

/// `v := implicit_def`: the value a phi's predecessor gets where the phi's
/// input is poison.
fn implicit_def(v: u32) -> Arc<Insn> {
    let what = Semantics {
        name: Some(crate::processimpdefs::IMPLICIT_DEF.into()),
        dests: vec![held(v)],
        ..Semantics::new(Operation::Nothing)
    };
    Arc::new(Insn::new(0, None, Some(what), vec![v], vec![]))
}

/// A run-time unroll's prolog leaves two phi values the same (`acc.unr` from
/// poison, `acc.unr2` from 0.0) and both are copies of one prolog value. The
/// bypass edge gives `v2` an `implicit_def` that overlaps `v1`'s 0.0: the pin
/// erases it (`ErasableImplicitDef`), the two join, and no copy is left.
/// Without the port `v1` and `v2` stayed two registers with a copy in the
/// prolog loop: wasm bench/recfloat at O2 was 512 B to the pin's 487.
#[test]
fn test_an_implicit_def_overlapping_a_live_value_is_erased_by_the_join() {
    let bypass = block_at(0, vec![def(1), implicit_def(2), jump(0x20)], &[0x20, 0x10]);
    let prolog = block_at(0x10, vec![def(3), copy(2, 3), copy(1, 3), jump(0x20)], &[0x20]);
    let exit = block_at(0x20, vec![read(1), read(2)], &[]);
    let was = body_of(vec![bypass, prolog, exit]);
    let mut lis = LiveIntervals::new(&was);
    let stats = super::driver::run(&mut lis, &AnyClass, &[0, 0, 0]);
    assert!(stats.joined >= 1, "premise: something joined: {stats:?}");
    let after = lis.body_like(&was);
    let insns: Vec<_> = after.blocks.iter().flat_map(|one| one.insns.iter()).collect();
    let copies = insns
        .iter()
        .filter(|one| one.what.as_ref().is_some_and(|w| w.sources.iter().any(|s| matches!(s, Loc::Held(_)))))
        .count();
    assert_eq!(copies, 0, "a copy is left: {insns:?}");
    let last = insns.iter().rev().find(|one| one.uses.len() == 1).unwrap();
    let reads: Vec<u32> =
        insns.iter().filter(|one| one.defines.is_empty() && one.uses.len() == 1).map(|one| one.uses[0]).collect();
    assert_eq!(reads.len(), 2, "{last:?}");
    assert_eq!(reads[0], reads[1], "the two phi values are one register");
}

/// `v := mov value`: a constant with its value, for a size price.
fn constant_of(
    v: u32,
    value: i64,
    width: u32,
) -> Arc<Insn> {
    let what = Semantics {
        name: Some("mov".into()),
        dests: vec![Loc::Held(Held { value: v, width, offset: 0 })],
        sources: vec![Loc::Imm(crate::model::ir::Imm { value, width, address: None })],
        ..Semantics::new(Operation::Move)
    };
    Arc::new(Insn::new(0, None, Some(what), vec![v], vec![]))
}

/// The encoded sizes of a flat 32-bit target: a copy is two bytes, three for a
/// word (66h) or a qword (REX.W), a zero is `xor` (two), any other constant
/// five.
fn flat_bytes() -> llrm_target::MoveBytes {
    llrm_target::MoveBytes {
        plain: 4,
        copy: |width, _| if width == 4 { 2 } else { 3 },
        literal: |number, _, _, _| if number == 0 { 2 } else { 5 },
    }
}

/// Whether the copy of the constant `value`, which stays read after the loop,
/// is made again in a build for size, with `price` as the target's.
fn size_copy_of_constant_is_remade(
    value: i64,
    width: u32,
    price: Option<super::env::RematWins>,
) -> bool {
    size_copy_of_def_is_remade(constant_of(1, value, width), width, price)
}

/// `size_copy_of_constant_is_remade` for any definition `a` of value 1.
fn size_copy_of_def_is_remade(
    a: Arc<Insn>,
    width: u32,
    price: Option<super::env::RematWins>,
) -> bool {
    size_copy_of_def_is_remade_after(Vec::new(), Vec::new(), a, width, price)
}

/// `size_copy_of_def_is_remade`, with `before` the definition and `after` the
/// copy.
fn size_copy_of_def_is_remade_after(
    before: Vec<Arc<Insn>>,
    after: Vec<Arc<Insn>>,
    a: Arc<Insn>,
    width: u32,
    price: Option<super::env::RematWins>,
) -> bool {
    use std::collections::BTreeSet;

    let wide = |v: u32| Loc::Held(Held { value: v, width, offset: 0 });
    let what = Semantics {
        name: Some("mov".into()),
        dests: vec![wide(2)],
        sources: vec![wide(1)],
        ..Semantics::new(Operation::Move)
    };
    let c = Arc::new(Insn::new(0, None, Some(what), vec![2], vec![1]));
    let head: Vec<Arc<Insn>> = before.into_iter().chain([a, Arc::clone(&c)]).chain(after).collect();
    let was = body(&[(&head, &[1]), (&[read(2), step(1), step(2)], &[1, 2]), (&[read(1)], &[])]);
    let palette: std::rc::Rc<BTreeSet<RegId>> = std::rc::Rc::new([RegId::AX, RegId::BX].into_iter().collect());
    let env = TargetEnv {
        palettes: IndexMap::from_iter([(1, std::rc::Rc::clone(&palette)), (2, palette)]).into(),
        pins: IndexMap::default(),
        size: true,
        keep_pinned: false,
        aliases: Default::default(),
        should_join: None,
        freq: Vec::new(),
        remat: Some(Box::new(|_| true)),
        remat_wins: price,
        joins_global_copies: false,
        pinned_copies: PinnedCopies::Joined,
        keeps_split_params: false,
        joins_lanes: false,
        joins_loop_carried_first: false,
        regs: None,
        kind_of: None,
        kinds: Default::default(),
        check_kinds: false,
        free_when_unnarrowed: false,
    };
    let mut lis = LiveIntervals::new(&was);
    let result = join_copy(&mut lis, &env, &mut State::new(), &mut Default::default(), c.id());
    result == JoinResult::Joined && !names(&lis).contains(&(vec![2], vec![1]))
}

/// The target's encodings decide at size: a word zero (`xor` 2 B against a 66h
/// copy, 3 B) is remade, a dword zero is a tie with the copy and stays one, and
/// so does a constant dearer than the copy. A qword zero is remade too, as the
/// pin's coalescer does: its `xor` beats the REX.W copy. A guard that kept it a
/// copy (WIDE-ZERO-REMAT) moved no cell of the corpus or of the 126
/// QuickrBasic modules at m64 and m32 -Os when removed, 2026-12-16.
#[test]
fn test_for_size_a_zero_that_stays_read_is_made_again_where_the_target_prices_it() {
    let price = || Some(super::pass::remat_priced(flat_bytes()));
    assert!(size_copy_of_constant_is_remade(0, 2, price()), "xor 2 B against a 3 B copy");
    assert!(!size_copy_of_constant_is_remade(0, 4, price()), "a tie keeps the copy");
    assert!(!size_copy_of_constant_is_remade(7, 2, price()), "5 B against a 3 B copy");
    assert!(size_copy_of_constant_is_remade(0, 8, price()), "a qword zero's xor beats the REX.W copy");
}

/// A target that states no price keeps DEVIATE C10: at size no copy of a
/// constant that stays read is remade (40 of 813 sources +1,383 bytes).
#[test]
fn test_for_size_without_a_price_a_constant_that_stays_read_stays_a_copy() {
    assert!(!size_copy_of_constant_is_remade(0, 2, None));
}

/// mul_constants m32 -Os: `mov edx, eax` became `lea eax, [esi+0x3c6ef35f]` (6
/// B for 2): the definition was an `lea` of a register and a constant, not a
/// plain constant, which the byte price did not cover and let through. It stays
/// a copy.
#[test]
fn test_for_size_an_lea_of_a_register_that_stays_read_stays_a_copy() {
    let base = Loc::Held(Held { value: 9, width: 4, offset: 0 });
    let what = Semantics {
        name: Some("lea".into()),
        dests: vec![held(1)],
        sources: vec![base, Loc::Imm(crate::model::ir::Imm { value: 0x3c6e_f35f, width: 4, address: None })],
        ..Semantics::new(Operation::Move)
    };
    let lea = Arc::new(Insn::new(0, None, Some(what), vec![1], vec![9]));
    let price = Some(super::pass::remat_priced(flat_bytes()));
    assert!(!size_copy_of_def_is_remade_after(vec![def(9)], vec![read(9)], lea, 4, price));
}

/// `is_carried` asked every instruction that names a register whether it is
/// a copy into it, reads included: a value read 300 times looked at 300
/// instructions for each step of its chain of copies (exec.c's `exec_loop`:
/// 2.5 % of its compile). Only the definitions are looked at.
#[test]
fn test_a_carried_value_looks_at_the_definitions_of_each_register_in_its_chain() {
    let reads: Vec<Arc<Insn>> = (0..300).map(|_| read(2)).collect();
    let was = body(&[(&[def(1)], &[1]), (&[copy(2, 1)], &[2]), (&reads, &[])]);
    let mut lis = LiveIntervals::new(&was);
    let start = lis.indexes.get_mbb_start_idx(0);
    super::driver::take_carried_looks();
    assert!(!super::driver::is_carried(&mut lis, 2, &start, super::pair::move_copy));
    let looks = super::driver::take_carried_looks();
    assert!(looks > 0, "premise: no definition was looked at");
    assert!(looks <= 4, "{looks} instructions looked at for a register with one definition and 300 reads");
}

/// One value of an immediate, copied 150 times, then defined again so that no
/// copy can join it: each copy is made again as the immediate, and each took
/// a read from the source. The source's interval was cut back to its uses once
/// per copy, not once after them all as the pin defers it
/// (`LateRematUpdateThreshold`, `lateLiveIntervalUpdate`).
#[test]
fn test_a_value_with_many_copies_made_again_is_cut_back_once() {
    let copies = 150u32;
    let mut insns = vec![def(1)];
    insns.extend((0..copies).map(|k| copy(10 + k, 1)));
    insns.push(def(1));
    insns.push(read(1));
    insns.extend((0..copies).map(|k| read(10 + k)));
    let was = body(&[(&insns, &[])]);
    let mut lis = LiveIntervals::new(&was);
    crate::liveness::liveintervals::SHRUNK.with(|one| one.borrow_mut().clear());
    super::driver::run(&mut lis, &AnyClass, &[0]);
    let shrunk = crate::liveness::liveintervals::SHRUNK.with(|one| one.borrow().iter().filter(|&&r| r == 1).count());
    assert!(shrunk <= 2, "the source was cut back {shrunk} times for {copies} copies");
    let made_again = names(&lis).iter().filter(|(d, u)| d.len() == 1 && d[0] >= 10 && u.is_empty()).count();
    assert_eq!(made_again, copies as usize, "premise: every copy is made again as the immediate");
}

/// DEVIATE SPLIT-PARAMS keeps a parameter's copy outside the entry apart. With
/// fixed copies made before the coalescer, the entry delivers a fresh value and
/// copies it into the parameter (the live-in `COPY`); the rule looked only at
/// the delivered value, joined the split, and msort's `lo` held a saved
/// register from entry: its base-case test came after the pushes.
#[test]
fn test_a_parameter_the_entry_copies_out_of_its_delivery_keeps_its_split() {
    use std::collections::BTreeSet;

    let mut delivery = Insn::new(0, None, None, vec![58], vec![]);
    delivery.delivers = vec![(Held { value: 58, width: 4, offset: 0 }, RegId::EAX)];
    let split = copy(46, 1);
    let was = body(&[(&[Arc::new(delivery), copy(1, 58), read(1)], &[1]), (&[Arc::clone(&split), read(46)], &[])]);
    let palette: BTreeSet<RegId> = [RegId::EAX, RegId::EBX].into_iter().collect();
    let env = TargetEnv {
        palettes: IndexMap::from_iter([1, 46, 58].map(|value| (value, std::rc::Rc::new(palette.clone())))).into(),
        pins: IndexMap::from_iter([(58, RegId::EAX)]),
        size: false,
        keep_pinned: true,
        aliases: Default::default(),
        should_join: None,
        freq: Vec::new(),
        remat: None,
        remat_wins: None,
        joins_global_copies: true,
        pinned_copies: PinnedCopies::Left,
        keeps_split_params: true,
        joins_lanes: false,
        joins_loop_carried_first: false,
        regs: None,
        kind_of: None,
        kinds: Default::default(),
        check_kinds: false,
        free_when_unnarrowed: false,
    };
    let mut lis = LiveIntervals::new(&was);
    let result = join_copy(&mut lis, &env, &mut State::new(), &mut Default::default(), split.id());
    assert_eq!(result, JoinResult::Rejected, "the parameter's split was joined back into the entry's value");
}

/// DEVIATE SPLIT-PARAMS keeps only an argument's own copy apart. A loop's
/// carrier starts as the argument and is defined again by the back edge; the
/// header's copy of it was taken for a split of the argument and kept, so the
/// sum of `recsum` copied its accumulator every trip (i486 -O1: 15 instructions
/// a trip against the pin's 14).
#[test]
fn test_a_copy_of_a_loop_carrier_that_started_as_a_parameter_is_joined() {
    use std::collections::BTreeSet;

    let mut delivery = Insn::new(0, None, None, vec![58], vec![]);
    delivery.delivers = vec![(Held { value: 58, width: 4, offset: 0 }, RegId::EAX)];
    let header = copy(46, 1);
    let was = body(&[
        (&[Arc::new(delivery), copy(1, 58)], &[1]),
        (&[Arc::clone(&header), read(46), constant_named(9, "CONST_I32"), copy(1, 9)], &[1, 2]),
        (&[read(1)], &[]),
    ]);
    let palette: BTreeSet<RegId> = [RegId::EAX, RegId::EBX].into_iter().collect();
    let env = TargetEnv {
        palettes: IndexMap::from_iter([1, 9, 46, 58].map(|value| (value, std::rc::Rc::new(palette.clone())))).into(),
        pins: IndexMap::from_iter([(58, RegId::EAX)]),
        size: false,
        keep_pinned: true,
        aliases: Default::default(),
        should_join: None,
        freq: Vec::new(),
        remat: None,
        remat_wins: None,
        joins_global_copies: true,
        pinned_copies: PinnedCopies::Left,
        keeps_split_params: true,
        joins_lanes: false,
        joins_loop_carried_first: false,
        regs: None,
        kind_of: None,
        kinds: Default::default(),
        check_kinds: false,
        free_when_unnarrowed: false,
    };
    let mut lis = LiveIntervals::new(&was);
    let result = join_copy(&mut lis, &env, &mut State::new(), &mut Default::default(), header.id());
    assert_ne!(result, JoinResult::Rejected, "the loop carrier's copy was kept apart as a parameter");
}

/// `isLocalCopy` and `applyTerminalRule` pass over a copy with a physical end
/// (RegisterCoalescer.cpp, `SrcReg.isPhysical() || DstReg.isPhysical()`): a
/// value kept pinned (`FixedCopies`' register) is one. Ours listed the copy
/// into a fixed register as local, ahead of the copies the pin tries first.
#[test]
fn test_a_copy_into_a_kept_pinned_value_is_neither_local_nor_terminal() {
    use std::collections::BTreeSet;

    let into = copy(2, 1);
    let was = body(&[(&[constant_named(1, "CONST_I32"), Arc::clone(&into), read(2)], &[])]);
    let palette: BTreeSet<RegId> = [RegId::EAX, RegId::EBX].into_iter().collect();
    let env = |keep_pinned: bool| TargetEnv {
        palettes: IndexMap::from_iter([1, 2].map(|value| (value, std::rc::Rc::new(palette.clone())))).into(),
        pins: IndexMap::from_iter([(2, RegId::EAX)]),
        size: false,
        keep_pinned,
        aliases: Default::default(),
        should_join: None,
        freq: Vec::new(),
        remat: None,
        remat_wins: None,
        joins_global_copies: true,
        pinned_copies: PinnedCopies::Left,
        keeps_split_params: false,
        joins_lanes: false,
        joins_loop_carried_first: false,
        regs: None,
        kind_of: None,
        kinds: Default::default(),
        check_kinds: false,
        free_when_unnarrowed: false,
    };
    let mut lis = LiveIntervals::new(&was);
    assert!(
        super::driver::is_local_copy(&mut lis, &env(false), into.id()),
        "premise: a copy inside one block is local"
    );
    assert!(!super::driver::is_local_copy(&mut lis, &env(true), into.id()), "a copy into a fixed register was local");
    assert!(!super::driver::apply_terminal_rule(&mut lis, &env(true), into.id(), 0));
}

/// [`AnyClass`] for a target that keeps a parameter's split copies and tries
/// the copies between blocks first.
struct SplitParams;

impl CoalescerEnv for SplitParams {
    fn can_share(
        &self,
        _a: u32,
        _b: u32,
    ) -> bool {
        true
    }

    fn joins_global_copies(&self) -> bool {
        true
    }

    fn keeps_split_params(&self) -> bool {
        true
    }
}

/// `n` blocks after an entry that loads a value for each. A block copies its
/// value into one the last block reads, and has a copy of its own besides.
/// How far `counter` went up over the run that joins them all.
fn looked_at(
    n: u32,
    counter: &'static std::thread::LocalKey<std::cell::Cell<usize>>,
) -> usize {
    let entry: Vec<_> = (0..n).map(|k| load(1000 + k)).collect();
    let middle: Vec<_> =
        (0..n).map(|k| [copy(2000 + k, 1000 + k), load(3000 + k), copy(4000 + k, 3000 + k), read(4000 + k)]).collect();
    let last: Vec<_> = (0..n).map(|k| read(2000 + k)).collect();
    let next: Vec<[i64; 1]> = (0..=n).map(|k| [i64::from(k) + 1]).collect();
    let mut blocks: Vec<(&[Arc<Insn>], &[i64])> = vec![(&entry, &next[0])];
    blocks.extend(middle.iter().zip(&next[1..]).map(|(insns, next)| (&insns[..], &next[..])));
    blocks.push((&last, &[]));
    let was = body(&blocks);
    let mut lis = LiveIntervals::new(&was);
    let before = counter.get();
    let stats = super::driver::run(&mut lis, &SplitParams, &vec![0; blocks.len()]);
    assert_eq!(stats.joined, 2 * n as usize, "premise: every copy is joined");
    counter.get() - before
}

/// Whether a copy's source is a parameter was asked of every instruction of the
/// entry block, for each copy below it: a third of the coalescer's work over
/// 2,048 joins. Only the source's own definitions can say so.
#[test]
fn test_the_definitions_looked_at_for_a_parameter_grow_with_the_copies() {
    let counter = &super::register_coalescer::DEFS_LOOKED_AT;
    let (small, large) = (looked_at(16, counter), looked_at(32, counter));
    assert!(small > 0, "premise: a parameter is asked for");
    assert!(large <= 2 * small, "{small} instructions looked at for 16 copies, {large} for 32");
}

/// After each block's copies the local list was looked through too, which holds
/// the local copies of every block before it. The pin looks through the list it
/// tried and the work list (`copyCoalesceWorkList`).
#[test]
fn test_the_local_copies_are_not_looked_through_for_each_block() {
    let counter = &super::driver::SLOTS_LOOKED_AT;
    let (small, large) = (looked_at(16, counter), looked_at(32, counter));
    assert!(small > 0, "premise: a list is looked through");
    assert!(large <= 2 * small, "{small} slots looked at for 16 blocks, {large} for 32");
}

/// `computeAssignment` looked up the instruction of every value of both sides
/// to ask whether it is an `implicit_def`, which matters only to a value that
/// overlaps one of the other side: 3.5% of the compile of fixed_point -O2 on
/// the z80.
#[test]
fn test_a_value_that_overlaps_none_is_not_asked_whether_it_is_an_implicit_def() {
    let asked = |values: usize| {
        let c = copy(2, 1);
        let mut insns: Vec<_> = (0..values).flat_map(|_| [load(1), read(1)]).collect();
        insns.extend([load(1), Arc::clone(&c), read(2)]);
        let mut lis = LiveIntervals::new(&body(&[(&insns, &[])]));
        assert_eq!(lis.interval(1).valnos.len(), values + 1, "premise: a value a def");
        lis.interval(2);
        let counter = &crate::processimpdefs::ASKED;
        counter.with(|asked| asked.set(0));
        let result = join_copy(&mut lis, &AnyClass, &mut State::new(), &mut Default::default(), c.id());
        assert_eq!(result, JoinResult::Joined);
        counter.with(std::cell::Cell::get)
    };
    assert_eq!(asked(9), asked(1));
}

/// A join copied both live ranges before it knew whether the values can share a
/// register, and dropped the copies where they cannot.
#[test]
fn test_mapping_the_values_of_a_join_copies_no_live_range() {
    use std::rc::Rc;
    let c = copy(2, 1);
    let insns = [load(1), Arc::clone(&c), read(2), load(2), read(1), read(2)];
    let mut lis = LiveIntervals::new(&body(&[(&insns, &[])]));
    let (src, dst) = (lis.interval_rc(1), lis.interval_rc(2));
    let cp = super::CoalescerPair::set_registers(&c, &AnyClass).expect("a copy");
    let mut vals = super::joinvals::JoinVals::new(&mut lis, &cp, Rc::clone(&dst), Rc::clone(&src));
    assert!(!vals.map_values(0) || !vals.map_values(1), "premise: v2's second value overlaps v1");
    // one is the table's, one this test's, one the side's
    assert_eq!((Rc::strong_count(&src), Rc::strong_count(&dst)), (3, 3));
}
