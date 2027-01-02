//! Every exchanged operation against its own arithmetic, on all of `i8`, and
//! the pass against the pin (`opt -mtriple=aarch64 -passes=slp-vectorizer`).

use llrm_mir::module::{Function, GlobalKind, Module};

use super::*;
use crate::testing::parsed;

const WIDTH: u32 = 8;

fn body(module: &Module) -> &Function {
    let function = module
        .globals
        .iter()
        .find_map(
            |global| match &global.kind {
                GlobalKind::Function(function) if !function.layout().is_empty() => Some(function),
                _ => None,
            },
        );
    function.expect("a body")
}

/// `x op y`, none where it is poison under `flags`.
fn value(
    op: BinaryOp,
    x: u8,
    y: u8,
    flags: Flags,
) -> Option<u8> {
    let (wide_x, wide_y) = (i32::from(x), i32::from(y));
    let (signed_x, signed_y) = (i32::from(x as i8), i32::from(y as i8));
    let (unsigned, signed) = match op {
        BinaryOp::Add => (wide_x + wide_y, signed_x + signed_y),
        BinaryOp::Sub => (wide_x - wide_y, signed_x - signed_y),
        BinaryOp::Mul => (wide_x * wide_y, signed_x * signed_y),
        BinaryOp::Shl if y < 8 => (wide_x << y, signed_x << y),
        BinaryOp::AShr if y < 8 => return Some((x as i8 >> y) as u8),
        BinaryOp::And => return Some(x & y),
        BinaryOp::Or => return Some(x | y),
        BinaryOp::Xor => return Some(x ^ y),
        _ => return None,
    };
    let wraps = (flags.contains(Flags::NUW) && u8::try_from(unsigned).is_err())
        || (flags.contains(Flags::NSW) && i8::try_from(signed).is_err());
    (!wraps).then_some(unsigned as u8)
}

/// `[x * 3, y << 2]` stayed two scalars. Each form `forms_of` allows gives the
/// number the operation gave, under every flag `converted_flags` leaves it.
#[test]
fn an_operation_written_as_another_gives_the_same_number_and_keeps_only_true_flags() {
    let mut exchanged = 0;
    for (name, flags) in [
        ("add", "nuw nsw"),
        ("sub", "nuw nsw"),
        ("mul", "nuw nsw"),
        ("shl", "nuw nsw"),
        ("ashr", ""),
        ("and", ""),
        ("or", ""),
        ("xor", ""),
    ] {
        let lanes: String = (0..256).map(|c| format!("  %r{c} = {name} {flags} i8 %x, {c}\n")).collect();
        let module = parsed(&format!("define void @f(i8 %x) {{\n{lanes}  ret void\n}}\n"));
        let (context, function) = (&module.context, body(&module));
        let entry = function.layout()[0];
        for inst in function.iter_block(entry) {
            let Some(from) = binary_of(function, inst) else { continue };
            let instruction = function.instruction(inst);
            let own = integer_of(context, instruction.operands[1]).expect("a constant").bits as u8;
            let forms = forms_of(context, function, inst, from, form_of(from).expect("an exchanged operation"));
            for (to, _) in EXCHANGED.iter().filter(|(to, form)| forms & form != 0 && *to != from) {
                exchanged += 1;
                let [left, right] = converted(context, function, inst, *to);
                assert_eq!(left, instruction.operands[0]);
                let kept = converted_flags(context, function, inst, *to);
                for x in 0..=255 {
                    let Some(was) = value(from, x, own, instruction.flags) else { continue };
                    let other = integer_of(context, right).map_or(x, |one| one.bits as u8);
                    assert_eq!(value(*to, x, other, kept), Some(was), "{x} {from:?} {own} as {to:?} {other} {kept:?}");
                }
            }
        }
    }
    assert!(exchanged > 500, "premise: {exchanged} operations were exchanged");
}

/// `x == 0` and `x <u 4` stayed two scalar compares: the first is `x <u 1`.
/// Every form of a compare with a constant holds for the same numbers.
#[test]
fn a_compare_written_with_another_predicate_holds_for_the_same_numbers() {
    let mut exchanged = 0;
    for predicate in PREDICATES {
        for bits in 0..256 {
            for (other, number) in compare_forms(predicate, Integer { bits, width: WIDTH }) {
                exchanged += usize::from(other != predicate);
                for x in 0..256 {
                    assert_eq!(
                        predicate.holds(x, bits, WIDTH),
                        other.holds(x, number, WIDTH),
                        "{x} {predicate:?} {bits} as {other:?} {number}"
                    );
                }
            }
        }
    }
    // Each equality with an end of either range is two orders, each such
    // order the equality and the other one.
    assert_eq!(exchanged, 48, "the compares of the four ends");
}

/// The pin's vector operation of each function of `interchangeable.ll`; every
/// one but the swapped compare was four scalar operations.
#[test]
fn lanes_that_can_be_one_operation_are_the_pins_one_vector_operation() {
    let mut module = parsed(include_str!("../tests/slp/interchangeable.ll"));
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(crate::slpvectorize::SlpVectorize);
    let machine = llrm_arm64::machine::Arm64Machine { platform: llrm_arm64::machine::Platform::Linux };
    manager.run_module(&mut module, std::rc::Rc::new(machine)).unwrap();
    let text = crate::testing::printed(&module);
    let found: Vec<&str> = text
        .lines()
        .filter(|line| {
            line.contains(" x ")
                && !["load", "store", "select", "shuffle", "insert"].iter().any(|one| line.contains(one))
        })
        .map(|line| line.split_once(" = ").expect("a value").1)
        .map(|line| line.split_once("> %").map_or(line, |(operation, _)| operation))
        .collect();
    assert_eq!(
        found,
        [
            "mul nsw <4 x i32",
            "add nsw <4 x i32",
            "add nsw <4 x i32",
            "and <4 x i32",
            "fadd <4 x float",
            "icmp ult <4 x i32",
            "icmp slt <4 x i32"
        ],
        "{text}"
    );
    for constants in [
        "<i32 3, i32 5, i32 4, i32 7>",
        "<i32 3, i32 -5, i32 9, i32 7>",
        "<i32 12, i32 -1, i32 15, i32 6>",
        "<float 3.000000e+00, float -5.000000e+00, float 9.000000e+00, float 7.000000e+00>",
        "<i32 4, i32 1, i32 9, i32 6>",
    ] {
        assert!(text.contains(constants), "{constants}\n{text}");
    }
    assert!(!text.contains(" store i32") && !text.contains(" store float"), "{text}");
}
