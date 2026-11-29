//! Tests of the EarlyCSE translation (`early-cse<memssa>`): what its scoped
//! tables and generation count do.

use llrm_analysis::testing::DOS;

use super::EarlyCse;
use crate::testing::{managed, parsed};

fn run(body: &str) -> String {
    managed(&mut parsed(&format!("{DOS}{body}")), EarlyCse::default())
}

/// A commuted add was a second add, which `gvn` found much later.
#[test]
fn test_a_commuted_operation_is_the_one_before() {
    let after = run("define i32 @f(i32 %x, i32 %y) {
b0:
  %a = add i32 %x, %y
  %b = add i32 %y, %x
  %c = mul i32 %a, %b
  ret i32 %c
}
");
    assert_eq!(after.matches("add i32").count(), 1, "{after}");
}

/// A compare with its operands exchanged and the predicate swapped is the same
/// value.
#[test]
fn test_a_swapped_compare_is_the_one_before() {
    let after = run("define i1 @f(i32 %x, i32 %y) {
b0:
  %a = icmp slt i32 %x, %y
  %b = icmp sgt i32 %y, %x
  %c = and i1 %a, %b
  ret i1 %c
}
");
    assert_eq!(after.matches("icmp").count(), 1, "{after}");
}

/// A select on the inverted condition with its arms exchanged is the same
/// value.
#[test]
fn test_an_inverted_select_is_the_one_before() {
    let after = run("define i32 @f(i32 %x, i32 %y, i32 %p, i32 %q) {
b0:
  %c1 = icmp slt i32 %x, %y
  %c2 = icmp sge i32 %x, %y
  %a = select i1 %c1, i32 %p, i32 %q
  %b = select i1 %c2, i32 %q, i32 %p
  %r = add i32 %a, %b
  ret i32 %r
}
");
    assert_eq!(after.matches("select").count(), 1, "{after}");
}

/// A load of a cell just stored is the stored value.
#[test]
fn test_a_load_after_a_store_is_the_stored_value() {
    let after = run("define i32 @f(ptr %p, i32 %v) {
b0:
  store i32 %v, ptr %p
  %l = load i32, ptr %p
  ret i32 %l
}
");
    assert!(!after.contains("load") && after.contains("ret i32 %v"), "{after}");
}

/// Two loads with no write between are one.
#[test]
fn test_a_second_load_is_the_first() {
    let after = run("define i32 @f(ptr %p) {
b0:
  %a = load i32, ptr %p
  %b = load i32, ptr %p
  %r = add i32 %a, %b
  ret i32 %r
}
");
    assert_eq!(after.matches("load").count(), 1, "{after}");
}

/// Of two stores to a cell with nothing reading it between, the first is dead.
#[test]
fn test_a_store_overridden_by_the_next_is_removed() {
    let after = run("define void @f(ptr %p) {
b0:
  store i32 1, ptr %p
  store i32 2, ptr %p
  ret void
}
");
    assert_eq!(after.matches("store").count(), 1, "{after}");
    assert!(after.contains("store i32 2"), "{after}");
}

