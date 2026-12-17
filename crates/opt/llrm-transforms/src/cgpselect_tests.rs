use llrm_mir::datalayout::DataLayout;
use llrm_mir::opcode::BinaryOp;

use super::casts_branched;
use crate::testing::{parsed, printed};

/// The clamp of x_ldcmp: `(long)(x < -3 ? -3 : x > 4 ? 4 : x)`.
const CLAMP: &str = "define i32 @f(double %x) {
b0:
  %lo = fcmp olt double %x, -3.0
  %hi = fcmp ogt double %x, 4.0
  %up = select i1 %hi, double 4.0, double %x
  %s = select i1 %lo, double -3.0, double %up
  %r = fptosi double %s to i32
  ret i32 %r
}
";

fn after(
    text: &str,
    conversion: i64,
    branch: i64,
) -> (bool, String) {
    after_priced(text, conversion, 0, branch)
}

fn after_priced(
    text: &str,
    conversion: i64,
    compare: i64,
    branch: i64,
) -> (bool, String) {
    let mut module = parsed(text);
    let layout = DataLayout::default();
    let llrm_mir::module::Module { context, globals, .. } = &mut module;
    let llrm_mir::module::GlobalKind::Function(function) = &mut globals[0].kind else { panic!("a function") };
    let changed = casts_branched(context, &layout, function, conversion, compare, branch);
    (changed, printed(&module))
}

/// Both constants are converted here and the conversion of `%x` is made once,
/// where neither constant is taken (x_ldcmp -O2: 2020 `fistp` against gcc's
/// 1180).
#[test]
fn test_a_dear_conversion_of_a_clamp_is_made_on_the_path_that_takes_neither_constant() {
    let (changed, text) = after(CLAMP, 43, 3);
    assert!(changed, "{text}");
    assert_eq!(text.matches("fptosi").count(), 1, "{text}");
    assert!(text.contains("phi i32 [ -3, %b0 ]") || text.contains("phi i32 [-3, %b0]"), "{text}");
    assert!(text.contains("phi i32 [ 4,") || text.contains("[ 4, "), "{text}");
}

/// Control: where one instruction converts, the select stays.
#[test]
fn test_a_cheap_conversion_keeps_the_select() {
    let (changed, text) = after(CLAMP, 1, 3);
    assert!(!changed, "{text}");
    assert!(text.contains("select i1 %lo"), "{text}");
}

/// Control: a select of two values has no constant to convert at compile time.
#[test]
fn test_a_select_without_a_constant_arm_keeps_its_conversion_after_it() {
    let (changed, text) = after(
        "define i32 @f(double %x, double %y, i1 %c) {
b0:
  %s = select i1 %c, double %x, double %y
  %r = fptosi double %s to i32
  ret i32 %r
}
",
        43,
        3,
    );
    assert!(!changed, "{text}");
}

/// Control: a select the conversion does not own alone keeps its other reader.
#[test]
fn test_a_select_with_a_second_reader_is_left() {
    let (changed, text) = after(
        "define i32 @f(double %x, i1 %c, ptr %p) {
b0:
  %s = select i1 %c, double 4.0, double %x
  store double %s, ptr %p
  %r = fptosi double %s to i32
  ret i32 %r
}
",
        43,
        3,
    );
    assert!(!changed, "{text}");
}

/// `a < b ? -1 : (a > b)`: the second compare is made on the path that needs
/// it.
const CMP3: &str = "define i32 @f(double %a, double %b) {
b0:
  %lt = fcmp olt double %a, %b
  %gt = fcmp ogt double %a, %b
  %z = zext i1 %gt to i32
  %r = select i1 %lt, i32 -1, i32 %z
  ret i32 %r
}
";

#[test]
fn test_a_dear_compare_behind_a_select_with_a_constant_is_made_on_its_own_path() {
    let (changed, text) = after_priced(CMP3, 0, 9, 3);
    assert!(changed, "{text}");
    let branch = text.find("br i1 %lt").expect("a branch on the first compare");
    assert!(text.find("fcmp ogt").unwrap() > branch, "the second compare follows the branch: {text}");
    assert!(text.contains("phi i32 [ -1, %b0 ]"), "{text}");
    assert!(!text.contains("select"), "{text}");
}

/// Control: a compare that costs no more than the branches around it stays.
#[test]
fn test_a_cheap_compare_keeps_the_select() {
    let (changed, text) = after_priced(CMP3, 0, 2, 3);
    assert!(!changed, "{text}");
    assert!(text.contains("select i1 %lt"), "{text}");
}

