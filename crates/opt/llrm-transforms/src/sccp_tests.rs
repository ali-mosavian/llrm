//! Each body is MIR text run by llrm-mir's interpreter before and after; the
//! expected text is what `opt -passes=sccp` makes of the same body (checked
//! with `tools/difftest`).

use llrm_mir::GlobalId;
use llrm_mir::module::{GlobalKind, Module};
use llrm_mir::passes::Outer;
use llrm_mir::valuelattice::ValueLatticeElement;
use llrm_mir::valuetracking::AssumptionCache;

use super::run_sccp;
use crate::predicateinfo::PredicateInfo;
use crate::sccpsolver::{ModuleEnv, ModuleResults, Results, Solver, is_constant};
use crate::testing::{parsed, printed, results};

/// @f after SCCP; whether anything changed.
fn sccped(module: &mut Module) -> bool {
    let outer = Outer::of(module, None);
    let layout = llrm_analysis::testing::layout(module);
    let id = module
        .globals
        .iter()
        .position(|one| one.name.as_deref() == Some("f"))
        .map(|at| llrm_mir::context::GlobalId(at as u32));
    let metadata = outer.metadata.clone();
    let (context, function) = module.function_mut("f").expect("@f");
    let dt = llrm_mir::domtree::DomTree::of(function);
    run_sccp(context, &layout, &outer, &metadata, id, &dt, function).anything
}

/// `text` after SCCP is `expected` and computes what it did on `inputs`.
fn check(
    text: &str,
    expected: &str,
    inputs: &[&[i128]],
) {
    let mut module = parsed(text);
    let before = results(&module, inputs);
    assert_eq!(sccped(&mut module), text != expected);
    assert_eq!(printed(&module), expected);
    assert_eq!(results(&module, inputs), before);
}

/// A branch on a compare of constants goes one way: the other block is gone,
/// and the compare with it.
#[test]
fn test_a_branch_on_a_constant_compare_goes_one_way() {
    check(
        "define i32 @f(i32 %x) {
b0:
  %c = icmp eq i32 1, 1
  br i1 %c, label %b1, label %b2

b1:
  ret i32 7

b2:
  ret i32 8
}
",
        "define i32 @f(i32 %x) {
b0:
  br label %b1

b1:
  ret i32 7
}
",
        &[&[0], &[5]],
    );
}

/// A phi whose feasible inputs agree is that constant, and so is what reads it.
#[test]
fn test_a_phi_of_equal_constants_and_its_user_fold() {
    check(
        "define i32 @f(i1 %c) {
b0:
  br i1 %c, label %b1, label %b2

b1:
  br label %b3

b2:
  br label %b3

b3:
  %p = phi i32 [ 5, %b1 ], [ 5, %b2 ]
  %r = add i32 %p, 1
  ret i32 %r
}
",
        "define i32 @f(i1 %c) {
b0:
  br i1 %c, label %b1, label %b2

b1:
  br label %b3

b2:
  br label %b3

b3:
  ret i32 6
}
",
        &[&[0], &[1]],
    );
}

/// A phi input from an edge that is never taken does not count: the loop
/// counter's `%i` cannot reach `%b3` with a value other than the constant.
#[test]
fn test_a_phi_input_from_an_infeasible_edge_is_ignored() {
    check(
        "define i32 @f(i32 %x) {
b0:
  br i1 false, label %b1, label %b2

b1:
  br label %b3

b2:
  br label %b3

b3:
  %p = phi i32 [ %x, %b1 ], [ 9, %b2 ]
  ret i32 %p
}
",
        "define i32 @f(i32 %x) {
b0:
  br label %b2

b2:
  br label %b3

b3:
  ret i32 9
}
",
        &[&[0], &[3]],
    );
}

/// A sign extension of a value the range says is not negative is a zero
/// extension marked `nneg`, and keeps the name.
#[test]
fn test_a_sign_extension_of_a_non_negative_range_is_a_nneg_zero_extension() {
    check(
        "define i32 @f(i8 %x) {
b0:
  %a = and i8 %x, 127
  %s = sext i8 %a to i32
  ret i32 %s
}
",
        "define range(i32 0, 128) i32 @f(i8 %x) {
b0:
  %a = and i8 %x, 127
  %s = zext nneg i8 %a to i32
  ret i32 %s
}
",
        &[&[0], &[200], &[127]],
    );
}

/// An add whose operand ranges cannot wrap gets `nuw nsw`.
#[test]
fn test_an_add_that_cannot_wrap_gets_the_flags() {
    check(
        "define i32 @f(i8 %x) {
b0:
  %z = zext i8 %x to i32
  %a = add i32 %z, 1
  ret i32 %a
}
",
        "define range(i32 1, 257) i32 @f(i8 %x) {
b0:
  %z = zext i8 %x to i32
  %a = add nuw nsw i32 %z, 1
  ret i32 %a
}
",
        &[&[0], &[255]],
    );
}