/// A call that may write the cell ends what was loaded from it.
#[test]
fn test_a_load_is_not_forwarded_across_a_call_that_may_write() {
    let after = run("declare void @opaque(ptr)

define i32 @f(ptr %p) {
b0:
  %a = load i32, ptr %p
  call void @opaque(ptr %p)
  %b = load i32, ptr %p
  %r = add i32 %a, %b
  ret i32 %r
}
");
    assert_eq!(after.matches("load").count(), 2, "{after}");
}

/// The branch taken tells the condition: in the arm a repeat of it is a
/// constant.
#[test]
fn test_a_condition_is_known_in_the_arm_it_chose() {
    let after = run("define i1 @f(i32 %x) {
b0:
  %c = icmp eq i32 %x, 0
  br i1 %c, label %t, label %e

t:
  %d = icmp eq i32 %x, 0
  ret i1 %d

e:
  ret i1 false
}
");
    assert!(after.contains("ret i1 true"), "{after}");
}

/// `CallValue::canHandle` takes a call that only reads or only writes memory.
/// A callee that also touches `inaccessiblemem` is neither, and LLVM's
/// `early-cse<memssa>` keeps both calls of `@a` and `@b` below (checked with
/// the pinned `opt`, 24.0.0git d1106deb71cc) while it takes the second of
/// `@c`'s. `call_key` reads `memory::of`, which counts every location; the
/// narrower `accessible` summary would take `@b` for a reader and `@a` for a
/// call that touches nothing, and drop the second call of each.
#[test]
fn test_a_call_that_touches_inaccessible_memory_is_not_a_read_only_or_write_only_call() {
    let after = run("declare i32 @a(ptr) memory(inaccessiblemem: readwrite)
declare i32 @b(ptr) memory(argmem: read, inaccessiblemem: write)
declare i32 @c(ptr) memory(argmem: read)

define i32 @f(ptr %p) {
b0:
  %a1 = call i32 @a(ptr %p)
  %a2 = call i32 @a(ptr %p)
  %b1 = call i32 @b(ptr %p)
  %b2 = call i32 @b(ptr %p)
  %c1 = call i32 @c(ptr %p)
  %c2 = call i32 @c(ptr %p)
  %s1 = add i32 %a1, %a2
  %s2 = add i32 %b1, %b2
  %s3 = add i32 %c1, %c2
  %s4 = add i32 %s1, %s2
  %s5 = add i32 %s4, %s3
  ret i32 %s5
}
");
    assert_eq!(after.matches("call i32 @a").count(), 2, "{after}");
    assert_eq!(after.matches("call i32 @b").count(), 2, "{after}");
    assert_eq!(after.matches("call i32 @c").count(), 1, "{after}");
}

/// `simplifyInstruction` was a stub of a few identities, so a compare that only
/// known bits decide (`(x & 7) u< 8`) stayed in the function.
#[test]
fn test_a_compare_the_known_bits_decide_is_folded() {
    let after = run("define i1 @f(i32 %x) {
b0:
  %m = and i32 %x, 7
  %c = icmp ult i32 %m, 8
  ret i1 %c
}
");
    assert!(!after.contains("icmp"), "{after}");
}

/// A compare implied by the branch that dominates it is the branch's answer
/// (`isImpliedByDomCondition`, which needs the dominator tree in the query).
#[test]
fn test_a_compare_the_dominating_branch_implies_is_folded() {
    let after = run("define i32 @f(i32 %x) {
b0:
  %a = icmp ult i32 %x, 10
  br i1 %a, label %b1, label %b2
b1:
  %c = icmp ult i32 %x, 20
  %r = zext i1 %c to i32
  ret i32 %r
b2:
  ret i32 0
}
");
    assert_eq!(after.matches("icmp").count(), 1, "{after}");
}

/// A store in one arm of a diamond before a load, and no write between that
/// load and one after the next join (x_hash's `keys[slot]`): LLVM's walker
/// answers the one `MemoryPhi` for the later load, and it dominates the
/// earlier load's access. The manager's walk answered a set of nearest defs
/// ({live-on-entry, the store}); a def that did not dominate kept the second
/// load, 524 B instead of 515.
#[test]
fn test_a_load_after_a_join_is_the_one_before_it_when_a_phi_is_the_clobber() {
    let after = run("define i32 @f(ptr %p, i1 %c, i1 %d) {
b0:
  br i1 %c, label %b1, label %b2
b1:
  store i32 1, ptr %p
  br label %b3
b2:
  br label %b3
b3:
  %x = load i32, ptr %p
  br i1 %d, label %b4, label %b5
b4:
  br label %b6
b5:
  br label %b6
b6:
  %y = load i32, ptr %p
  %r = add i32 %x, %y
  ret i32 %r
}
");
    assert_eq!(after.matches("load").count(), 1, "{after}");
}

const ONE_LOAD_TWICE: &str = "define i32 @f(ptr %p) {
b0:
  %a = load i32, ptr %p
  %b = load i32, ptr %p
  %r = add i32 %a, %b
  ret i32 %r
}
";

fn mssa_misses_over(passes: Vec<Box<dyn llrm_mir::passes::FunctionPass>>) -> (u64, u64) {
    crate::testing::mssa_misses_over(&format!("{DOS}{ONE_LOAD_TWICE}"), passes)
}

/// EarlyCSE removes the second load through `MemorySSAUpdater` and says it kept
/// MemorySSA (EarlyCSE.cpp `PA.preserve<MemorySSAAnalysis>()`): the graph a
/// pass asks for after it is the one it updated, not a new one. The manager
/// checks it against a fresh build (`verify_invalidation`). Before, EarlyCSE
/// built its own graph per body and the manager's was dropped with its change:
/// the pass after it computed MemorySSA again (2 computations, not 1).
#[test]
fn test_the_memory_graph_early_cse_updated_is_the_one_the_next_pass_gets() {
    let (hits, misses) = mssa_misses_over(vec![
        Box::new(crate::testing::AsksMssa { forgets: false }),
        Box::new(EarlyCse::default()),
        Box::new(crate::testing::AsksMssa { forgets: false }),
    ]);
    assert_eq!(misses, 1, "MemorySSA was computed again after EarlyCSE updated it");
    assert!(hits >= 2, "EarlyCSE and the pass after it read the one graph: {hits} hits");
}

/// A pass that edits and keeps nothing still drops it: the graph after is new.
#[test]
fn test_the_memory_graph_is_computed_again_after_a_pass_that_keeps_nothing() {
    let (_, misses) = mssa_misses_over(vec![
        Box::new(crate::testing::AsksMssa { forgets: true }),
        Box::new(crate::testing::AsksMssa { forgets: false }),
    ]);
    assert_eq!(misses, 2, "a pass that named nothing kept MemorySSA");
}

/// EarlyFPM's EarlyCSE has no MemorySSA (`EarlyCSEPass()`,
/// PassBuilderPipelines.cpp#L1180; `UseMemorySSA` false, EarlyCSE.cpp#L1815):
/// it asks for no graph. Built anyway, d_faces -O2 built MemorySSA 11 times
/// more than the pin's one per function (22.7 M of 42.3 M in EarlyCSE).
#[test]
fn test_early_cse_without_memory_ssa_builds_no_graph() {
    let (hits, misses) = mssa_misses_over(vec![Box::new(EarlyCse { memory_ssa: false })]);
    assert_eq!((hits, misses), (0, 0), "MemorySSA was asked for");
    let (hits, misses) = mssa_misses_over(vec![Box::new(EarlyCse::default())]);
    assert!(hits + misses > 0, "premise: with MemorySSA it asks for the graph");
}

/// Without MemorySSA a load past a write is a new load (`isSameMemGeneration`
/// is false unless the generations are equal, EarlyCSE.cpp#L1074); with it a
/// store to a cell that cannot alias the loaded one is not in the way.
#[test]
fn test_without_memory_ssa_a_load_past_a_store_to_another_cell_is_not_the_first() {
    let body = "define i32 @f(ptr noalias %p, ptr noalias %q) {
b0:
  %a = load i32, ptr %p
  store i32 7, ptr %q
  %b = load i32, ptr %p
  %r = add i32 %a, %b
  ret i32 %r
}
";
    let with = managed(&mut parsed(&format!("{DOS}{body}")), EarlyCse::default());
    let without = managed(&mut parsed(&format!("{DOS}{body}")), EarlyCse { memory_ssa: false });
    assert_eq!(with.matches("load").count(), 1, "premise: with MemorySSA the second load goes:\n{with}");
    assert_eq!(without.matches("load").count(), 2, "{without}");
}

