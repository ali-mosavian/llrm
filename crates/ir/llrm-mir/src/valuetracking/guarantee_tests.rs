//! `gp` against the answers of LLVM's `isGuaranteedNotToBePoison` and
//! `isGuaranteedNotToBeUndef` on `tests/vt/guarantee/guarantee.ll`.

use crate::datalayout::DataLayout;
use crate::domtree::DomTree;
use crate::module::{GlobalKind, Operand};
use crate::parse;
use crate::valuetracking::{AssumptionCache, Query, column};

/// The lines `vtdump gp` prints for `text`.
fn dump(text: &str) -> String {
    let module = parse::module(text).expect("parses");
    let layout = DataLayout::default();
    let mut out = String::new();
    for global in &module.globals {
        let GlobalKind::Function(function) = &global.kind else { continue };
        if function.is_declaration() {
            continue;
        }
        let name = global.name.owned().unwrap_or_default();
        let dt = DomTree::of(function);
        let assumptions = AssumptionCache::new(&module, function);
        let entry_first = function.block(function.entry().expect("an entry")).first();
        let mut values: Vec<(Operand, _)> =
            function.parameters().iter().map(|p| (Operand::Value(*p), entry_first)).collect();
        for (_, inst) in function.walk() {
            if let Some(result) = function.instruction(inst).result {
                values.push((Operand::Value(result), Some(inst)));
            }
        }
        for (n, (value, cxt)) in values.into_iter().enumerate() {
            let mut query = Query::new(&module, function, &layout).with_cxt(cxt);
            query.dt = Some(&dt);
            query.assumptions = Some(&assumptions);
            out.push_str(&format!(
                "{name} {n}{}
",
                column(&query, value, "gp")
            ));
        }
    }
    out
}

/// A `noundef` argument, `freeze`, a branch condition or divisor used on the
/// way, a use that must be defined before a call that may not return, and
/// `phi`s over them: each as LLVM answers it. Before `gp`, every one of these
/// was 00.
#[test]
fn test_guaranteed_not_to_be_poison_or_undef_matches_llvm() {
    let text = include_str!("../../tests/vt/guarantee/guarantee.ll");
    assert_eq!(dump(text), EXPECTED);
}

/// A conversion is an `FPMathOperator`: `nnan` or `ninf` on it can make poison,
/// which it was not said to (`canCreateUndefOrPoison`).
#[test]
fn nnan_on_a_conversion_can_make_poison() {
    let text = "define void @f(i32 noundef %n, float noundef %x) {
b0:
  %a = sitofp i32 %n to double
  %b = sitofp nnan i32 %n to double
  %c = fpext float %x to double
  %d = fpext ninf float %x to double
  ret void
}
";
    assert_eq!(dump(text), "f 0 gp=11\nf 1 gp=11\nf 2 gp=11\nf 3 gp=01\nf 4 gp=11\nf 5 gp=01\n");
}

/// A literal struct or an array of one float type takes fast-math flags as the
/// float does: `nnan` on a `select` of a struct was read as making no poison.
#[test]
fn nnan_on_an_aggregate_of_floats_can_make_poison() {
    let select = |flag: &str, ty: &str| {
        format!(
            "define void @f(i1 noundef %c, {ty} noundef %a, {ty} noundef %b) {{
b0:
  %s = select {flag} i1 %c, {ty} %a, {ty} %b
  ret void
}}
"
        )
    };
    for ty in ["{ double, double }", "[2 x <2 x float>]", "<2 x float>"] {
        assert_eq!(dump(&select("", ty)), "f 0 gp=11\nf 1 gp=11\nf 2 gp=11\nf 3 gp=11\n", "{ty}");
        assert_eq!(dump(&select("nnan", ty)), "f 0 gp=11\nf 1 gp=11\nf 2 gp=11\nf 3 gp=01\n", "{ty}");
    }
}