/// A switch on a value whose range holds two of its cases drops the third and
/// sends the default to a block of `unreachable`.
#[test]
fn test_a_switch_loses_the_cases_the_range_excludes() {
    check(
        "define i32 @f(i32 %x) {
b0:
  %m = and i32 %x, 1
  switch i32 %m, label %b4 [
    i32 0, label %b1
    i32 1, label %b2
    i32 2, label %b3
  ]

b1:
  ret i32 10

b2:
  ret i32 20

b3:
  ret i32 30

b4:
  ret i32 40
}
",
        "define range(i32 10, 21) i32 @f(i32 %x) {
b0:
  %m = and i32 %x, 1
  switch i32 %m, label %default.unreachable [
    i32 0, label %b1
    i32 1, label %b2
  ]

b1:
  ret i32 10

b2:
  ret i32 20

default.unreachable:
  unreachable
}
",
        &[&[0], &[3]],
    );
}

/// The function returns 3 or 5, so its return value is in `[3, 6)`.
#[test]
fn test_the_return_range_becomes_an_attribute() {
    check(
        "define i32 @f(i1 %c) {
b0:
  %s = select i1 %c, i32 3, i32 5
  ret i32 %s
}
",
        "define range(i32 3, 6) i32 @f(i1 %c) {
b0:
  %s = select i1 %c, i32 3, i32 5
  ret i32 %s
}
",
        &[&[0], &[1]],
    );
}

/// A mask that clears no bit the value can have is the value.
#[test]
fn test_a_mask_the_range_already_fits_is_removed() {
    check(
        "define i32 @f(i8 %x) {
b0:
  %z = zext i8 %x to i32
  %m = and i32 %z, 255
  ret i32 %m
}
",
        "define range(i32 0, 256) i32 @f(i8 %x) {
b0:
  %z = zext i8 %x to i32
  ret i32 %z
}
",
        &[&[0], &[255]],
    );
}

/// `x u< 10` where `x` is known to be in `[0, 4)` is `true`: a branch on it
/// goes one way, through a block whose argument range comes from a `range`
/// attribute.
#[test]
fn test_an_argument_range_decides_a_compare() {
    check(
        "define i32 @f(i32 range(i32 0, 4) %x) {
b0:
  %c = icmp ult i32 %x, 10
  br i1 %c, label %b1, label %b2

b1:
  ret i32 1

b2:
  ret i32 2
}
",
        "define i32 @f(i32 range(i32 0, 4) %x) {
b0:
  br label %b1

b1:
  ret i32 1
}
",
        &[&[0], &[3]],
    );
}

/// A compare a branch has already decided is a constant where the branch holds
/// (`PredicateInfo`'s copy of `%x` carries `[0, 10)` into `%b1`).
#[test]
fn test_a_branch_condition_decides_a_later_compare() {
    check(
        "define i32 @f(i32 %x) {
b0:
  %c = icmp ult i32 %x, 10
  br i1 %c, label %b1, label %b2

b1:
  %d = icmp ult i32 %x, 20
  br i1 %d, label %b3, label %b4

b3:
  ret i32 1

b4:
  ret i32 2

b2:
  ret i32 3
}
",
        "define range(i32 1, 4) i32 @f(i32 %x) {
b0:
  %c = icmp ult i32 %x, 10
  br i1 %c, label %b1, label %b2

b1:
  br label %b3

b3:
  ret i32 1

b2:
  ret i32 3
}
",
        &[&[0], &[9], &[10], &[50]],
    );
}

/// Where `%x == 5` holds, `%x` is 5: what reads it there folds.
#[test]
fn test_an_equality_branch_makes_the_value_a_constant_where_it_holds() {
    check(
        "define i32 @f(i32 %x) {
b0:
  %c = icmp eq i32 %x, 5
  br i1 %c, label %b1, label %b2

b1:
  %r = add i32 %x, 1
  ret i32 %r

b2:
  ret i32 0
}
",
        "define range(i32 0, 7) i32 @f(i32 %x) {
b0:
  %c = icmp eq i32 %x, 5
  br i1 %c, label %b1, label %b2

b1:
  ret i32 6

b2:
  ret i32 0
}
",
        &[&[5], &[6]],
    );
}

