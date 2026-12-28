//! `visitBitCast` at the pin: the folds that remove a bitcast.

use llrm_mir::datalayout::DataLayout;
use llrm_mir::module::InstId;
use llrm_mir::opcode::{CastOp, Opcode};

use crate::combine::{Combiner, Visit, combine_with};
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
    let (context, function) = module.function_mut("f").expect("@f");
    combine_with(context, &globals, &metadata, &DataLayout::default(), function, visit);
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