/// Control: a compare something else reads is not sunk.
#[test]
fn test_a_compare_with_a_second_reader_is_left() {
    let (changed, text) = after_priced(
        "define i32 @f(double %a, double %b, ptr %p) {
b0:
  %lt = fcmp olt double %a, %b
  %gt = fcmp ogt double %a, %b
  %w = zext i1 %gt to i32
  store i32 %w, ptr %p
  %r = select i1 %lt, i32 -1, i32 %w
  ret i32 %r
}
",
        0,
        9,
        3,
    );
    assert!(!changed, "{text}");
}

/// `x > 65520 ? x - 65521 : x` computed the subtraction before the branch
/// every select makes where there is no conditional move: a copy and a
/// subtract on both paths (x_adler -O2 +7.5k clocks over gcc).
#[test]
fn test_a_select_arm_only_the_select_reads_is_made_on_its_own_path() {
    let mut module = parsed(
        "define i32 @f(i32 %x) {
b0:
  %c = icmp ugt i32 %x, 65520
  %d = add i32 %x, -65521
  %r = select i1 %c, i32 %d, i32 %x
  ret i32 %r
}
",
    );
    let llrm_mir::module::Module { context, globals, .. } = &mut module;
    let llrm_mir::module::GlobalKind::Function(function) = &mut globals[0].kind else { panic!("a function") };
    assert!(super::select_arms_sunk(context, function, false, false, false, &|_, _| false, &|_, _, _, _| false));
    let text = printed(&module);
    assert!(!text.contains("select"), "{text}");
    let (before, after) = text.split_once("add i32").expect("the subtraction");
    assert!(before.contains("br i1 %c"), "the branch comes first: {text}");
    assert!(after.contains("phi i32"), "{text}");
}

/// Where the target states `sinks_select_arms_needs_other_operand` the copy of
/// the other operand is all the sink saves: an arm that does not read it stays
/// (m32 -O3 spill_store_order +0.2% from one `c ? y + 1 : x`-shaped site).
#[test]
fn test_an_arm_that_does_not_read_the_other_operand_stays_where_the_copy_is_the_saving() {
    let source = "define i32 @f(i32 %x, i32 %y) {
b0:
  %c = icmp ugt i32 %x, 65520
  %d = add i32 %y, 1
  %r = select i1 %c, i32 %d, i32 %x
  ret i32 %r
}
";
    let mut module = parsed(source);
    let llrm_mir::module::Module { context, globals, .. } = &mut module;
    let llrm_mir::module::GlobalKind::Function(function) = &mut globals[0].kind else { panic!("a function") };
    assert!(!super::select_arms_sunk(context, function, true, false, false, &|_, _| false, &|_, _, _, _| false));
    let mut module = parsed(source);
    let llrm_mir::module::Module { context, globals, .. } = &mut module;
    let llrm_mir::module::GlobalKind::Function(function) = &mut globals[0].kind else { panic!("a function") };
    assert!(
        super::select_arms_sunk(context, function, false, false, false, &|_, _| false, &|_, _, _, _| false),
        "control: any arm sinks without it"
    );
}

/// The shape the statement keeps (x_adler -6.7% instructions): the arm
/// operates on the other operand.
#[test]
fn test_an_arm_on_the_other_operand_is_still_sunk_where_the_copy_is_the_saving() {
    let mut module = parsed(
        "define i32 @f(i32 %x) {
b0:
  %c = icmp ugt i32 %x, 65520
  %d = add i32 %x, -65521
  %r = select i1 %c, i32 %d, i32 %x
  ret i32 %r
}
",
    );
    let llrm_mir::module::Module { context, globals, .. } = &mut module;
    let llrm_mir::module::GlobalKind::Function(function) = &mut globals[0].kind else { panic!("a function") };
    assert!(super::select_arms_sunk(context, function, true, false, false, &|_, _| false, &|_, _, _, _| false));
}

/// Control: an arm another instruction reads stays before the branch.
#[test]
fn test_a_select_arm_with_a_second_reader_stays() {
    let mut module = parsed(
        "define i32 @f(i32 %x) {
b0:
  %c = icmp ugt i32 %x, 65520
  %d = add i32 %x, -65521
  %r = select i1 %c, i32 %d, i32 %x
  %t = add i32 %r, %d
  ret i32 %t
}
",
    );
    let llrm_mir::module::Module { context, globals, .. } = &mut module;
    let llrm_mir::module::GlobalKind::Function(function) = &mut globals[0].kind else { panic!("a function") };
    assert!(!super::select_arms_sunk(context, function, false, false, false, &|_, _| false, &|_, _, _, _| false));
}

