use llrm_mir::datalayout::DataLayout;
use llrm_mir::module::InstId;
use llrm_mir::opcode::Opcode;

use crate::combine::{Combiner, Visit, combine_with};
use crate::testing::{parsed, printed};

/// `visit` that does only `visitICmpInst`.
fn visit(
    c: &mut Combiner,
    inst: InstId,
) -> Visit {
    if matches!(c.function.instruction(inst).opcode, Opcode::ICmp(_)) {
        crate::combine_compares::visit_icmp(c, inst)
    } else {
        Visit::None
    }
}

fn run(text: &str) -> String {
    let mut module = parsed(text);
    let globals = module.globals.clone();
    let metadata = module.metadata.clone();
    let (context, function) = module.function_mut("f").expect("@f");
    combine_with(context, &globals, &metadata, &DataLayout::default(), function, visit);
    printed(&module)
}

/// `x + select(ult(x + A, n), A, B)` tested `ult n`, `i<w>`, with `lo` the
/// select's range start and `start` the tested interval's: `A = -lo`,
/// `B = -start`. `last` is the compare of the final test.
fn shape(
    w: u32,
    lo: i64,
    start: i64,
    n: u64,
    last: &str,
) -> String {
    format!(
        "define i1 @f(i{w} %x) {{\nb0:\n  %t = add i{w} %x, {a}\n  %c = icmp ult i{w} %t, {n}\n  %s = select i1 %c, i{w} {a}, i{w} {b}\n  %y = add i{w} %s, %x\n  %r = icmp {last} i{w} %y, {n}\n  ret i1 %r\n}}\n",
        a = signed(-lo, w),
        b = signed(-start, w),
    )
}

/// `v` as a `w`-bit two's-complement literal.
fn signed(
    v: i64,
    w: u32,
) -> i64 {
    let shift = 64 - w;
    (v << shift) >> shift
}

/// Fires: the select goes and the value is masked (`and`, bit clear) or
/// or-ed (`or`, bit set), then offset by `-start`. Without the fold the
/// select stayed: one `csel` and an extra compare in every `is_letter` loop.
fn fires(
    text: &str,
    mask_op: &str,
) {
    let out = run(text);
    assert!(!out.contains("select"), "{out}");
    assert!(out.contains(mask_op), "{out}");
}

fn keeps(text: &str) {
    let out = run(text);
    assert!(out.contains("select"), "{out}");
}

#[test]
fn upcase_range_test_masks_the_case_bit() {
    fires(&shape(8, 97, 65, 26, "ult"), "and i8 %x, -33");
}

#[test]
fn downcase_range_test_sets_the_case_bit() {
    fires(&shape(8, 65, 97, 26, "ult"), "or i8 %x, 32");
}

#[test]
fn a_non_letter_range_with_a_power_of_two_step_masks() {
    // digits 0..10, step 16: bit 4 clear throughout [0, 10).
    fires(&shape(8, 16, 0, 10, "ult"), "and i8 %x,");
}

#[test]
fn a_step_of_64_masks() {
    fires(&shape(8, 65, 1, 30, "ult"), "and i8 %x, -65");
}

#[test]
fn a_sixteen_bit_range_masks() {
    fires(&shape(16, 1032, 1024, 5, "ult"), "and i16 %x, -9");
}

#[test]
fn a_sixteen_bit_range_with_the_bit_set_ors() {
    fires(&shape(16, 0x1000, 0x1100, 20, "ult"), "or i16 %x, 256");
}

#[test]
fn a_step_that_is_not_one_bit_keeps_the_select() {
    keeps(&shape(8, 98, 65, 26, "ult"));
    keeps(&shape(8, 68, 65, 26, "ult"));
}

#[test]
fn an_interval_that_crosses_the_bit_keeps_the_select() {
    // [75, 101) holds 96..100, bit 5 set.
    keeps(&shape(8, 107, 75, 26, "ult"));
}

#[test]
fn a_range_that_is_too_long_keeps_the_select() {
    keeps(&shape(8, 97, 65, 40, "ult"));
}

#[test]
fn a_range_that_wraps_keeps_the_select() {
    keeps(&shape(8, 8, 200, 30, "ult"));
}

#[test]
fn an_interval_with_the_bit_set_does_not_take_the_clearing_mask() {
    keeps(&shape(8, 129, 97, 26, "ult"));
}

#[test]
fn a_signed_final_compare_keeps_the_select() {
    keeps(&shape(8, 97, 65, 26, "slt"));
}

#[test]
fn a_select_with_a_second_user_keeps_the_select() {
    let text = "define i8 @f(i8 %x) {\nb0:\n  %t = add i8 %x, -97\n  %c = icmp ult i8 %t, 26\n  %s = select i1 %c, i8 -97, i8 -65\n  %y = add i8 %s, %x\n  %r = icmp ult i8 %y, 26\n  %z = zext i1 %r to i8\n  %o = add i8 %z, %s\n  ret i8 %o\n}\n";
    keeps(text);
}

#[test]
fn a_vector_keeps_the_select() {
    let text = "define <2 x i1> @f(<2 x i8> %x) {\nb0:\n  %t = add <2 x i8> %x, <i8 -97, i8 -97>\n  %c = icmp ult <2 x i8> %t, <i8 26, i8 26>\n  %s = select <2 x i1> %c, <2 x i8> <i8 -97, i8 -97>, <2 x i8> <i8 -65, i8 -65>\n  %y = add <2 x i8> %s, %x\n  %r = icmp ult <2 x i8> %y, <i8 26, i8 26>\n  ret <2 x i1> %r\n}\n";
    keeps(text);
}

/// The guard is exact: over every `x`, the masked test of a firing shape
/// equals the original, and a shape the guard refuses differs somewhere.
#[test]
fn the_guard_matches_an_exhaustive_check_over_i8() {
    let eval = |lo: i64, start: i64, n: u64, x: u64| {
        let m = 0xffu64;
        let t = (x as i64 - lo) as u64 & m;
        let y = (x as i64 + if t < n { -lo } else { -start }) as u64 & m;
        y < n
    };
    // (lo, start, n, mask kind, step): the cases above that fire.
    for (lo, start, n, clear, k) in
        [(97i64, 65i64, 26u64, true, 32u64), (65, 97, 26, false, 32), (16, 0, 10, true, 16), (65, 1, 30, true, 64)]
    {
        for x in 0..256u64 {
            let masked = if clear { x & !k & 0xff } else { x | k };
            let want = (masked as i64 - start) as u64 & 0xff;
            assert_eq!(eval(lo, start, n, x), want < n, "lo {lo} start {start} x {x}");
        }
    }
    // A refused shape (interval crosses the bit) differs somewhere.
    assert!((0..256u64).any(|x| {
        let want = ((x & !32u64 & 0xff) as i64 - 75) as u64 & 0xff;
        eval(107, 75, 26, x) != (want < 26)
    }));
}