/// The rewrites read an instruction by `detached`: all of it but the metadata
/// strings, which a whole clone copied for every instruction they visited
/// (d_faces -O2: the clones were 5.5 of sccp's 16.6 Minstr).
#[test]
fn a_rewrite_reads_an_instruction_without_copying_its_metadata() {
    let mut module = parsed(
        "define i16 @f(ptr %p) {
b0:
  %v = load i16, ptr %p, !tbaa !1
  ret i16 %v
}

!0 = !{!\"root\"}
!1 = !{!0, !0, i64 0}
",
    );
    let (_, function) = module.function_mut("f").expect("@f");
    let load = function
        .walk()
        .map(|(_, inst)| inst)
        .find(|&inst| matches!(
            function.instruction(inst).opcode,
            llrm_mir::opcode::Opcode::Load { .. }
        ))
        .expect("the load");
    assert!(!function.instruction(load).metadata.is_empty(), "the load carries !tbaa");
    let seen = super::detached(function, load);
    assert!(seen.metadata.is_empty());
    assert_eq!((seen.opcode, seen.ty, seen.operands, seen.flags, seen.result), {
        let one = function.instruction(load);
        (one.opcode.clone(), one.ty, one.operands.clone(), one.flags, one.result)
    });
}

/// Solves `text` across its functions as `runIPSCCP` sets the solver up: the
/// return of each in `returns` is tracked, the arguments of each in
/// `arguments`; any other function is called from outside. `drive` solves.
fn module_solved(
    text: &str,
    returns: &[&str],
    arguments: &[&str],
    drive: impl FnOnce(&mut Solver),
) -> (Module, ModuleResults) {
    let mut module = parsed(text);
    let layout = llrm_analysis::testing::layout(&module);
    let declared = module.declarations();
    let mut predicates = Vec::new();
    for (at, global) in module.globals.iter_mut().enumerate() {
        let GlobalKind::Function(function) = &mut global.kind else { continue };
        if function.is_declaration() {
            continue;
        }
        let dt = llrm_mir::domtree::DomTree::of(function);
        let ac = AssumptionCache::of(&module.context, &declared, &module.metadata, function);
        let info = PredicateInfo::new(&module.context, &declared, &module.metadata, function, &dt, &ac);
        predicates.push((GlobalId(at as u32), info));
    }
    let results = {
        let functions = predicates
            .iter()
            .map(|(id, info)| (*id, module.globals[id.0 as usize].function().expect("a function"), info))
            .collect();
        let env = ModuleEnv {
            context: &mut module.context,
            layout: &layout,
            globals: &module.globals,
            metadata: &module.metadata,
        };
        let mut solver = Solver::module(env, functions).expect("a defined function");
        for (id, _) in &predicates {
            let global = &module.globals[id.0 as usize];
            let name = global.name.as_deref().expect("a named function");
            if returns.contains(&name) {
                solver.add_tracked_function(*id);
            }
            if arguments.contains(&name) {
                solver.add_argument_tracked_function(*id);
                continue;
            }
            let function = global.function().expect("a function");
            solver.mark_block_executable_in(*id, function.entry().expect("a body"));
            for index in 0..function.parameters().len() {
                solver.track_value_of_argument_in(*id, index as u32);
            }
        }
        drive(&mut solver);
        solver.into_module_results()
    };
    (module, results)
}

/// What the solve found of `@function`.
fn solved_of<'r>(
    module: &Module,
    results: &'r ModuleResults,
    function: &str,
) -> &'r Results {
    let id = module.named(function).expect("the function");
    &results.functions.iter().find(|(one, _)| *one == Some(id)).expect("solved").1
}

/// The solved state of `%value` in `@function`.
fn lattice_of(
    module: &Module,
    results: &ModuleResults,
    function: &str,
    value: &str,
) -> ValueLatticeElement {
    let body = module.global(module.named(function).expect("the function")).function().expect("a function");
    solved_of(module, results, function).lattice_value(llrm_analysis::testing::value(body, value))
}

fn solve_all(solver: &mut Solver) {
    solver.solve_while_resolved_undefs_in();
}

/// A tracked callee's argument is the join of what its callers pass: 1 and 3
/// make [1, 4), and so does the return each call reads.
#[test]
fn a_tracked_argument_is_the_join_of_the_actuals() {
    let (module, results) = module_solved(
        "define internal i32 @g(i32 %a) {
b0:
  ret i32 %a
}

define i32 @f() {
b0:
  %x = call i32 @g(i32 1)
  %y = call i32 @g(i32 3)
  %s = add i32 %x, %y
  ret i32 %s
}
",
        &["g"],
        &["g"],
        solve_all,
    );
    for (function, value) in [("g", "a"), ("f", "x"), ("f", "y")] {
        let lv = lattice_of(&module, &results, function, value);
        assert!(lv.is_constant_range(false), "%{value}: {lv:?}");
        let range = lv.get_constant_range(false);
        assert_eq!((range.lower, range.upper), (1, 4), "%{value}: {lv:?}");
    }
}

