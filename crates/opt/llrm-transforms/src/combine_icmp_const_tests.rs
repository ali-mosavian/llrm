use llrm_mir::datalayout::DataLayout;
use llrm_mir::module::InstId;
use llrm_mir::opcode::Opcode;

use crate::combine::{Combiner, Visit, combine_with};
use crate::combine_compares::visit_icmp;
use crate::testing::{parsed, printed};

/// `visitICmpInst` alone, through the driver.
fn visit(
    c: &mut Combiner,
    inst: InstId,
) -> Visit {
    if matches!(c.function.instruction(inst).opcode, Opcode::ICmp(_)) { visit_icmp(c, inst) } else { Visit::None }
}

/// `@f(params)` returning i1 after `visitICmpInst` alone must have each of
/// `wanted`: the shape pinned `opt -passes=instcombine` gives.
fn check(
    params: &str,
    body: &str,
    wanted: &[&str],
) {
    let mut module = parsed(&format!("define i1 @f({params}) {{\nb0:\n{body}  ret i1 %r\n}}\n"));
    let globals = module.globals.clone();
    let metadata = module.metadata.clone();
    let (context, function) = module.function_mut("f").expect("@f");
    combine_with(context, &globals, &metadata, &DataLayout::default(), function, visit);
    let out = printed(&module);
    for one in wanted {
        assert!(out.contains(one), "`{one}` missing\n{out}");
    }
    assert!(!out.contains(" and ") || wanted.iter().any(|w| w.contains("and")), "an `and` is left\n{out}");
}

/// stft: `(a | b) & signbit != 0` stayed a mask and a compare, where the pin
/// has `(a | b) < 0`.
#[test]
fn a_sign_mask_test_is_a_compare_with_zero() {
    check("i16 %x", "  %m = and i16 %x, -32768\n  %r = icmp ne i16 %m, 0\n", &["icmp slt i16 %x, 0"]);
    check("i16 %x", "  %m = and i16 %x, -32768\n  %r = icmp eq i16 %m, 0\n", &["icmp sgt i16 %x, -1"]);
}

#[test]
fn a_high_mask_equal_to_zero_is_an_unsigned_bound() {
    check("i16 %x", "  %m = and i16 %x, -16\n  %r = icmp eq i16 %m, 0\n", &["icmp ult i16 %x, 16"]);
}

#[test]
fn the_low_bit_not_zero_is_a_truncate() {
    check("i16 %x", "  %m = and i16 %x, 1\n  %r = icmp ne i16 %m, 0\n", &["trunc i16 %x to i1"]);
}

#[test]
fn x_minus_one_and_not_x_negative_is_x_zero() {
    check(
        "i16 %x",
        "  %a = add i16 %x, -1\n  %n = xor i16 %x, -1\n  %m = and i16 %a, %n\n  %r = icmp slt i16 %m, 0\n",
        &["icmp eq i16 %x, 0"],
    );
}

#[test]
fn x_and_negated_x_equal_to_zero_is_x_zero() {
    check("i16 %x", "  %n = sub i16 0, %x\n  %m = and i16 %x, %n\n  %r = icmp eq i16 %m, 0\n", &["icmp eq i16 %x, 0"]);
}

#[test]
fn a_masked_shift_compare_moves_the_shift_into_the_constants() {
    check(
        "i16 %x",
        "  %s = lshr i16 %x, 3\n  %m = and i16 %s, 5\n  %r = icmp ne i16 %m, 1\n",
        &["and i16 %x, 40", ", 8"],
    );
}

#[test]
fn a_masked_shift_left_compare_moves_the_shift_into_the_constants() {
    check(
        "i16 %x",
        "  %s = shl i16 %x, 3\n  %m = and i16 %s, 40\n  %r = icmp eq i16 %m, 0\n",
        &["and i16 %x, 5", "icmp eq i16 %"],
    );
}

#[test]
fn an_and_with_a_shifted_all_ones_is_a_shift_of_the_other_operand() {
    check(
        "i16 %x, i16 %y",
        "  %s = shl i16 -1, %x\n  %m = and i16 %s, %y\n  %r = icmp eq i16 %m, 0\n",
        &["lshr i16 %y, %x", "icmp eq i16 %"],
    );
}

#[test]
fn a_negated_power_of_two_mask_equal_to_itself_is_an_unsigned_bound() {
    check("i16 %x", "  %m = and i16 %x, -8\n  %r = icmp eq i16 %m, -8\n", &["icmp ugt i16 %x, -9"]);
}

