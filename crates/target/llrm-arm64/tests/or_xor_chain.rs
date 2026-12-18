//! `performOrXorChainCombine`: `(a ^ b) | (c ^ d) == 0` is `cmp; ccmp; cset` in
//! the pin, three instructions where the xors and the `orr` made five
//! (the -Os gap to the pin, 28 B in the corpus).

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

const SOURCE: &str = "target triple = \"aarch64-unknown-linux-gnu\"\n\
target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
define i1 @f(i64 %a, i64 %b, i64 %c, i64 %d) {\n\
  %x = xor i64 %a, %b\n  %y = xor i64 %c, %d\n  %o = or i64 %x, %y\n\
  %r = icmp eq i64 %o, 0\n  ret i1 %r\n}\n";

fn asm(level: Level) -> String {
    driver::assembly(SOURCE, Platform::Linux, level).expect("lowers")
}

#[test]
fn an_or_of_xors_compared_with_zero_is_a_ccmp_chain_at_os() {
    let text = asm(Level::Os);
    assert!(text.contains("ccmp"), "{text}");
    assert!(!text.contains("eor"), "{text}");
}

#[test]
fn an_or_of_xors_compared_with_zero_is_a_ccmp_chain_at_o2() {
    let text = asm(Level::O2);
    assert!(text.contains("ccmp"), "{text}");
    assert!(!text.contains("eor"), "{text}");
}

/// Nine pairs of arguments: more xors than the default limit (8 for an all-xor
/// chain) allows.
fn nine_pairs() -> String {
    let args: Vec<String> = (0..9).flat_map(|i| [format!("i64 %a{i}"), format!("i64 %b{i}")]).collect();
    let mut ir = format!(
        "target triple = \"aarch64-unknown-linux-gnu\"\n\
target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
define i1 @f({}) {{\n",
        args.join(", ")
    );
    for i in 0..9 {
        ir += &format!("  %x{i} = xor i64 %a{i}, %b{i}\n");
    }
    ir += "  %o1 = or i64 %x0, %x1\n";
    for i in 2..9 {
        ir += &format!("  %o{} = or i64 %o{}, %x{i}\n", i, i - 1);
    }
    ir + "  %r = icmp eq i64 %o8, 0\n  ret i1 %r\n}\n"
}

/// At `-Oz` (the pin's `minsize`) the limit is `-aarch64-max-xors` (16,
/// AArch64ISelLowering.cpp:12819), so nine xors are still a `cmp` and eight
/// `ccmp`s; our `-Oz` kept the default limit and left nine `eor`s and an `or`
/// chain.
#[test]
fn nine_xors_are_a_ccmp_chain_at_oz() {
    let text = driver::assembly(&nine_pairs(), Platform::Linux, Level::Oz).expect("lowers");
    assert!(text.matches("ccmp").count() >= 8 && !text.contains("eor"), "{text}");
}

/// Control: at `-Os` (`optsize` alone) the default limit refuses nine xors,
/// as the pin does.
#[test]
fn nine_xors_stay_xors_at_os() {
    let text = driver::assembly(&nine_pairs(), Platform::Linux, Level::Os).expect("lowers");
    assert!(text.contains("eor") && !text.contains("ccmp"), "{text}");
}
