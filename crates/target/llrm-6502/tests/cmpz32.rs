//! `x == 0` and `x != 0` on a long test all four bytes as `lda; ora; ora; ora`
//! (llvm-mos `G_CMPZ`). The halves were or'd into two words, moved through `x`
//! and `y`, and the word tested: `ora; tax; ora; tay; txa; bne; tya; bne`, 26
//! clocks for 15 (licm_graph_callee_footprint, 333,779 clocks against llvm-mos'
//! 297,188).

mod common;

use common::pipeline::datalayout;
use llrm_6502::driver::{Level, Request, assembly};

fn function(body: &str) -> String {
    let ir = format!(
        "target datalayout = \"{}\"\ndeclare void @report(i32)\ndefine void @f(i32 %n) {{\n{body}\n}}\n",
        datalayout()
    );
    let text = assembly(&ir, &Request::new(Level::O2)).unwrap();
    let start = text.find("\n__r_f:").expect("f is emitted");
    let end = text[start..].find("\n.segment").map_or(text.len(), |at| start + at);
    text[start..end].to_owned()
}

fn mnemonics(text: &str) -> Vec<&str> {
    text.lines().filter_map(|line| line.split_whitespace().next()).filter(|word| !word.ends_with(':')).collect()
}

#[test]
fn a_long_counter_exit_tests_all_four_bytes_in_one_run() {
    let text = function(
        "br label %loop\nloop:\n  %i = phi i32 [ %n, %0 ], [ %next, %loop ]\n  call void @report(i32 %i)\n  %next = add i32 %i, -1\n  %done = icmp eq i32 %next, 0\n  br i1 %done, label %exit, label %loop\nexit:\n  ret void",
    );
    let words = mnemonics(&text);
    assert!(words.windows(4).any(|w| w == ["lda", "ora", "ora", "ora"]), "{text}");
    assert!(!words.contains(&"tax") || !words.contains(&"tay"), "{text}");
}

/// licm_graph_callee_footprint's `run` (a long sum and a 1500-trip long counter
/// around a call): the sum's carry out is read by nothing, yet `lda #0; rol a`
/// made it a byte before the counter's step (which writes `a` first), 4 clocks
/// and 3 bytes a trip.
#[test]
fn the_unread_carry_of_a_long_sum_is_not_saved_before_the_counter_step() {
    let text = assembly(include_str!("data/long_counter_sum.ll"), &Request::new(Level::O2)).unwrap();
    assert!(!text.contains("rol a"), "{text}");
}

/// An equality of two longs used as a value, not a branch: the custom lowering
/// returned a byte where the type legalizer expected the bit it replaced, and
/// `zext i1` of it was `CannotSelect("ZeroExtend")` (8 tests of `call_glue`,
/// `divrem_pair` and `outline`).
#[test]
fn an_equality_of_longs_is_a_value_too() {
    let ir = format!(
        "target datalayout = \"{}\"\ndefine i8 @f(i32 %a, i32 %b) {{\n  %c = icmp ne i32 %a, %b\n  %d = icmp ne i32 %a, 7\n  %e = or i1 %c, %d\n  %r = zext i1 %e to i8\n  ret i8 %r\n}}\n",
        datalayout()
    );
    let text = assembly(&ir, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(text.contains("rts"), "{text}");
}

/// `x == y` on two longs is the words' compare, not the four-byte zero test
/// (llvm-mos `G_CMPZ` is the test against zero): four `lda; cmp; bne` were more
/// bytes than the words' compare and have branches the outliner cannot share
/// (div_constants_long -O1: 13,520 B, 15,431 with every long equality byte by
/// byte).
#[test]
fn a_long_equal_to_a_long_is_not_the_zero_test() {
    let ir = format!(
        "target datalayout = \"{}\"\ndefine i8 @f(i32 %a, i32 %b) {{\n  %c = icmp eq i32 %a, %b\n  %r = zext i1 %c to i8\n  ret i8 %r\n}}\n",
        datalayout()
    );
    let text = assembly(&ir, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(text.contains("eor "), "the two are not compared:\n{text}");
}

/// At -O0 the zero of `(x & 7) == 0` shared a cell with a loaded half, and the
/// allocator, which read the zero back from its cell, refused "a long equality
/// against a value that is not zero" (tests/run/c div_constants_long,
/// div_constants_short, div_constants_ulong, bitfield_long_long). The test is
/// against zero by selection, so the right side is not read.
#[test]
fn a_long_zero_test_of_a_masked_load_compiles_and_runs_at_o0() {
    let ir = format!(
        "target datalayout = \"{}\"\n@eight = global i32 8\n@nine = global i32 9\n\
         define i8 @probe() {{\n  %s = alloca i32\n  %t = alloca i32\n\
           %x = load volatile i32, ptr @eight\n  %m = and i32 %x, 7\n  store i32 %m, ptr %s\n  %l = load i32, ptr %s\n\
           %c = icmp eq i32 %l, 0\n  %a = select i1 %c, i8 0, i8 1\n\
           %y = load volatile i32, ptr @nine\n  %n = and i32 %y, 7\n  store i32 %n, ptr %t\n  %k = load i32, ptr %t\n\
           %d = icmp eq i32 %k, 0\n  %b = select i1 %d, i8 0, i8 1\n\
           %e = xor i8 %b, 1\n  %r = or i8 %a, %e\n  ret i8 %r\n}}\n",
        datalayout()
    );
    let text = assembly(&ir, &Request::new(Level::O0)).unwrap_or_else(|why| panic!("{why}"));
    let code: String =
        text.lines().filter(|l| !l.starts_with("rc") || !l.contains(" = $")).map(|l| format!("{l}\n")).collect();
    assert_eq!(common::run_with("cmpz32-o0", "  jsr probe\n", &code), 0, "wrong result:\n{text}");
}
