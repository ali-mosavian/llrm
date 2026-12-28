//! `visitBitCast` at the pin: the folds that remove a bitcast.

use llrm_mir::datalayout::DataLayout;
use llrm_mir::module::InstId;
use llrm_mir::opcode::{CastOp, Opcode};

use crate::combine::{Combiner, Visit, combine_with_declared};
use crate::combine_bitcast::visit_bitcast;
use crate::testing::{parsed, printed};

fn visit(
    c: &mut Combiner,
    inst: InstId,
) -> Visit {
    if c.function.instruction(inst).opcode == Opcode::Cast(CastOp::BitCast) {
        visit_bitcast(c, inst)
    } else {
        Visit::None
    }
}

/// @f after `visitBitCast` alone.
fn combined(text: &str) -> String {
    let mut module = parsed(text);
    let globals = module.globals.clone();
    let metadata = module.metadata.clone();
    let mut declared = llrm_mir::passes::Declared::of(&module);
    let (context, function) = module.function_mut("f").expect("@f");
    combine_with_declared(context, &globals, &metadata, &DataLayout::default(), function, visit, &mut declared);
    declared.place(&mut module).expect("places");
    printed(&module)
}

/// A bitcast of a select on a compare of the select's own type (which
/// `commonCastTransforms` leaves) stayed a bitcast after a select with a
/// constant arm; the pin selects in the cast's type.
#[test]
fn a_bitcast_of_a_select_with_a_constant_arm_selects_in_the_new_type() {
    let out = combined(
        "define float @f(i32 %a) {
b0:
  %c = icmp eq i32 %a, 5
  %s = select i1 %c, i32 %a, i32 1065353216
  %r = bitcast i32 %s to float
  ret float %r
}
",
    );
    assert!(out.contains("select i1 %c, float %0, float 1.0"), "{out}");
}

/// A bitcast of a select whose arm is a bitcast from the cast's type: that arm
/// is the operand, the other is cast.
#[test]
fn a_bitcast_of_a_select_of_a_bitcast_arm_selects_the_operand() {
    let out = combined(
        "define float @f(i1 %c, float %x, i32 %y) {
b0:
  %b = bitcast float %x to i32
  %s = select i1 %c, i32 %b, i32 %y
  %r = bitcast i32 %s to float
  ret float %r
}
",
    );
    assert!(out.contains("select i1 %c, float %x, float %0"), "{out}");
    assert!(out.contains("%0 = bitcast i32 %y to float"), "{out}");
}

/// The mirror arm: `select c, y, bitcast x`.
#[test]
fn a_bitcast_of_a_select_of_a_bitcast_false_arm_selects_the_operand() {
    let out = combined(
        "define float @f(i1 %c, float %x, i32 %y) {
b0:
  %b = bitcast float %x to i32
  %s = select i1 %c, i32 %y, i32 %b
  %r = bitcast i32 %s to float
  ret float %r
}
",
    );
    assert!(out.contains("select i1 %c, float %0, float %x"), "{out}");
}

/// A select with another user is kept: the fold would add a select.
#[test]
fn a_select_with_two_users_keeps_its_type() {
    let out = combined(
        "define float @f(i1 %c, i32 %a, ptr %p) {
b0:
  %s = select i1 %c, i32 %a, i32 1065353216
  store i32 %s, ptr %p
  %r = bitcast i32 %s to float
  ret float %r
}
",
    );
    assert!(out.contains("%r = bitcast i32 %s to float"), "{out}");
}

/// The sign of a float spliced from another float's bits with an integer
/// known not to be negative stayed three integer operations and two moves
/// through a GPR; the pin makes it `copysign`.
#[test]
fn the_sign_of_one_float_and_the_bits_of_a_positive_int_are_a_copysign() {
    let out = combined(
        "define float @f(float %x, i32 %y) {
b0:
  %m = and i32 %y, 2147483647
  %xb = bitcast float %x to i32
  %s = and i32 %xb, -2147483648
  %o = or i32 %s, %m
  %r = bitcast i32 %o to float
  ret float %r
}
",
    );
    assert!(out.contains("%0 = bitcast i32 %m to float"), "{out}");
    assert!(out.contains("call float @llvm.copysign.f32(float %0, float %x)"), "{out}");
}

/// The `or`'s operands the other way round, in a double.
#[test]
fn the_copysign_idiom_matches_a_commuted_or() {
    let out = combined(
        "define double @f(double %x, i64 %y) {
b0:
  %m = lshr i64 %y, 1
  %xb = bitcast double %x to i64
  %s = and i64 %xb, -9223372036854775808
  %o = or i64 %m, %s
  %r = bitcast i64 %o to double
  ret double %r
}
",
    );
    assert!(out.contains("@llvm.copysign.f64(double %0, double %x)"), "{out}");
}

/// A magnitude that may be negative is not a copysign.
#[test]
fn a_magnitude_that_may_be_negative_is_not_a_copysign() {
    let out = combined(
        "define float @f(float %x, i32 %y) {
b0:
  %xb = bitcast float %x to i32
  %s = and i32 %xb, -2147483648
  %o = or i32 %s, %y
  %r = bitcast i32 %o to float
  ret float %r
}
",
    );
    assert!(!out.contains("copysign"), "{out}");
}