/// A callee nothing calls keeps its argument unknown and runs no block, while
/// the one that is called gets the actual.
#[test]
fn a_callee_never_called_stays_unknown() {
    let (module, results) = module_solved(
        "define internal i32 @h(i32 %a) {
b0:
  ret i32 %a
}

define internal i32 @g(i32 %a) {
b0:
  ret i32 %a
}

define i32 @f() {
b0:
  %x = call i32 @g(i32 2)
  ret i32 %x
}
",
        &["g", "h"],
        &["g", "h"],
        solve_all,
    );
    let h = solved_of(&module, &results, "h");
    let entry = module.global(module.named("h").expect("@h")).function().and_then(|one| one.entry()).expect("a body");
    assert!(lattice_of(&module, &results, "h", "a").is_unknown());
    assert!(!h.is_block_executable(entry));
    assert!(h.tracked_return().is_some_and(ValueLatticeElement::is_unknown));
    assert!(is_constant(&lattice_of(&module, &results, "g", "a")));
}

/// A constant a tracked callee returns is the call's result in the caller;
/// an untracked callee's result is overdefined.
#[test]
fn a_tracked_return_reaches_the_call_and_an_untracked_one_does_not() {
    let (module, results) = module_solved(
        "define internal i32 @g() {
b0:
  ret i32 7
}

define internal i32 @u() {
b0:
  ret i32 7
}

define i32 @f() {
b0:
  %x = call i32 @g()
  %y = call i32 @u()
  %s = add i32 %x, %y
  ret i32 %s
}
",
        &["g"],
        &["g", "u"],
        solve_all,
    );
    let x = lattice_of(&module, &results, "f", "x");
    assert!(is_constant(&x), "{x:?}");
    assert_eq!(x.get_constant_range(true).get_single_element(), Some(7), "{x:?}");
    assert!(lattice_of(&module, &results, "f", "y").is_overdefined());
}

/// A callee that calls itself reaches a fixed point: the base case's 5 is
/// what every call returns, and the recursion's argument widens and stops.
#[test]
fn a_recursive_callee_reaches_a_fixed_point() {
    let (module, results) = module_solved(
        "define internal i32 @r(i32 %n) {
b0:
  %c = icmp eq i32 %n, 0
  br i1 %c, label %b1, label %b2

b1:
  ret i32 5

b2:
  %m = sub i32 %n, 1
  %v = call i32 @r(i32 %m)
  ret i32 %v
}

define i32 @f() {
b0:
  %x = call i32 @r(i32 10)
  ret i32 %x
}
",
        &["r"],
        &["r"],
        solve_all,
    );
    let x = lattice_of(&module, &results, "f", "x");
    assert!(is_constant(&x), "{x:?}");
    assert_eq!(x.get_constant_range(true).get_single_element(), Some(5), "{x:?}");
    assert!(!lattice_of(&module, &results, "r", "n").is_unknown());
}

/// `resolvedUndefsIn` over the module: an add of undef in a callee, unknown
/// after the solve, becomes overdefined; the call to a tracked function that
/// never returns stays unknown.
#[test]
fn resolved_undefs_in_reaches_every_function() {
    let text = "define internal i32 @g(i32 %a) {
b0:
  %u = add i32 %a, undef
  ret i32 %u
}

define internal i32 @k() {
b0:
  unreachable
}

define i32 @f() {
b0:
  %x = call i32 @g(i32 1)
  %y = call i32 @k()
  ret i32 %x
}
";
    let probe = parsed(text);
    let g = probe.named("g").expect("@g");
    let u = llrm_analysis::testing::value(probe.global(g).function().expect("@g"), "u");
    let mut steps = Vec::new();
    let (module, results) = module_solved(text, &["g", "k"], &["g", "k"], |solver| {
        solver.solve();
        steps.push(solver.lattice_value_in(g, u).is_unknown());
        steps.push(solver.resolved_undefs_in());
        solver.solve_while_resolved_undefs_in();
    });
    assert_eq!(steps, [true, true]);
    assert!(lattice_of(&module, &results, "g", "u").is_overdefined());
    assert!(lattice_of(&module, &results, "f", "y").is_unknown());
}

/// Before: a block SCCP found dead was erased though a `blockaddress` names it,
/// and the table's label named nothing (SCCP.cpp:118 keeps it, holding an
/// `unreachable`).
#[test]
fn test_a_dead_block_whose_address_is_taken_stays_holding_an_unreachable() {
    let text = "@t = internal constant [1 x ptr] [ptr blockaddress(@f, %dead)]

define i32 @f() {
entry:
  br i1 false, label %dead, label %live

dead:
  ret i32 1

live:
  ret i32 2
}
";
    let mut module = parsed(text);
    assert!(sccped(&mut module));
    let out = printed(&module);
    assert!(out.contains("\ndead:\n  unreachable"), "{out}");
}