/// A load of a constant table is the one before a call that may write
/// anything (`pointsToConstantMemory`, `opt` agrees). QCport's
/// `config.c` kept the second `load [_fields + i + 4]` after a `strncpy`
/// when EarlyCSE read unannotated accesses: +34 B over three modules.
#[test]
fn test_a_load_of_a_constant_table_survives_a_call() {
    let after = run("@fields = internal constant [4 x i16] [i16 1, i16 2, i16 3, i16 4]

declare ptr @strncpy_(ptr, ptr, i16)

define i16 @f(ptr noundef %base, ptr noundef %src, i16 %i) {
b0:
  %p = getelementptr inbounds i16, ptr @fields, i16 %i
  %a = load i16, ptr %p
  %d = getelementptr inbounds i8, ptr %base, i16 %a
  %c = call ptr @strncpy_(ptr %d, ptr %src, i16 63)
  %b = load i16, ptr %p
  %r = add i16 %a, %b
  ret i16 %r
}
");
    assert_eq!(after.matches("load i16").count(), 1, "{after}");
}

/// EarlyCSE cloned the whole context to give MemorySSA a view the walk's
/// interned constants did not reach (`Context::int` interns through `&self`, so
/// the copy bought nothing): 0.7 M Ir over 22 runs of d_faces, plus its drop.
#[test]
fn test_a_run_clones_no_context() {
    use llrm_mir::counts::{Event, get};
    let before = get(Event::ContextClones);
    let after = run("define i32 @f(i1 %c, i32 %x) {
b0:
  br i1 %c, label %a, label %b
a:
  %p = add i32 %x, 1
  ret i32 %p
b:
  %q = add i32 %x, 1
  ret i32 %q
}
");
    assert!(after.contains("define i32 @f"), "{after}");
    assert_eq!(get(Event::ContextClones), before, "earlycse cloned the context");
}

/// Every run forked the whole body for the view of the function as it was,
/// though 15 of 22 runs on the corpus change nothing (EC-1): 9.8 M Ir and a
/// drop of 3.1 M over 453 runs of memory_expansion.
#[test]
fn test_a_run_that_changes_nothing_forks_no_body() {
    use llrm_mir::counts::{Event, get};
    let before = get(Event::FunctionForks);
    let after = run("define i32 @f(i32 %x, i32 %y) {
b0:
  %p = add i32 %x, 1
  %q = add i32 %y, 2
  %r = add i32 %p, %q
  ret i32 %r
}
");
    assert!(after.contains("%r = add i32 %p, %q"), "premise: nothing is removed: {after}");
    assert_eq!(get(Event::FunctionForks), before, "earlycse forked the body");
}

/// Two loads with equal `!range` nodes were one load that lost its range, so
/// `ipsccp` found no argument range for quicksort's `sort` (+30% clocks).
#[test]
fn test_a_load_cse_keeps_the_range_both_loads_carry() {
    let after = run("define i16 @f(ptr %p) {
b0:
  %a = load i16, ptr %p, !range !0
  %b = load i16, ptr %p, !range !1
  %c = add i16 %a, %b
  ret i16 %c
}
!0 = !{i16 0, i16 100}
!1 = !{i16 0, i16 100}
");
    assert_eq!(after.matches("load").count(), 1, "{after}");
    assert!(after.contains("!range"), "{after}");
}

/// EarlyCSE.cpp#L1459: an `invariant.start` of the location makes it
/// invariant from the generation it stands in, so a load of it after a call
/// that may write memory is the load before it. MIR had no `invariant.start`,
/// so both loads stayed.
#[test]
fn test_a_load_past_a_call_is_the_one_before_under_an_invariant_start() {
    let with = |start_before_first_load: bool, start_after_call: bool| {
        let start = "%s = call ptr @llvm.invariant.start.p0(i64 4, ptr %q)";
        run(&format!(
            "declare ptr @llvm.invariant.start.p0(i64 immarg, ptr nocapture)
declare void @ext(ptr)

define i32 @f(ptr %q, ptr %p) {{
b0:
  {}
  %a = load i32, ptr %q
  call void @ext(ptr %p)
  {}
  %b = load i32, ptr %q
  %c = add i32 %a, %b
  ret i32 %c
}}
",
            if start_before_first_load { start } else { "" },
            if start_after_call { start } else { "" },
        ))
    };
    let none = with(false, false);
    assert_eq!(none.matches("load i32").count(), 2, "premise: the call separates the loads: {none}");
    let scoped = with(true, false);
    assert_eq!(scoped.matches("load i32").count(), 1, "{scoped}");
    // The scope began after the call: the first load was of a location that
    // was still being written.
    let late = with(false, true);
    assert_eq!(late.matches("load i32").count(), 2, "{late}");
}

const UMIN: &str =
    "declare i16 @llvm.umin.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)\n";

/// The C zip dot loop (`i < na && i < nb`) kept `umin(%na, %nb)` from LICM and
/// `umin(%nb, %na)` from the trip count: a second call the pin's EarlyCSE
/// numbers with the first (`llvm.` calls that touch no memory are values,
/// commutative ones with their arguments in either order). +4 B in the
/// preheader at m16.
#[test]
fn test_umin_with_swapped_arguments_is_the_one_before() {
    let after = run(&format!(
        "{UMIN}define i16 @f(i16 %a, i16 %b) {{
b0:
  %x = call i16 @llvm.umin.i16(i16 %a, i16 %b)
  %y = call i16 @llvm.umin.i16(i16 %b, i16 %a)
  %z = add i16 %x, %y
  ret i16 %z
}}
"
    ));
    assert_eq!(after.matches("call i16 @llvm.umin").count(), 1, "{after}");
}