/// `x & 1 ? 3 * x + 1 : x >> 1`: the multiply moved with the add, or the
/// selector had `lea [x + x*2]; inc` where it folds one `lea [x + x*2 + 1]`
/// (x_collatz -O3 +5.9k clocks).
#[test]
fn test_a_select_arm_moves_with_the_instructions_only_it_reads() {
    let mut module = parsed(
        "define i32 @f(i32 %x) {
b0:
  %b = and i32 %x, 1
  %c = icmp ne i32 %b, 0
  %m = mul i32 %x, 3
  %d = add i32 %m, 1
  %h = lshr i32 %x, 1
  %r = select i1 %c, i32 %d, i32 %h
  ret i32 %r
}
",
    );
    let llrm_mir::module::Module { context, globals, .. } = &mut module;
    let llrm_mir::module::GlobalKind::Function(function) = &mut globals[0].kind else { panic!("a function") };
    assert!(super::select_arms_sunk(context, function, false, false, false, &|_, _| false, &|_, _, _, _| false));
    let text = printed(&module);
    let branch = text.find("br i1 %c").expect("the branch");
    for what in ["mul i32", "add i32 %m", "lshr i32"] {
        assert!(text.find(what).expect(what) > branch, "{what} after the branch: {text}");
    }
    // The true arm's block follows the branch, as the pin's lowered select
    // places it (x_collatz -O3 +1196 clocks with the false arm first).
    assert!(text.find("add i32 %m").unwrap() < text.find("lshr i32").unwrap(), "{text}");
}

/// x_fclip -O2 m32: InstCombine leaves the outer select of a clamp on the
/// converted value, `select hi, 32767, fptosi (select lo, -32768.0, x)`; the
/// conversion ran on the path that takes the upper limit too (753 of 2560
/// samples, a `fist` and two control word loads each).
#[test]
fn test_a_clamp_whose_outer_select_is_on_the_converted_value_converts_where_neither_limit_is_taken() {
    let (changed, text) = after(
        "define i32 @f(double %x) {
b0:
  %hi = fcmp ogt double %x, 32767.0
  %lo = fcmp olt double %x, -32768.0
  %in = select i1 %lo, double -32768.0, double %x
  %c = fptosi double %in to i32
  %r = select i1 %hi, i32 32767, i32 %c
  ret i32 %r
}
",
        43,
        3,
    );
    assert!(changed, "{text}");
    let first = text.find("br i1 %hi").unwrap_or_else(|| panic!("a branch on the upper limit: {text}"));
    let convert = text.find("fptosi").unwrap_or_else(|| panic!("a conversion: {text}"));
    let lower = text.find("br i1 %lo").unwrap_or_else(|| panic!("a branch on the lower limit: {text}"));
    assert!(first < lower && lower < convert, "the conversion follows both tests: {text}");
    assert_eq!(text.matches("fptosi").count(), 1, "{text}");
}

/// sfm16_float -O2 m32: the conversion's branch was made at its select, which
/// stands before the sum of the six constant selects; the selects stayed in
/// the block before the branch and their sum went after it, so no `add` folded
/// into a branch. What only the join reads moves into it.
#[test]
fn test_what_only_the_join_reads_moves_into_it() {
    let (changed, text) = after(
        "define i32 @f(double %x, i32 %a, i1 %ok, i1 %k) {
b0:
  %m = select i1 %k, i32 8, i32 0
  %c = fptosi double %x to i32
  %r = select i1 %ok, i32 %c, i32 0
  %t = add i32 %a, %m
  %u = add i32 %t, %r
  ret i32 %u
}
",
        43,
        3,
    );
    assert!(changed, "{text}");
    let branch = text.find("br i1 %ok").unwrap_or_else(|| panic!("a branch: {text}"));
    assert!(text.find("select i1 %k").expect("the constant select") > branch, "{text}");
}

/// Control: what the branch itself reads stays where it is.
#[test]
fn test_what_the_branch_reads_stays_ahead_of_it() {
    let (changed, text) = after(
        "define i32 @f(double %x, i32 %a, i32 %k) {
b0:
  %ok = icmp ult i32 %k, 9
  %c = fptosi double %x to i32
  %r = select i1 %ok, i32 %c, i32 0
  %u = add i32 %a, %r
  ret i32 %u
}
",
        43,
        3,
    );
    assert!(changed, "{text}");
    assert!(text.find("icmp ult").expect("the condition") < text.find("br i1 %ok").expect("the branch"), "{text}");
}