/// A `float` that goes through an `i32` phi web (a loop-carried phi and a
/// load) stayed an integer phi with a bitcast after it: the pin makes the
/// whole web `float`.
#[test]
fn a_phi_web_between_two_casts_is_retyped_with_its_load() {
    let out = combined(
        "define float @f(i1 %c, float %b, ptr %p) {
entry:
  %v = load i32, ptr %p
  br i1 %c, label %loop, label %other
loop:
  %q = phi i32 [ %v, %entry ], [ %y, %loop ]
  %y = bitcast float %b to i32
  br i1 %c, label %loop, label %join
other:
  %y2 = bitcast float %b to i32
  br label %join
join:
  %z = phi i32 [ %q, %loop ], [ %y2, %other ]
  %r = bitcast i32 %z to float
  ret float %r
}
",
    );
    assert!(out.contains("load float, ptr %p"), "{out}");
    assert!(out.contains("phi float"), "{out}");
    assert!(!out.contains("bitcast i32 %z"), "{out}");
}

/// A load with a second user keeps its type: retyping it would make another
/// bitcast.
#[test]
fn a_phi_web_with_a_shared_load_is_left() {
    let out = combined(
        "define float @f(i1 %c, float %b, ptr %p, ptr %q) {
entry:
  %v = load i32, ptr %p
  store i32 %v, ptr %q
  br i1 %c, label %t, label %e
t:
  br label %join
e:
  %y = bitcast float %b to i32
  br label %join
join:
  %z = phi i32 [ %v, %t ], [ %y, %e ]
  %r = bitcast i32 %z to float
  ret float %r
}
",
    );
    assert!(out.contains("%v = load i32, ptr %p"), "{out}");
}

/// A phi web whose cast is stored (and used by nothing else) is the store
/// fold's: the phi keeps its type.
#[test]
fn a_cast_with_only_store_users_is_left_to_the_store_fold() {
    let out = combined(
        "define void @f(i1 %c, float %a, float %b, ptr %p) {
entry:
  br i1 %c, label %t, label %e
t:
  %x = bitcast float %a to i32
  br label %join
e:
  %y = bitcast float %b to i32
  br label %join
join:
  %z = phi i32 [ %x, %t ], [ %y, %e ]
  %r = bitcast i32 %z to float
  store float %r, ptr %p
  ret void
}
",
    );
    assert!(out.contains("phi i32"), "{out}");
}

/// `bitcast (and (bitcast X to <4 x i32>), Y) to <2 x i64>` kept both casts;
/// the pin logic-operates in the cast's type, one cast on `Y`.
#[test]
fn a_vector_bitcast_of_logic_on_a_cast_of_the_target_type_drops_a_cast() {
    let out = combined(
        "define <2 x i64> @f(<2 x i64> %x, <4 x i32> %y) {
b0:
  %a = bitcast <2 x i64> %x to <4 x i32>
  %m = and <4 x i32> %a, %y
  %r = bitcast <4 x i32> %m to <2 x i64>
  ret <2 x i64> %r
}
",
    );
    assert!(out.contains("%0 = bitcast <4 x i32> %y to <2 x i64>"), "{out}");
    assert!(out.contains("= and <2 x i64> %x, %0"), "{out}");
}

/// A vector `xor` with a constant is cast before the `xor`.
#[test]
fn a_vector_bitcast_of_logic_with_a_constant_casts_the_operand_first() {
    let out = combined(
        "define <2 x i64> @f(<4 x i32> %x) {
b0:
  %m = xor <4 x i32> %x, <i32 -2147483648, i32 0, i32 -2147483648, i32 0>
  %r = bitcast <4 x i32> %m to <2 x i64>
  ret <2 x i64> %r
}
",
    );
    assert!(out.contains("%0 = bitcast <4 x i32> %x to <2 x i64>"), "{out}");
    assert!(out.contains("xor <2 x i64> %0,"), "{out}");
}

/// A scalar bitcast of logic is left: the pin restricts the fold to vectors.
#[test]
fn a_scalar_bitcast_of_logic_is_left() {
    let out = combined(
        "define i64 @f(double %x, i64 %y) {
b0:
  %a = bitcast double %x to i64
  %m = and i64 %a, %y
  ret i64 %m
}
",
    );
    assert!(out.contains("%a = bitcast double %x to i64"), "{out}");
}

/// A floating-point vector from the `and` of an FP-origin and an
/// integer-origin cast: the `and` is made in the integer operand's type.
#[test]
fn a_float_vector_bitcast_of_logic_of_two_casts_is_done_in_the_integer_type() {
    let out = combined(
        "define <2 x double> @f(<2 x double> %x, <4 x i32> %y) {
b0:
  %a = bitcast <2 x double> %x to <2 x i64>
  %b = bitcast <4 x i32> %y to <2 x i64>
  %m = and <2 x i64> %a, %b
  %r = bitcast <2 x i64> %m to <2 x double>
  ret <2 x double> %r
}
",
    );
    assert!(out.contains("= and <4 x i32> %"), "{out}");
    assert!(out.contains("to <2 x double>"), "{out}");
    assert!(!out.contains("and <2 x i64>"), "{out}");
}