/// The same call twice is one, and `umin` is not `umax` and not a
/// non-commutative intrinsic with its arguments swapped.
#[test]
fn test_distinct_intrinsics_and_noncommutative_swaps_stay() {
    let after = run(
        "declare i16 @llvm.umin.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i16 @llvm.umax.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i16 @llvm.usub.sat.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

define i16 @f(i16 %a, i16 %b) {
b0:
  %x = call i16 @llvm.umin.i16(i16 %a, i16 %b)
  %y = call i16 @llvm.umax.i16(i16 %b, i16 %a)
  %s = call i16 @llvm.usub.sat.i16(i16 %a, i16 %b)
  %t = call i16 @llvm.usub.sat.i16(i16 %b, i16 %a)
  %u = add i16 %x, %y
  %v = add i16 %s, %t
  %z = add i16 %u, %v
  ret i16 %z
}
",
    );
    assert_eq!(after.matches("call i16 @llvm.umin").count(), 1, "{after}");
    assert_eq!(after.matches("call i16 @llvm.umax").count(), 1, "{after}");
    assert_eq!(after.matches("call i16 @llvm.usub.sat").count(), 2, "{after}");
}

/// `combineIRFlags` keeps the flags of the value reused when poison from it is
/// already UB. The first `getelementptr inbounds` feeds a load, so it stays
/// `inbounds` when a flagless twin is merged into it. Intersecting always
/// left `a[i+1] = a[i]` with bare GEPs, so `nuw` was never inferred and wasm32
/// idioms.c grew about 36 B.
#[test]
fn test_a_reused_address_keeps_its_flags_when_poison_from_it_is_ub() {
    let after = run("@a = internal global [160 x i16] zeroinitializer

define void @f(i32 %i) {
b0:
  %p = getelementptr inbounds [2 x i8], ptr @a, i32 %i
  %v = load i16, ptr %p
  %q = getelementptr [2 x i8], ptr @a, i32 %i
  store i16 %v, ptr %q
  ret void
}
");
    assert_eq!(after.matches("getelementptr").count(), 1, "premise: the twins merge:\n{after}");
    assert!(after.contains("getelementptr inbounds"), "{after}");
}

/// Poison that is not UB when it is the only use: the flags are intersected.
#[test]
fn test_a_reused_value_loses_flags_the_other_lacks_when_poison_is_not_ub() {
    let after = run("define i32 @f(i32 %x, i32 %y) {
b0:
  %a = add nsw i32 %x, %y
  %b = add i32 %x, %y
  %c = mul i32 %a, %b
  ret i32 %c
}
");
    assert_eq!(after.matches("add").count(), 1, "premise: the adds merge:\n{after}");
    assert!(!after.contains("add nsw"), "{after}");
}

/// A release store to the cell ended nothing: the load after it got the plain
/// store's 1 where the pin forwards the atomic store's 2 (wasm -O2 `fwd`).
#[test]
fn test_a_load_after_a_release_store_does_not_see_the_store_before_it() {
    let after = run("@g = global i32 0

define i32 @f() {
b0:
  store i32 1, ptr @g
  store atomic i32 2, ptr @g release, align 4
  %v = load i32, ptr @g
  ret i32 %v
}
");
    assert!(!after.contains("ret i32 1"), "{after}");
}