/// Runs the arm sinking of a target with a conditional move on `source`.
fn sunk_with_cmov(source: &str) -> (bool, String) {
    let mut module = parsed(source);
    let llrm_mir::module::Module { context, globals, .. } = &mut module;
    let llrm_mir::module::GlobalKind::Function(function) = &mut globals[0].kind else { panic!("a function") };
    let changed = super::select_arms_sunk(context, function, true, true, false, &|_, _| false, &|_, _, _, _| false);
    (changed, printed(&module))
}

/// `c >= 'a' ? c - 32 : c` kept a `movzbl` and a `cmov` at -Os where gcc has a
/// byte `sub` under a `jcc`: an arm made on the other value is a branch.
#[test]
fn test_with_a_cmov_an_arm_on_the_other_value_is_a_branch() {
    let (changed, text) = sunk_with_cmov(
        "define i8 @f(i8 %x) {
b0:
  %c = icmp ugt i8 %x, 96
  %d = add i8 %x, -32
  %r = select i1 %c, i8 %d, i8 %x
  ret i8 %r
}
",
    );
    assert!(changed && !text.contains("select"), "{text}");
}

/// Control: an arm on neither value, or on both arms, needs a copy as a branch
/// as well; the `cmov` is no longer.
#[test]
fn test_with_a_cmov_an_arm_on_neither_value_stays_a_select() {
    let (changed, text) = sunk_with_cmov(
        "define i32 @f(i32 %x, i32 %y) {
b0:
  %c = icmp slt i32 %x, 0
  %d = add i32 %x, 1
  %r = select i1 %c, i32 %d, i32 %y
  ret i32 %r
}
",
    );
    assert!(!changed && text.contains("select"), "{text}");
    let (changed, text) = sunk_with_cmov(
        "define i32 @f(i32 %x, i32 %y) {
b0:
  %c = icmp slt i32 %x, 0
  %d = add i32 %x, 1
  %e = sub i32 %x, 1
  %r = select i1 %c, i32 %d, i32 %e
  ret i32 %r
}
",
    );
    assert!(!changed && text.contains("select"), "{text}");
}

/// The branch parts an address made before it from the load after it: the load
/// folded `1(%rax)` in one block and was an `inc` and a load across the branch
/// (exec_loop +148 B). The select stays.
#[test]
fn test_with_a_cmov_a_branch_that_parts_an_address_from_its_load_stays_a_select() {
    let (changed, text) = sunk_with_cmov(
        "define i32 @f(ptr %p, i32 %x) {
b0:
  %q = getelementptr inbounds i8, ptr %p, i64 1
  %c = icmp slt i32 %x, 0
  %d = sub i32 0, %x
  %r = select i1 %c, i32 %d, i32 %x
  %b = load i8, ptr %q
  %z = zext i8 %b to i32
  %t = add i32 %r, %z
  ret i32 %t
}
",
    );
    assert!(!changed && text.contains("select"), "{text}");
}

/// Without a conditional move the select is a branch whatever is done: made
/// before `cgpaddr`'s fold of the address it parts, the access still folds
/// (m32 `oper_f_cmp`: the late branch left `lea esi, [ecx+8]` held in a
/// register, the pin's `[eax+8]` folded). Only a target that may keep the
/// select has a reason to leave it.
#[test]
fn test_without_a_cmov_a_branch_that_parts_an_address_from_its_access_is_still_made() {
    let source = "define i32 @f(ptr %p, i32 %x) {
b0:
  %q = getelementptr inbounds i8, ptr %p, i64 1
  %c = icmp slt i32 %x, 0
  %d = sub i32 0, %x
  %r = select i1 %c, i32 %d, i32 %x
  %b = load i8, ptr %q
  %z = zext i8 %b to i32
  %t = add i32 %r, %z
  ret i32 %t
}
";
    let mut module = parsed(source);
    let llrm_mir::module::Module { context, globals, .. } = &mut module;
    let llrm_mir::module::GlobalKind::Function(function) = &mut globals[0].kind else { panic!("a function") };
    assert!(super::select_arms_sunk(context, function, true, false, false, &|_, _| false, &|_, _, _, _| false));
    assert!(!printed(&module).contains("select"));
}