/// stft_single/stft_fixed: two sign tests ORed stayed a masked test of the
/// OR; through the whole driver it is `(a | b) < 0`.
#[test]
fn two_sign_tests_ored_are_one_sign_test_of_the_or() {
    let mut module = parsed(
        "define i1 @f(i16 %a, i16 %b) {\nb0:\n  %x = icmp slt i16 %a, 0\n  %y = icmp slt i16 %b, 0\n  %r = or i1 %x, %y\n  ret i1 %r\n}\n",
    );
    let globals = module.globals.clone();
    let metadata = module.metadata.clone();
    let mut declared = llrm_mir::passes::Declared::of(&module);
    let (context, function) = module.function_mut("f").expect("@f");
    crate::combine::combine(
        context,
        &globals,
        &Default::default(),
        &metadata,
        &DataLayout::default(),
        function,
        &mut declared,
    );
    declared.place(&mut module).expect("placed");
    let out = printed(&module);
    assert!(out.contains("or i16 %a, %b") && out.contains("icmp slt i16 %"), "{out}");
    assert!(!out.contains(" and "), "{out}");
}

/// x_cordic -O3 (+200 clocks): `z = i * 300 - 30000; if (z >= 0)` stayed an
/// `add nsw` and a compare with -1 once InstCombine ran after IndVarSimplify
/// had given the add its `nsw`; LSR then rebased the test on a 51472 offset.
/// The pin's `foldICmpAddConstant` makes it one compare of the multiply.
#[test]
fn a_compare_of_a_no_signed_wrap_add_is_a_compare_of_its_operand() {
    check("i32 %x", "  %a = add nsw i32 %x, -30000\n  %r = icmp sgt i32 %a, -1\n", &["icmp sgt i32 %x, 29999"]);
}

#[test]
fn a_compare_of_a_no_unsigned_wrap_add_is_a_compare_of_its_operand() {
    check("i16 %x", "  %a = add nuw i16 %x, 5\n  %r = icmp ult i16 %a, 100\n", &["icmp ult i16 %x, 95"]);
}

#[test]
fn an_unsigned_range_test_of_an_add_is_one_compare_of_a_shifted_operand() {
    check(
        "i16 %x",
        "  %a = add i16 %x, -10\n  %r = icmp ugt i16 %a, 20\n",
        &["add i16 %x, -31", "icmp ult i16", ", -21"],
    );
}

#[test]
fn a_compare_with_the_offset_that_makes_it_the_opposite_sign_loses_the_add() {
    check("i16 %x", "  %a = add i16 %x, 7\n  %r = icmp slt i16 %a, 7\n", &["icmp ugt i16 %x, 32760"]);
    check("i16 %x", "  %a = add i16 %x, 8\n  %r = icmp sgt i16 %a, 7\n", &["icmp ult i16 %x, 32760"]);
    check("i16 %x", "  %a = add i16 %x, 5\n  %r = icmp ugt i16 %a, 32772\n", &["icmp slt i16 %x, -5"]);
}

/// Nothing in the fold applies: the add stays.
#[test]
fn a_compare_an_offset_cannot_absorb_keeps_its_add() {
    check("i16 %x", "  %a = add i16 %x, 16\n  %r = icmp ult i16 %a, 32\n", &["add i16 %x, 16", "icmp ult i16 %a, 32"]);
}

/// `check` over `@f(i32 %x)` on a 32-bit layout, whose i32 is legal.
fn on_i386(
    body: &str,
    wanted: &[&str],
) {
    let text =
        format!("target datalayout = \"e-p:32:32-n8:16:32\"\n\ndefine i1 @f(i32 %x) {{\nb0:\n{body}  ret i1 %r\n}}\n");
    let mut module = parsed(&text);
    let globals = module.globals.clone();
    let metadata = module.metadata.clone();
    let layout = DataLayout::parse("e-p:32:32-n8:16:32").expect("a layout");
    let (context, function) = module.function_mut("f").expect("@f");
    combine_with(context, &globals, &metadata, &layout, function, visit);
    let out = printed(&module);
    for one in wanted {
        assert!(out.contains(one), "`{one}` missing\n{out}");
    }
}