const EXPECTED: &str = "args 0 gp=11
args 1 gp=00
args 2 gp=11
args 3 gp=00
flags 0 gp=00
flags 1 gp=00
flags 2 gp=00
flags 3 gp=00
flags 4 gp=11
flags 5 gp=01
constants 0 gp=00
constants 1 gp=00
constants 2 gp=00
calls 0 gp=00
calls 1 gp=11
calls 2 gp=00
calls 3 gp=00
next_use 0 gp=11
next_use 1 gp=00
next_use 2 gp=11
blocked 0 gp=00
blocked 1 gp=00
divide 0 gp=00
divide 1 gp=10
divide 2 gp=00
dominated 0 gp=10
dominated 1 gp=00
dominated 2 gp=11
dominated 3 gp=00
dominated 4 gp=00
phis 0 gp=11
phis 1 gp=11
phis 2 gp=00
phis 3 gp=11
phis 4 gp=00
phis 5 gp=11
phis 6 gp=00
pointers 0 gp=10
pointers 1 gp=10
pointers 2 gp=11
pointers 3 gp=11
pointers 4 gp=11
pointers 5 gp=11
selects 0 gp=00
selects 1 gp=00
selects 2 gp=00
selects 3 gp=00
selects 4 gp=00
";

/// `isGuaranteedToExecuteForEveryIteration` read `Loop`'s fields from the
/// deleted `loops` module, so the crate stopped building after #2195
/// (`unresolved import crate::loops`). A header instruction before a call that
/// may not return runs on every iteration; one after it, and one outside the
/// header, do not.
#[test]
fn test_every_iteration_is_the_header_up_to_a_call_that_may_not_return() {
    use crate::loopinfo::LoopInfo;
    let module = parse::module(
        "declare void @f()
define i32 @g(i32 %n) {
entry:
  br label %head
head:
  %i = phi i32 [ 0, %entry ], [ %next, %body ]
  %a = add i32 %i, 1
  call void @f()
  %b = add i32 %i, 2
  %c = icmp slt i32 %b, %n
  br i1 %c, label %body, label %exit
body:
  %next = add i32 %i, 3
  br label %head
exit:
  ret i32 %i
}
",
    )
    .expect("parses");
    let layout = DataLayout::default();
    let GlobalKind::Function(function) = &module.globals.iter().find(|g| g.name.as_deref() == Some("g")).unwrap().kind
    else {
        panic!("a function");
    };
    let info = LoopInfo::analyze(&**function, || DomTree::of(function));
    let one = info.top_level_loops().next().expect("a loop");
    let query = Query::new(&module, function, &layout);
    let adds: Vec<_> = function
        .walk()
        .map(|(_, inst)| inst)
        .filter(|&inst| {
            matches!(
                function.instruction(inst).opcode,
                crate::opcode::Opcode::Binary(crate::opcode::BinaryOp::Add)
            )
        })
        .collect();
    let every =
        |inst| crate::valuetracking::guarantee::is_guaranteed_to_execute_for_every_iteration(&query, inst, &one);
    assert!(every(adds[0]));
    assert!(!every(adds[1]));
    assert!(!every(adds[2]));
}

/// Old: an `undef` constant was taken for a value that may be neither: `add
/// undef, 1` and a phi over `undef` answered as LLVM's
/// `isGuaranteedNotToBePoison` and `isGuaranteedNotToBeUndef` do not
/// (poison-only 1, undef 0).
#[test]
fn test_undef_is_not_guaranteed_undef_free_as_llvm_says() {
    let text = include_str!("../../tests/vt/guarantee/undef.ll");
    assert_eq!(dump(text), include_str!("../../tests/vt/guarantee/undef.expected"));
}

/// Old: every `stripPointerCastsSameRepresentation` call put its first value
/// in a hash set it allocated (the pin's `SmallPtrSet<_, 4>` stays in place):
/// LVI made 513 such calls on one d_faces function, 0.5 M Ir. Up to four
/// values take no table; the fifth spills, and a repeat is found on either
/// side.
#[test]
fn test_a_cast_walk_of_up_to_four_values_allocates_no_table() {
    use crate::valuetracking::guarantee::Seen;
    let value = |at: u32| Operand::Value(crate::module::ValueId(at));
    let mut seen = Seen::default();
    for at in 0..4 {
        assert!(seen.insert(value(at)));
        assert!(!seen.spilled(), "{at}");
    }
    assert!(!seen.insert(value(2)));
    assert!(seen.insert(value(4)));
    assert!(seen.spilled());
    assert!(!seen.insert(value(1)) && !seen.insert(value(4)) && seen.insert(value(5)));
}