/// Before: SCCP's `removeNonFeasibleEdges` asserted "Terminator must be a br or
/// switch" on an `indirectbr` whose address is a known block (the pin's assert
/// names `indirectbr` too): a debug build aborted on any computed goto the
/// solver could fold. The jump becomes a `br` to its one feasible block.
#[test]
fn test_an_indirectbr_of_a_known_block_address_becomes_a_branch() {
    let text = "@t = internal constant [2 x ptr] [ptr blockaddress(@f, %one), ptr blockaddress(@f, %two)]

define i32 @f() {
entry:
  indirectbr ptr blockaddress(@f, %two), [label %one, label %two]

one:
  ret i32 1

two:
  ret i32 2
}
";
    let mut module = parsed(text);
    assert!(sccped(&mut module));
    let out = printed(&module);
    assert!(!out.contains("indirectbr") && out.contains("br label %two"), "{out}");
}

/// recpow -O2 (REC-5): `power(i % 97 + 2, ...)` is called from a loop whose
/// counter grows by one each solver step. Ten extensions and the pin's
/// `mergeIn` makes it overdefined, so `i % 97` spans both signs and the
/// callee's argument is signed all the way down (27268 cycles against 19758 for
/// the `unsigned` source). With the target's widening the counter keeps its
/// sign.
const COUNTED_CALL: &str = "define internal i64 @g(i64 %b) {
b0:
  ret i64 %b
}

define i64 @f(i32 %n) {
b0:
  br label %h

h:
  %i = phi i32 [ 1, %b0 ], [ %j, %h ]
  %r = srem i32 %i, 97
  %a = add i32 %r, 2
  %w = sext i32 %a to i64
  %x = call i64 @g(i64 %w)
  %j = add nuw nsw i32 %i, 1
  %c = icmp eq i32 %i, %n
  br i1 %c, label %done, label %h

done:
  ret i64 %x
}
";

#[test]
fn a_counter_widened_for_growing_keeps_its_sign_where_the_target_says_so() {
    let non_negative = |keeps: bool| {
        let (module, results) = module_solved(COUNTED_CALL, &["g"], &["g"], |solver| {
            solver.keep_sign_when_widening(keeps);
            solve_all(solver);
        });
        lattice_of(&module, &results, "g", "b").get_constant_range(true).is_all_non_negative()
    };
    assert!(!non_negative(false), "premise: the pin's widening loses the sign");
    assert!(non_negative(true));
}

/// A vector `trunc` (LoopVectorize makes them) panicked in `refineInstruction`
/// ("an integer trunc"): it is left as written.
#[test]
fn test_a_vector_trunc_is_left_alone() {
    let text = "define <4 x i16> @f(<4 x i32> %x) {
b0:
  %t = trunc <4 x i32> %x to <4 x i16>
  ret <4 x i16> %t
}
";
    let mut module = parsed(text);
    assert!(!sccped(&mut module));
    assert_eq!(printed(&module), text);
}

/// `refineInstruction` read a vector's range as one bit wide (`unwrap_or(1)`):
/// every vector `add`, `sub`, `mul` and `shl` came out `nuw nsw`, so `mul <2 x
/// i64> %y, %y` was poison for any `%y` over 32 bits.
#[test]
fn test_a_vector_operation_gets_no_wrap_flags_from_a_one_bit_range() {
    let text = "define <2 x i64> @f(<2 x i64> %x, <2 x i64> %y) {
b0:
  %m = mul <2 x i64> %x, %y
  %a = add <2 x i64> %m, %x
  %s = shl <2 x i64> %a, %y
  ret <2 x i64> %s
}
";
    let mut module = parsed(text);
    assert!(!sccped(&mut module));
    assert_eq!(printed(&module), text);
}

/// The same one-bit range for a vector took the mask of `and <4 x i16> %x, 255`
/// for redundant: the `and` was dropped, and `zext` of `%x` kept the high
/// byte of every lane (arm64 -O2: `ldr d; ushll`, no `bic`).
#[test]
fn test_a_vector_and_mask_is_not_dropped_by_a_one_bit_range() {
    let text = "define <4 x i64> @f(<4 x i16> %x) {
b0:
  %a = and <4 x i16> %x, <i16 255, i16 255, i16 255, i16 255>
  %z = zext <4 x i16> %a to <4 x i64>
  ret <4 x i64> %z
}
";
    let mut module = parsed(text);
    assert!(!sccped(&mut module));
    assert_eq!(printed(&module), text);
}

