//! A computed-goto handler that advances the pc and dispatches kept the pc in
//! two registers at -O1: phis were copies from selection on, so early tail
//! duplication never saw the dispatch, and `add; mov; ldrb` stood where the pin
//! has one `ldrb [x, #9]!` (QB sng_math 1.158x clang). The shared SSA phases
//! now run on the selected body, phis and all.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

const IR: &str = r#"target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

@ops = internal constant [3 x ptr] [ptr blockaddress(@run, %dispatch), ptr blockaddress(@run, %advance), ptr blockaddress(@run, %done)]

define ptr @run(ptr %start) {
entry:
  br label %dispatch

advance:
  %next = getelementptr i8, ptr %pc, i64 9
  br label %dispatch

dispatch:
  %pc = phi ptr [ %start, %entry ], [ %next, %advance ], [ %start, %dispatch ]
  %op = load i8, ptr %pc, align 1
  %index = zext i8 %op to i64
  %slot = getelementptr [3 x ptr], ptr @ops, i64 0, i64 %index
  %target = load ptr, ptr %slot, align 8
  indirectbr ptr %target, [label %dispatch, label %advance, label %done]

done:
  ret ptr %pc
}
"#;

#[test]
fn a_handler_that_advances_the_pc_loads_through_a_pre_index() {
    let asm = driver::assembly(IR, Platform::Linux, Level::O1).expect("lowers");
    let lines: Vec<&str> = asm.lines().map(str::trim).collect();
    // The pin: the handler is `ldrb w, [x, #9]!; lsl; br`, no copy of the pc.
    let at = lines
        .iter()
        .position(|line| line.starts_with("ldrb") && line.ends_with("#9]!"))
        .unwrap_or_else(|| panic!("{asm}"));
    let handler: Vec<&&str> = lines[..at].iter().rev().take_while(|line| !line.starts_with("br")).collect();
    assert!(!handler.iter().any(|line| line.starts_with("mov") || line.starts_with("add")), "{asm}");
}