/// Old: `program_undefined_if_undef_or_poison_of` and
/// `must_execute_ub_if_poison_on_path_to` built a hash set per call (the pin's
/// `SmallPtrSet<_, 16>` stays in place): 5.8x the pin's cost per call on
/// d_faces. Up to sixteen values take no table.
#[test]
fn test_a_poison_walk_of_up_to_sixteen_values_allocates_no_table() {
    use crate::valuetracking::guarantee::PoisonSet;
    let value = |at: u32| Operand::Value(crate::module::ValueId(at));
    let mut set = PoisonSet::default();
    for at in 0..16 {
        assert!(set.insert(value(at)));
        assert!(!set.spilled(), "{at}");
    }
    assert!(!set.insert(value(9)));
    assert!(set.insert(value(16)) && set.spilled());
    assert!(set.contains(&value(0)) && set.contains(&value(16)) && !set.contains(&value(17)));
}

/// Old: every scanned instruction of `program_undefined_if_undef_or_poison_of`
/// ran the 6-register-prologue attribute paths, ~55 Ir each for an `add`:
/// 2.2x the pin per instruction on jpeg_fixed. Opcodes that cannot throw,
/// fail to return or read operands never reach them.
#[test]
fn test_plain_opcodes_never_reach_the_attribute_paths() {
    use crate::valuetracking::guarantee::{
        EFFECT_CHECKS, is_guaranteed_to_transfer_execution_to_successor as transfers, must_trigger_ub,
    };
    let module = parse::module(
        "declare void @h(ptr)
         define i32 @f(i32 %a, ptr %p) {
           %s = add i32 %a, 1
           %c = icmp eq i32 %s, 0
           %v = select i1 %c, i32 %s, i32 %a
           %g = getelementptr i8, ptr %p, i32 4
           %l = load i32, ptr %g
           call void @h(ptr %g)
           ret i32 %v
         }",
    )
    .expect("parses");
    let layout = DataLayout::default();
    let function = module
        .globals
        .iter()
        .find_map(|global| match &global.kind {
            GlobalKind::Function(function) if !function.is_declaration() => Some(function),
            _ => None,
        })
        .expect("a body");
    let q = Query::new(&module, function, &layout);
    let insts: Vec<_> = function.walk().map(|(_, inst)| inst).collect();
    let poison = crate::valuetracking::guarantee::PoisonSet::default();
    let checks = || EFFECT_CHECKS.with(|one| one.get());
    EFFECT_CHECKS.with(|one| one.set(0));
    for &inst in &insts[..4] {
        assert!(transfers(&q, inst));
        assert!(!must_trigger_ub(&q, inst, &poison));
    }
    assert_eq!(checks(), 0, "an add/icmp/select/gep read attributes");
    assert!(transfers(&q, insts[4]), "a plain load transfers");
    assert!(checks() > 0, "a load must still take the full path");
    assert!(!transfers(&q, insts[5]), "a call to a function without willreturn/nounwind");
    assert!(!transfers(&q, insts[6]), "ret");
}

/// `mayReadFromMemory`/`mayWriteToMemory` answered false for every atomic, so
/// an acquire load or a release store counted as touching no memory.
#[test]
fn test_ordered_atomics_read_and_write_and_unordered_ones_only_their_side() {
    let module = parse::module(
        "@g = global i32 0
define void @f() {
entry:
  %a = load atomic i32, ptr @g acquire, align 4
  store atomic i32 %a, ptr @g release, align 4
  %u = load atomic i32, ptr @g unordered, align 4
  store atomic i32 %u, ptr @g unordered, align 4
  ret void
}
",
    )
    .expect("parses");
    let layout = DataLayout::default();
    let GlobalKind::Function(function) = &module.globals.iter().find(|g| g.name.as_deref() == Some("f")).unwrap().kind
    else {
        panic!("a function");
    };
    let query = Query::new(&module, function, &layout);
    let found: Vec<_> = function
        .walk()
        .map(|(_, inst)| inst)
        .filter(|&inst| matches!(
            function.instruction(inst).opcode,
            crate::opcode::Opcode::Atomic(_)
        ))
        .map(|inst| {
            (
                crate::valuetracking::guarantee::may_read_from_memory(&query, inst),
                crate::valuetracking::guarantee::may_write_to_memory(&query, inst),
            )
        })
        .collect();
    assert_eq!(found, [(true, true), (true, true), (true, false), (false, true)]);
}
