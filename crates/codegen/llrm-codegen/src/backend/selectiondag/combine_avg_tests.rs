//! `foldShiftToAvg`, `combineShiftToAVG`, `expandAVG` and `willNotOverflowAdd`.

use super::dag::{SDValue, SelectionDAG};
use super::dag_function::selected;
use super::isd::ISD;
use super::known_bits::will_not_overflow_add;
use super::mvt::EVT;

fn names(body: &str) -> Vec<String> {
    let ir = format!("target datalayout = \"e-p:32:32-i64:32-n8:16:32\"\n{body}");
    let module = llrm_mir::parse::module(&ir).expect("parses");
    let done = selected(&module, "f", &llrm_x86_m32::M32, crate::backend::cpu::profile("486").expect("a cpu"), &[])
        .unwrap_or_else(|e| panic!("{}", e.0));
    done.body.insns().iter().filter_map(|i| i.what.as_ref()?.name.as_deref().map(str::to_owned)).collect()
}

/// The first version formed `avgflooru` at the wide type after types were
/// legal, and the legalizer could not expand it ("convert node to libcall").
#[test]
fn a_target_without_the_average_keeps_the_add_and_the_shift_of_two_bytes() {
    let seen = names(
        "define i8 @f(i8 %a, i8 %b) {
  %x = zext i8 %a to i32
  %y = zext i8 %b to i32
  %s = add nuw nsw i32 %x, %y
  %h = lshr i32 %s, 1
  %r = trunc i32 %h to i8
  ret i8 %r
}",
    );
    assert!(seen.iter().any(|name| name == "shr"), "{seen:?}");
}

#[test]
fn a_target_without_the_average_keeps_the_add_and_the_shift_of_a_nuw_sum() {
    let seen = names(
        "define i32 @f(i32 %a, i32 %b) {
  %s = add nuw i32 %a, %b
  %h = lshr i32 %s, 1
  ret i32 %h
}",
    );
    assert!(seen.iter().any(|name| name == "shr"), "{seen:?}");
}

/// The average of two registers through a sum twice as wide was an `add`, an
/// `adc` and a double shift: the node was formed only where the target has it.
/// The pin's clang (i386, -O2) emits `and`, `xor`, a shift and `add` to round
/// down, `or`, `xor`, a shift and `sub` to round up. The unsigned one rounded
/// down keeps its sum (DEVIATE AVG-SUM): with the pin's form it grew from 18 to
/// 20 bytes.
#[test]
fn an_average_of_two_registers_needs_a_wider_sum_only_for_its_carry() {
    for (extend, up, want) in [
        ("zext", false, ["add", "adc", "shld", "mov"]),
        ("sext", false, ["and", "xor", "sar", "add"]),
        ("zext", true, ["or", "xor", "shr", "sub"]),
    ] {
        let sum = if up { "%t = add i64 %x, %y\n  %s = add i64 %t, 1" } else { "%s = add i64 %x, %y" };
        let seen = names(&format!(
            "define i32 @f(i32 %a, i32 %b) {{
  %x = {extend} i32 %a to i64
  %y = {extend} i32 %b to i64
  {sum}
  %h = lshr i64 %s, 1
  %r = trunc i64 %h to i32
  ret i32 %r
}}"
        ));
        for name in want {
            assert!(seen.iter().any(|seen| seen == name), "{extend} {up}: no {name} in {seen:?}");
        }
        assert_eq!(seen.iter().any(|name| name == "adc"), want.contains(&"adc"), "{extend} {up}: {seen:?}");
    }
}

/// `APIntOps::avgFloorS` and its three siblings over every pair of 4-bit
/// values, against the exact sum.
#[test]
fn an_average_of_constants_is_the_halved_exact_sum() {
    let mut dag = SelectionDAG::new(super::dag::DagConfig::default());
    let signed = |bits: u128| if bits >= 8 { bits as i32 - 16 } else { bits as i32 };
    for (a, b) in (0..16u128).flat_map(|a| (0..16u128).map(move |b| (a, b))) {
        let (x, y) = (dag.get_constant(a, EVT::integer(4)), dag.get_constant(b, EVT::integer(4)));
        for (op, sum) in [
            (ISD::AvgFloorS, signed(a) + signed(b)),
            (ISD::AvgCeilS, signed(a) + signed(b) + 1),
            (ISD::AvgFloorU, (a + b) as i32),
            (ISD::AvgCeilU, (a + b) as i32 + 1),
        ] {
            let average = dag.get_node(op, EVT::integer(4), &[x, y]);
            assert_eq!(dag.constant(average), Some((sum >> 1) as u128 & 15), "{op:?} {a} {b}");
        }
    }
}

/// The wider-type fallback asked for the sum's `nuw` or `nsw` flag, which a
/// sum the known bits prove does not wrap need not carry.
#[test]
fn known_bits_prove_a_sum_does_not_wrap() {
    let mut dag = SelectionDAG::new(super::dag::DagConfig::default());
    let mut value = |extend, from| {
        let narrow = dag.get_register(EVT::integer(from), 100 + from);
        dag.get_node(extend, EVT::I32, &[narrow])
    };
    let (byte, word) = (value(ISD::ZeroExtend, 8), value(ISD::ZeroExtend, 16));
    let (short, any): (SDValue, SDValue) = (value(ISD::SignExtend, 16), value(ISD::AnyExtend, 16));
    assert!(will_not_overflow_add(&dag, false, byte, word));
    assert!(will_not_overflow_add(&dag, true, byte, short));
    assert!(!will_not_overflow_add(&dag, false, byte, short));
    assert!(!will_not_overflow_add(&dag, true, byte, any));
}
