//! How the selector branches.

use llrm_arm64::driver;
use llrm_arm64::machine::Platform;

fn asm() -> String {
    driver::assembly(include_str!("data/or_of_compares.ll"), Platform::Darwin, true).expect("the functions lower")
}

/// `n == 0 || m == 0` made a bit of each comparison (subs, cset, subs, cset,
/// orr, tst, b.ne: seven instructions); clang branches on each in turn
/// (tests/llc rectwo: 196 B against 132).
#[test]
fn a_chain_of_comparisons_is_a_chain_of_branches() {
    let asm = asm();
    for set in ["cset", "csinc", "orr w8", "and\t", "ands"] {
        assert!(!asm.contains(set), "{set} left in\n{asm}");
    }
}

/// An `or` over two comparisons with zero is two `cbz`.
#[test]
fn an_or_of_zero_tests_is_two_compare_branches() {
    let asm = asm();
    let either = asm.split("_both:").next().unwrap();
    assert_eq!(either.matches("cbz").count() + either.matches("cbnz").count(), 2, "{either}");
}

/// A loop that ends where a stored bit is set asked `subs wzr, w8, #1; b.ne`:
/// the pin tests a value of 0 or 1 against zero (jpeg_fixed +4 B a loop).
#[test]
fn a_branch_on_a_bit_that_is_not_one_is_a_branch_on_zero() {
    let ir = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
              @done = internal global i1 false\n\
              declare i32 @next()\n\
              define void @f() {\nentry:\n  br label %loop\n\
              loop:\n  %n = call i32 @next()\n  %e = icmp eq i32 %n, 255\n  br i1 %e, label %out, label %again\n\
              again:\n  %b = load i1, ptr @done\n  br i1 %b, label %out, label %loop\n\
              out:\n  store i1 true, ptr @done\n  ret void\n}\n";
    let asm = driver::assembly(ir, Platform::Linux, true).unwrap_or_else(|why| panic!("{why}"));
    assert!(asm.contains("cbz w") && !asm.contains("#1\n\tb.ne"), "{asm}");
}

/// `br (select i1 a, b, false)` and `(select i1 a, true, b)` are LLVM's logical
/// `and` and `or` (`m_LogicalAnd`/`m_LogicalOr`), what clang emits for
/// `&&`/`||`; they made a bit (`cset`, `csel`, `tst`) where clang branches on
/// each comparison: QB `cn_pos` 42 instructions against 33.
#[test]
fn a_logical_and_or_or_of_comparisons_is_a_chain_of_branches() {
    let asm = driver::assembly(include_str!("data/logical_and_or_of_compares.ll"), Platform::Darwin, true)
        .expect("the functions lower");
    for set in ["cset", "csel", "csinc", "tst\t"] {
        assert!(!asm.contains(set), "{set} left in\n{asm}");
    }
    assert_eq!(asm.matches("cbz").count() + asm.matches("cbnz").count(), 3, "{asm}");
}

/// A call result marked `zeroext`/`signext` is already extended, so returning
/// it needs no extension and the call is a jump: QB `cn_pos` ended `blr; and
/// w0, w0, #0xff; ret` where clang has `br`.
#[test]
fn a_returned_extended_call_result_is_a_tail_call() {
    let asm = driver::assembly(include_str!("data/zeroext_call_result.ll"), Platform::Darwin, true)
        .expect("the functions lower");
    for left in ["blr", "and\t", "sxth", "uxtb"] {
        assert!(!asm.contains(left), "{left} left in\n{asm}");
    }
    assert_eq!(asm.matches("\tbr x").count(), 2, "{asm}");
}

/// A loop of a call and a switch over a dozen globals made each global's page
/// again in every arm (41 `adrp` in `text_write`, clang 10): the hoist took
/// every register the loop's carried values were guessed to hold (19 guessed,
/// room for 10) and so hoisted none. Pages are hoisted by liveness and equal
/// ones are one.
#[test]
fn a_loop_over_many_globals_makes_each_page_once() {
    let asm =
        driver::assembly(include_str!("data/loop_with_many_global_pages.ll"), Platform::Darwin, true).expect("lowers");
    let start = asm.find("_text_write:").expect("the function is there");
    let text = &asm[start..];
    let text = &text[..text[1..].find("\n_").map_or(text.len(), |end| end + 1)];
    let pages = text.lines().filter(|line| line.trim_start().starts_with("adrp")).count();
    assert!(pages <= 16, "{pages} adrp: {text}");
}