/// The mask of a vector `and` is kept at every lane width, and when the
/// operand is an `add` result: the one-bit range took all of them for
/// redundant.
#[test]
fn test_a_splat_mask_of_a_vector_is_kept_at_every_lane_width() {
    let text = "define <4 x i32> @f(<4 x i32> %x, <8 x i8> %y, <4 x i16> %z) {
b0:
  %m = and <4 x i32> %x, <i32 255, i32 255, i32 255, i32 255>
  %n = and <8 x i8> %y, <i8 15, i8 15, i8 15, i8 15, i8 15, i8 15, i8 15, i8 15>
  %s = add <4 x i16> %z, %z
  %o = and <4 x i16> %s, <i16 255, i16 255, i16 255, i16 255>
  ret <4 x i32> %m
}
";
    let mut module = parsed(text);
    assert!(!sccped(&mut module));
    assert_eq!(printed(&module), text);
}

/// `ctlz`, `cttz` and `abs` of a vector with the poison flag set were taken for
/// zero: the operand's range was read at the width of the whole vector value
/// (one bit), where the pin reads a lane's, so the result range was the one
/// element `{0}` and `store <4 x i32> zeroinitializer` replaced the count
/// (`xorps` where the pin counts).
#[test]
fn test_a_vector_count_or_abs_with_the_poison_flag_is_not_folded_to_zero() {
    for (name, flag) in [("ctlz", "true"), ("cttz", "true"), ("ctlz", "false"), ("abs", "true"), ("abs", "false")] {
        let text = format!(
            "declare <4 x i32> @llvm.{name}.v4i32(<4 x i32>, i1)
define <4 x i32> @f(<4 x i32> %x) {{
b0:
  %r = call <4 x i32> @llvm.{name}.v4i32(<4 x i32> %x, i1 {flag})
  ret <4 x i32> %r
}}
"
        );
        let mut module = parsed(&text);
        sccped(&mut module);
        let after = printed(&module);
        assert!(after.contains("%r = call") && after.contains("ret <4 x i32> %r"), "{name} {flag}: {after}");
    }
}

/// A module and the predicate info of each of its bodies, as `runIPSCCP`
/// makes them.
fn module_with_predicates(text: &str) -> (Module, Vec<(GlobalId, PredicateInfo)>) {
    let mut module = parsed(text);
    let declared = module.declarations();
    let mut predicates = Vec::new();
    for (at, global) in module.globals.iter_mut().enumerate() {
        let GlobalKind::Function(function) = &mut global.kind else { continue };
        if function.is_declaration() {
            continue;
        }
        let dt = llrm_mir::domtree::DomTree::of(function);
        let ac = AssumptionCache::of(&module.context, &declared, &module.metadata, function);
        let info = PredicateInfo::new(&module.context, &declared, &module.metadata, function, &dt, &ac);
        predicates.push((GlobalId(at as u32), info));
    }
    (module, predicates)
}

const CALLED_WITH_1_AND_3: &str = "define internal i32 @g(i32 %a) {
b0:
  %m = mul i32 %a, 5
  ret i32 %m
}

define i32 @f() {
b0:
  %x = call i32 @g(i32 1)
  %y = call i32 @g(i32 3)
  %s = add i32 %x, %y
  ret i32 %s
}
";

/// A solve put aside and picked up again finds what an unbroken solve does:
/// the range [1, 4) of `@g`'s argument. The specializer edits the module
/// between the two halves, which a solver holding the module cannot allow.
#[test]
fn a_suspended_solve_resumes_where_it_stopped() {
    let (mut module, predicates) = module_with_predicates(CALLED_WITH_1_AND_3);
    let layout = llrm_analysis::testing::layout(&module);
    let g = module.named("g").expect("@g");
    let f = module.named("f").expect("@f");
    let suspended = {
        let env = ModuleEnv {
            context: &mut module.context,
            layout: &layout,
            globals: &module.globals,
            metadata: &module.metadata,
        };
        let mut solver = Solver::module(
            env,
            predicates
                .iter()
                .map(|(id, info)| (*id, module.globals[id.0 as usize].function().expect("a function"), info))
                .collect(),
        )
        .expect("a defined function");
        solver.add_tracked_function(g);
        solver.add_argument_tracked_function(g);
        solver.mark_block_executable_in(f, module.globals[f.0 as usize].function().unwrap().entry().unwrap());
        solver.solve_while_resolved_undefs_in();
        solver.suspend()
    };
    let results = {
        let env = ModuleEnv {
            context: &mut module.context,
            layout: &layout,
            globals: &module.globals,
            metadata: &module.metadata,
        };
        // No solve here: what the first half found has to be all there is.
        let solver = Solver::resume(
            env,
            predicates
                .iter()
                .map(|(id, info)| (*id, module.globals[id.0 as usize].function().expect("a function"), info))
                .collect(),
            suspended,
        );
        solver.into_module_results()
    };
    let argument = lattice_of(&module, &results, "g", "a");
    let range = argument.get_constant_range(false);
    assert_eq!((range.lower, range.upper), (1, 4), "{argument:?}");
}