/// Runs the arm sinking of a 64-bit target at speed
/// (`sinks_select_arms_at_speed`).
fn sunk_at_speed(
    source: &str,
    wide: bool,
    one_instruction: &dyn Fn(BinaryOp, u32, bool, bool) -> bool,
) -> (bool, String) {
    let mut module = parsed(source);
    let llrm_mir::module::Module { context, globals, .. } = &mut module;
    let llrm_mir::module::GlobalKind::Function(function) = &mut globals[0].kind else { panic!("a function") };
    let changed = super::select_arms_sunk(context, function, true, true, wide, &|_, _| false, one_instruction);
    (changed, printed(&module))
}

/// `shape == 3 ? w >> 29 : w` on a 64-bit value stayed a `cmov` after both
/// operands (div_constants_short -O2: +6.8K instructions:u once the 32-bit
/// select beside it became a branch); the width of a register is sunk too.
#[test]
fn test_a_register_wide_select_arm_on_the_other_operand_is_a_branch_at_speed() {
    let source = "define i64 @f(i64 %w, i64 %s) {
b0:
  %c = icmp eq i64 %s, 3
  %d = lshr i64 %w, 29
  %r = select i1 %c, i64 %d, i64 %w
  ret i64 %r
}
";
    let (changed, text) = sunk_at_speed(source, true, &|_, _, _, _| false);
    assert!(changed && !text.contains("select"), "{text}");
    let (changed, text) = sunk_at_speed(source, false, &|_, _, _, _| false);
    assert!(!changed && text.contains("select"), "{text}");
}

/// The branch that parts an address from its load is made at speed: the
/// `cmov` form copies and negates on both outcomes (`single` -3.8%
/// instructions:u at -O3), against exec_loop's +148 B at -Os, where it stays.
#[test]
fn test_at_speed_a_branch_that_parts_an_address_from_its_load_is_still_made() {
    let source = "define i32 @f(ptr %p, i32 %x) {
b0:
  %q = getelementptr inbounds i8, ptr %p, i64 1
  %c = icmp slt i32 %x, 0
  %d = sub i32 0, %x
  %r = select i1 %c, i32 %d, i32 %x
  %b = load i8, ptr %q
  %z = zext i8 %b to i32
  %t = add i32 %r, %z
  ret i32 %t
}
";
    let (changed, text) = sunk_at_speed(source, true, &|_, _, _, _| false);
    assert!(changed && !text.contains("select"), "{text}");
}

/// x86's answer for `Tti::select_arm_is_one_instruction`, as the pass is
/// given it (the real one is tested in llrm-x86).
fn lea(
    op: BinaryOp,
    bits: u32,
    constant_operand: bool,
    disjoint: bool,
) -> bool {
    matches!(bits, 32 | 64)
        && constant_operand
        && (matches!(op, BinaryOp::Add | BinaryOp::Sub) || (op == BinaryOp::Or && disjoint))
}

/// `c ? x | (1 << 26) : x` is `lea; cmov` (no copy): a branch saves nothing
/// and adds a jump (sfm16_* +296 instructions:u, +330 B at -O3 with every
/// such select sunk). The arm that needs a copy (`-x`, `x >> 29`) is still
/// sunk.
#[test]
fn test_at_speed_an_arm_the_target_makes_without_a_copy_stays_a_select() {
    for arm in ["or disjoint i32 %x, 67108864", "add i32 %x, 64", "sub i32 %x, 64"] {
        let source = format!(
            "define i32 @f(i32 %x, i1 %c) {{\nb0:\n  %d = {arm}\n  %r = select i1 %c, i32 %d, i32 %x\n  ret i32 %r\n}}\n"
        );
        let (changed, text) = sunk_at_speed(&source, true, &lea);
        assert!(!changed && text.contains("select"), "{arm}: {text}");
    }
    let (changed, text) = sunk_at_speed(
        "define i32 @f(i32 %x, i1 %c) {\nb0:\n  %d = sub i32 0, %x\n  %r = select i1 %c, i32 %d, i32 %x\n  ret i32 %r\n}\n",
        true,
        &lea,
    );
    assert!(changed && !text.contains("select"), "{text}");
}

/// A target that does not make the arm in one instruction sinks it: the pass
/// held x86's `lea` knowledge, so a target without it kept the select.
#[test]
fn test_at_speed_an_arm_no_target_makes_in_one_instruction_is_sunk() {
    let (changed, text) = sunk_at_speed(
        "define i32 @f(i32 %x, i1 %c) {\nb0:\n  %d = add i32 %x, 64\n  %r = select i1 %c, i32 %d, i32 %x\n  ret i32 %r\n}\n",
        true,
        &|_, _, _, _| false,
    );
    assert!(changed && !text.contains("select"), "{text}");
}