/// `foldICmpShrConstConst`: a constant shifted right by a variable amount and
/// compared for equality was left as a shift and a compare; the pin tests the
/// amount directly (`(lshr 40, %x) == 5` is `%x == 3`).
#[test]
fn an_equality_of_a_constant_shifted_by_a_variable_tests_the_amount() {
    let eq = |op: &str, pred: &str, shifted: i32, c: i32| {
        format!("  %s = {op} i32 {shifted}, %x\n  %r = icmp {pred} i32 %s, {c}\n")
    };
    on_i386(&eq("lshr", "eq", 40, 5), &["icmp eq i32 %x, 3"]);
    on_i386(&eq("lshr", "ne", 40, 5), &["icmp ne i32 %x, 3"]);
    // Zero: the amount must shift out the highest set bit (log2 40 = 5).
    on_i386(&eq("lshr", "eq", 40, 0), &["icmp ugt i32 %x, 5"]);
    on_i386(&eq("lshr", "ne", 40, 0), &["icmp ult i32 %x, 6"]);
    on_i386(&eq("lshr", "eq", 40, 40), &["icmp eq i32 %x, 0"]);
    // 40 >> 3 = 5, never 7.
    on_i386(&eq("lshr", "eq", 40, 7), &["ret i1 false"]);
    on_i386(&eq("lshr", "ne", 40, 7), &["ret i1 true"]);
    // Several solutions when comparing against -1: any amount of 4 or more.
    on_i386(&eq("ashr", "eq", -16, -1), &["icmp ugt i32 %x, 3"]);
    on_i386(&eq("ashr", "eq", -16, -4), &["icmp eq i32 %x, 2"]);
}

/// shellsort's gap-32 copy kept `icmp ult (trunc nuw i32 %x to i16), 32`: the
/// compare stayed narrow, SCEV found no exit count and the one-trip inner loop
/// stayed (3 blocks the pin deletes). `foldICmpTruncConstant`'s nuw/nsw arm was
/// not translated.
#[test]
fn a_compare_of_a_nuw_or_nsw_trunc_with_a_constant_is_the_wide_compare() {
    on_i386("  %t = trunc nuw i32 %x to i16\n  %r = icmp ult i16 %t, 32\n", &["icmp ult i32 %x, 32"]);
    // nsw: the constant is sign-extended, for any predicate.
    on_i386("  %t = trunc nsw i32 %x to i16\n  %r = icmp slt i16 %t, -5\n", &["icmp slt i32 %x, -5"]);
    // nuw alone cannot widen a signed compare.
    on_i386("  %t = trunc nuw i32 %x to i16\n  %r = icmp slt i16 %t, 32\n", &["icmp slt i16 %t, 32"]);
}

/// volatile_bitfield: `icmp ugt (lshr i32 %x, 18), 300` stayed a shift and a
/// compare (+33 B at m16 -Os); the pin compares `%x` with `((300 + 1) << 18) -
/// 1`. `foldICmpShrConstant` was not translated.
#[test]
fn a_compare_of_a_shift_right_with_a_constant_is_the_compare_of_the_value() {
    let shr = |op: &str, pred: &str, amount: u32, c: i32| {
        format!("  %s = {op} i32 %x, {amount}\n  %r = icmp {pred} i32 %s, {c}\n")
    };
    on_i386(&shr("lshr", "ugt", 18, 300), &["icmp ugt i32 %x, 78905343"]);
    on_i386(&shr("lshr", "ult", 3, 100), &["icmp ult i32 %x, 800"]);
    on_i386(&shr("ashr", "slt", 3, 5), &["icmp slt i32 %x, 40"]);
    on_i386(&shr("ashr", "ugt", 3, 5), &["icmp ugt i32 %x, 47"]);
    on_i386(&shr("ashr", "sgt", 3, 5), &["icmp sgt i32 %x, 47"]);
    // Equality: the shift becomes a mask of the high bits.
    on_i386(&shr("lshr", "eq", 3, 5), &["and i32 %x, -8", "icmp eq i32 %0, 40"]);
}
/// A zero-extended offset compare is made in the narrow type (`opt`: `add i32
/// %n, -1` then `icmp ult`); the wide add and zext stayed.
#[test]
fn an_offset_compare_of_a_zero_extension_is_made_in_the_narrow_type() {
    let out = run_visit_icmp(
        "define i1 @f(i32 %n) {
b0:
  %w = zext i32 %n to i64
  %a = add i64 %w, -1
  %c = icmp ult i64 %a, 7
  ret i1 %c
}
",
    );
    assert!(out.contains("add i32 %n, -1") && !out.contains("i64"), "{out}");
}