/// `setLatticeValueForSpecializationArguments`: the formal the specialisation
/// names is the constant it was given, and the others start as the original's.
#[test]
fn a_specialisation_argument_is_the_constant_and_the_rest_copy_the_original() {
    let (mut module, predicates) = module_with_predicates(
        "define internal i32 @orig(i32 %a, i32 %b) {
b0:
  %s = add i32 %a, %b
  ret i32 %s
}

define internal i32 @clone(i32 %a, i32 %b) {
b0:
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f() {
b0:
  %x = call i32 @orig(i32 1, i32 10)
  %y = call i32 @orig(i32 3, i32 20)
  %s = add i32 %x, %y
  ret i32 %s
}
",
    );
    let layout = llrm_analysis::testing::layout(&module);
    let (orig, clone, f) = (module.named("orig").unwrap(), module.named("clone").unwrap(), module.named("f").unwrap());
    let seven = module.context.constant(llrm_mir::context::Constant {
        ty: module.global(orig).function().unwrap().value(module.global(orig).function().unwrap().parameters()[0]).ty,
        kind: llrm_mir::context::ConstantKind::Int(7),
    });
    let results = {
        let functions = predicates
            .iter()
            .map(|(id, info)| (*id, module.globals[id.0 as usize].function().expect("a function"), info))
            .collect();
        let env = ModuleEnv {
            context: &mut module.context,
            layout: &layout,
            globals: &module.globals,
            metadata: &module.metadata,
        };
        let mut solver = Solver::module(env, functions).expect("a defined function");
        solver.add_argument_tracked_function(orig);
        solver.add_argument_tracked_function(clone);
        let entry = |id: GlobalId| module.globals[id.0 as usize].function().unwrap().entry().unwrap();
        solver.mark_block_executable_in(f, entry(f));
        solver.solve_while_resolved_undefs_in();
        solver.set_lattice_value_for_specialization_arguments(clone, orig, &[(0, seven)]);
        solver.mark_block_executable_in(clone, entry(clone));
        solver.solve_while_resolved_undefs_in_list(&[clone]);
        solver.into_module_results()
    };
    let a = lattice_of(&module, &results, "clone", "a");
    assert!(is_constant(&a), "the formal named is the constant: {a:?}");
    let b = lattice_of(&module, &results, "clone", "b");
    let range = b.get_constant_range(false);
    assert_eq!((range.lower, range.upper), (10, 21), "the other copies the original's: {b:?}");
}

/// A solver over `text` with `tracked` returns and `argument_tracked`
/// arguments followed, `entry` run, and the solve done; `body` reads or drives
/// it by name.
fn with_solved<R>(
    text: &str,
    tracked: &[&str],
    argument_tracked: &[&str],
    entry: &str,
    body: impl FnOnce(&mut Solver, &dyn Fn(&str) -> GlobalId, &dyn Fn(&str, &str) -> llrm_mir::module::ValueId) -> R,
) -> R {
    let (mut module, predicates) = module_with_predicates(text);
    let layout = llrm_analysis::testing::layout(&module);
    let names: Vec<(String, GlobalId)> = module
        .globals
        .iter()
        .enumerate()
        .filter_map(|(at, global)| global.name.as_deref().map(|name| (name.to_string(), GlobalId(at as u32))))
        .collect();
    let id = |name: &str| names.iter().find(|(one, _)| one == name).expect("a global").1;
    let value_ids: Vec<(String, String, llrm_mir::module::ValueId)> = module
        .globals
        .iter()
        .filter_map(|global| global.function().map(|function| (global.name.as_deref().unwrap().to_string(), function)))
        .flat_map(|(name, function)| {
            let results = function.walk().filter_map(|(_, inst)| function.instruction(inst).result);
            function
                .parameters()
                .iter()
                .copied()
                .chain(results)
                .filter_map(|one| function.value(one).name.clone().map(|value| (name.clone(), value, one)))
                .collect::<Vec<_>>()
        })
        .collect();
    let value =
        |function: &str, name: &str| value_ids.iter().find(|(f, v, _)| f == function && v == name).expect("a value").2;
    let functions = predicates
        .iter()
        .map(|(at, info)| (*at, module.globals[at.0 as usize].function().expect("a function"), info))
        .collect();
    let env = ModuleEnv {
        context: &mut module.context,
        layout: &layout,
        globals: &module.globals,
        metadata: &module.metadata,
    };
    let mut solver = Solver::module(env, functions).expect("a defined function");
    for name in tracked {
        solver.add_tracked_function(id(name));
    }
    for name in argument_tracked {
        solver.add_argument_tracked_function(id(name));
    }
    let entry_id = id(entry);
    let first = module.globals[entry_id.0 as usize].function().unwrap().entry().unwrap();
    solver.mark_block_executable_in(entry_id, first);
    solver.solve_while_resolved_undefs_in();
    body(&mut solver, &id, &value)
}

