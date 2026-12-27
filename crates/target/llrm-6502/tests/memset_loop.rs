//! A function that fills with a run-time length kept the `memset` call, and
//! its 39 B of library with it when no other function calls it: k_strncpy was
//! 128 B against 102 B for cc65's hand code (2026-11-14). The fill is the loop
//! when the loop is the smaller image, at the levels judged on bytes.

mod common;

use common::pipeline::datalayout;
use llrm_6502::driver::{Level, Request, assembly};

const FILL: &str = "declare void @llvm.memset.p0.i16(ptr, i8, i16, i1)
define ptr @fill(ptr %d, i16 %n) {
  call void @llvm.memset.p0.i16(ptr %d, i8 0, i16 %n, i1 false)
  ret ptr %d
}
";

#[test]
fn a_fill_that_is_the_only_caller_of_memset_is_a_loop_where_bytes_decide() {
    let ir = format!("target datalayout = \"{}\"\n{FILL}", datalayout());
    let calls = |level| {
        let text = assembly(&ir, &Request::new(level)).unwrap_or_else(|e| panic!("{e}"));
        text.lines().any(|line| line.trim() == "jmp memset")
    };
    assert!(!calls(Level::O1), "-O1: the call and its library are gone");
    assert!(!calls(Level::Os), "-Os: the call and its library are gone");
    // 6 B fewer do not repay the loop's 133 clocks more for ten bytes
    assert!(calls(Level::O2), "-O2: the routine fills in fewer clocks");
}