/// A range check on `hi + ~lo` is a compare of `lo - hi` (wasm32 recchop:
/// +11 instructions, +414 executed); `opt` drops the `xor` and the `add`.
#[test]
fn a_range_check_on_a_sum_with_a_complement_is_a_compare_of_the_difference() {
    let out = run_visit_icmp(
        "define i1 @f(i32 %lo, i32 %hi) {
b0:
  %n = xor i32 %lo, -1
  %b = add i32 %hi, %n
  %g = icmp ult i32 %b, 3
  ret i1 %g
}
",
    );
    assert!(out.contains("sub i32 %lo, %hi") && out.contains(", -4") && !out.contains("xor"), "{out}");
}

fn run_visit_icmp(text: &str) -> String {
    let mut module = parsed(text);
    let globals = module.globals.clone();
    let metadata = module.metadata.clone();
    let (context, function) = module.function_mut("f").expect("@f");
    combine_with(context, &globals, &metadata, &DataLayout::default(), function, visit);
    printed(&module)
}

/// `__cmpdf2` at m32: the NaN test `(x << 1) u> C` stayed a shift and a 64-bit
/// compare against a constant that needs two registers; the pin compares the
/// low 63 bits.
#[test]
fn a_shifted_compare_is_a_narrower_compare_of_a_trunc() {
    check(
        "i64 %x",
        "  %s = shl i64 %x, 1\n  %r = icmp ugt i64 %s, -9007199254740992\n",
        &["trunc i64 %x to i63", "icmp ugt i63", "-4503599627370496"],
    );
    check(
        "i64 %x",
        "  %s = shl i64 %x, 32\n  %r = icmp ult i64 %s, 8589934593\n",
        &["trunc i64 %x to i32", "icmp ult i32", ", 3"],
    );
}

#[test]
fn a_shifted_equality_is_a_mask_and_a_sign_test_a_bit() {
    check(
        "i32 %x",
        "  %s = shl i32 %x, 4\n  %r = icmp eq i32 %s, 48\n",
        &["and i32 %x, 268435455", "icmp eq i32", ", 3"],
    );
    check("i32 %x", "  %s = shl i32 %x, 4\n  %r = icmp slt i32 %s, 0\n", &["and i32 %x, 134217728", "icmp ne i32"]);
}

#[test]
fn a_power_of_two_shifted_left_is_a_compare_of_the_amount() {
    check("i32 %y", "  %s = shl nuw i32 1, %y\n  %r = icmp ult i32 %s, 30\n", &["icmp ult i32 %y, 5"]);
}

/// wasm idioms.c -O2: `clear_rows(n / 10)`'s guard `n / 10 > 0` stayed a
/// divide and a compare, where the pin has `n > 9` (and then a table range
/// test).
#[test]
fn a_signed_divide_compared_with_zero_is_a_compare_of_the_dividend() {
    check("i16 %x", "  %d = sdiv i16 %x, 10\n  %r = icmp sgt i16 %d, 0\n", &["icmp sgt i16 %x, 9"]);
    check("i16 %x", "  %d = sdiv i16 %x, -5\n  %r = icmp slt i16 %d, 3\n", &["icmp sgt i16 %x, -15"]);
    check("i16 %x", "  %d = sdiv i16 %x, 5\n  %r = icmp slt i16 %d, -3\n", &["icmp slt i16 %x, -19"]);
}

/// The pin prints `add X, -30` and `ult X-20, -5`: later folds of the new
/// `sub` and compare canonicalize them; this runs `visitICmpInst` once.
#[test]
fn a_divide_equal_to_a_constant_is_a_range_test() {
    check(
        "i16 %x",
        "  %d = sdiv i16 %x, 10\n  %r = icmp eq i16 %d, 3\n",
        &["sub i16 %x, 30", "icmp ult i16", ", 10\n"],
    );
    check("i16 %x", "  %d = udiv i16 %x, 5\n  %r = icmp ne i16 %d, 3\n", &["sub i16 %x, 15", "icmp ugt i16", ", 4\n"]);
    check("i16 %x", "  %d = sdiv i16 %x, -5\n  %r = icmp eq i16 %d, 0\n", &["sub i16 %x, -4", "icmp ult i16", ", 9\n"]);
}