const H_CALLED_WITH_2: &str = "define internal i32 @h(i32 %a) {
b0:
  %m = mul i32 %a, 5
  ret i32 %m
}

define internal i32 @k(i32 %a) {
b0:
  %m = mul i32 %a, 5
  ret i32 %m
}

define i32 @f() {
b0:
  %x = call i32 @h(i32 2)
  %w = call i32 @k(i32 2)
  %v = call i32 @k(i32 3)
  %s = add i32 %x, %w
  ret i32 %s
}
";

/// `getConstantOrNull` of a call the solve proved constant is that constant
/// whether the solver is asked in place (`get_constant_or_null_in`) or without
/// switching functions (`constant_or_null_ro`); of one it proved only a range,
/// neither.
#[test]
fn a_call_proved_constant_has_a_constant_and_one_proved_a_range_has_none() {
    let (ro_x, in_x, ro_w, in_w) = with_solved(H_CALLED_WITH_2, &["h", "k"], &["h", "k"], "f", |solver, id, value| {
        let (f, x, w) = (id("f"), value("f", "x"), value("f", "w"));
        (
            solver.constant_or_null_ro(f, x),
            solver.get_constant_or_null_in(f, x),
            solver.constant_or_null_ro(f, w),
            solver.get_constant_or_null_in(f, w),
        )
    });
    assert!(ro_x.is_some() && ro_x == in_x, "{ro_x:?} {in_x:?}");
    assert_eq!((ro_w, in_w), (None, None));
}

const STRUCT_RETURNS: &str = "define internal { i32, i32 } @c() {
b0:
  %a = insertvalue { i32, i32 } undef, i32 1, 0
  %b = insertvalue { i32, i32 } %a, i32 2, 1
  ret { i32, i32 } %b
}

define internal { i32, i32 } @n(i32 %x) {
b0:
  %a = insertvalue { i32, i32 } undef, i32 %x, 0
  %b = insertvalue { i32, i32 } %a, i32 2, 1
  ret { i32, i32 } %b
}

define i32 @f(i32 %p) {
b0:
  %r = call { i32, i32 } @c()
  %s = call { i32, i32 } @n(i32 %p)
  ret i32 0
}
";

/// A tracked function returning a struct is a constant when every field it
/// returns is (`isStructLatticeConstant`), and a call's struct value has an
/// overdefined field when one of the callee's is.
#[test]
fn a_struct_return_is_constant_only_when_every_field_is() {
    let (c, n, over_r, over_s) = with_solved(STRUCT_RETURNS, &["c", "n"], &["c", "n"], "f", |solver, id, value| {
        // `@f`'s parameter is whatever its caller passes.
        solver.mark_overdefined_in(id("f"), value("f", "p"));
        solver.solve_while_resolved_undefs_in();
        (
            solver.is_struct_lattice_constant(id("c")),
            solver.is_struct_lattice_constant(id("n")),
            solver.struct_lattice_overdefined_in(id("f"), value("f", "r")),
            solver.struct_lattice_overdefined_in(id("f"), value("f", "s")),
        )
    });
    assert_eq!((c, n), (true, false), "isStructLatticeConstant of @c, @n");
    assert_eq!((over_r, over_s), (false, true), "an overdefined field of %r, %s");
}

/// `resetLatticeValueFor`: a call the solver had to give up on (overdefined)
/// is what its callee returns again, 10, once reset; the lattice only moves
/// up, so a merge alone would leave it overdefined.
#[test]
fn a_reset_call_is_what_its_callee_returns_again() {
    let (before, after) = with_solved(H_CALLED_WITH_2, &["h"], &["h"], "f", |solver, id, value| {
        let (f, x) = (id("f"), value("f", "x"));
        solver.mark_overdefined_in(f, x);
        let before = solver.constant_or_null_ro(f, x);
        let call = {
            let function = solver.globals()[f.0 as usize].function().unwrap();
            function.walk().find(|&(_, inst)| function.instruction(inst).result == Some(x)).unwrap().1
        };
        solver.reset_lattice_value_for(f, call);
        solver.solve_while_resolved_undefs_in();
        (before, solver.constant_or_null_ro(f, x))
    });
    assert_eq!(before, None, "overdefined has no constant");
    assert!(after.is_some(), "reset: the call is 10 again");
}