#[test]
fn an_exact_divide_equal_to_a_constant_is_one_value() {
    check("i16 %x", "  %d = sdiv exact i16 %x, 10\n  %r = icmp eq i16 %d, 3\n", &["icmp eq i16 %x, 30"]);
}

#[test]
fn an_unsigned_quotient_above_half_is_the_dividend_and_a_one_divisor() {
    check(
        "i16 %x, i16 %y",
        "  %d = udiv i16 %x, %y\n  %r = icmp eq i16 %d, -1\n",
        &["icmp eq i16 %x, -1", "icmp eq i16 %y, 1", "and i1"],
    );
}

#[test]
fn a_quotient_above_the_largest_is_false_and_the_edge_is_one_value() {
    check("i16 %x", "  %d = udiv i16 %x, 5\n  %r = icmp ugt i16 %d, 13107\n", &["ret i1 false"]);
    check("i16 %x", "  %d = udiv i16 %x, 5\n  %r = icmp ugt i16 %d, 13106\n", &["icmp eq i16 %x, -1"]);
}

/// The divisor is `INT_MIN`: `-INT_MIN` is `INT_MIN`, so the high bound
/// overflows and the quotient is zero for every dividend but `INT_MIN`.
#[test]
fn a_divide_by_int_min_compared_with_zero_is_one_edge_of_the_dividend() {
    check("i16 %x", "  %d = sdiv i16 %x, -32768\n  %r = icmp eq i16 %d, 0\n", &["icmp ne i16 %x, -32768"]);
    check("i16 %x", "  %d = sdiv i16 %x, -32768\n  %r = icmp sgt i16 %d, 0\n", &["icmp eq i16 %x, -32768"]);
}

/// `foldICmpBinOpEqualityWithConstant`'s add arm: `(add A, (sub 0, B)) != 0`
/// is `A != B` whatever uses the add has (`dyn_castNegVal`); without the arm
/// only a one-use add was rewritten, so this one kept the add and the compare.
#[test]
fn an_add_of_a_negated_operand_compared_with_zero_is_a_compare_of_the_operands() {
    check(
        "i8 %a, i8 %b, ptr %p",
        "  %n = sub i8 0, %b\n  %s = add i8 %a, %n\n  store i8 %s, ptr %p\n  %r = icmp ne i8 %s, 0\n",
        &["icmp ne i8 %a, %b"],
    );
    check(
        "i8 %a, i8 %b, ptr %p",
        "  %n = sub i8 0, %a\n  %s = add i8 %n, %b\n  store i8 %s, ptr %p\n  %r = icmp eq i8 %s, 0\n",
        &["icmp eq i8 %a, %b"],
    );
}

/// A fold of a vector compare answers with `<N x i1>`: `icmp ne (lshr %x, 1),
/// 0` of `<4 x i32>` became an `icmp uge` of type `i1`, the `sext` of it read a
/// scalar, and the function stored all zeros (v4i32 and v2i64, -O1 and up).
/// `printed` verifies, so a wrong type fails there.
#[test]
fn a_fold_of_a_vector_compare_answers_with_a_vector_of_bool() {
    let ones = "<i32 1, i32 1, i32 1, i32 1>";
    let folded = |body: &str, wanted: &str| {
        let mut module = parsed(&format!("define <4 x i32> @f(<4 x i32> %x) {{\nb0:\n{body}  ret <4 x i32> %e\n}}\n"));
        let globals = module.globals.clone();
        let metadata = module.metadata.clone();
        let (context, function) = module.function_mut("f").expect("@f");
        combine_with(context, &globals, &metadata, &DataLayout::default(), function, visit);
        let out = printed(&module);
        assert!(out.contains(wanted), "`{wanted}` missing\n{out}");
    };
    let sext = "  %e = sext <4 x i1> %r to <4 x i32>\n";
    // `foldICmpShrConstant`: a new compare.
    folded(
        &format!("  %s = lshr <4 x i32> %x, {ones}\n  %r = icmp ne <4 x i32> %s, zeroinitializer\n{sext}"),
        "icmp uge <4 x i32> %x",
    );
    // `foldICmpShrConstConst`: the answer is a constant.
    folded(
        &format!(
            "  %s = lshr <4 x i32> <i32 8, i32 8, i32 8, i32 8>, %x\n  %r = icmp eq <4 x i32> %s, <i32 3, i32 3, i32 3, i32 3>\n{sext}"
        ),
        "sext <4 x i1> zeroinitializer",
    );
}
