//! QB's arm64 `exec_loop` -O1 kept `mov x9, x0; ldrb w9, [x0]` in a handler
//! the dispatch was copied into: a dead copy the pin's `MachineCopyPropagation`
//! erases after tail duplication (one wasted instruction per dispatched op).

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

const IR: &str = r#"target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

@table = constant [2 x ptr] [ptr blockaddress(@exec_loop, %again), ptr blockaddress(@exec_loop, %done)]

define void @exec_loop(ptr %code) {
entry:
  %start = load ptr, ptr %code, align 8
  br label %dispatch

dispatch:
  %pc = phi ptr [ %start, %entry ], [ %code, %again ]
  %op = load i8, ptr %pc, align 1
  %index = zext i8 %op to i64
  %slot = getelementptr [8 x i8], ptr @table, i64 %index
  %target = load ptr, ptr %slot, align 8
  indirectbr ptr %target, [label %again, label %done]

again:
  store i8 0, ptr %code, align 1
  br label %dispatch

done:
  ret void
}
"#;

/// The `x` register a `mov` (`orr xA, xzr, xB, lsl #0`) writes.
fn copy_destination(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("orr x")?;
    let (dst, rest) = rest.split_once(", ")?;
    rest.strip_prefix("xzr, x")?.ends_with(", lsl #0").then_some(dst)
}

#[test]
fn a_copy_overwritten_by_the_next_load_is_erased() {
    let asm = driver::assembly(IR, Platform::Linux, Level::O1).expect("lowers");
    let lines: Vec<&str> = asm.lines().map(str::trim).collect();
    assert!(lines.iter().any(|line| line.starts_with("ldrb w")), "the handler's load:\n{asm}");
    assert!(lines.iter().any(|line| line.starts_with("br x")), "the indirect branch:\n{asm}");
    let loads = ["ldrb w", "ldrh w", "ldr w", "ldr x", "ldrsb w", "ldrsb x", "ldrsh w", "ldrsh x", "ldrsw x"];
    for pair in lines.windows(2) {
        let Some(dst) = copy_destination(pair[0]) else { continue };
        let overwritten = loads.iter().any(|load| {
            pair[1].strip_prefix(load).and_then(|rest| rest.split_once(", ")).is_some_and(|(reg, _)| reg == dst)
        });
        assert!(!overwritten, "dead copy `{}` before `{}`:\n{asm}", pair[0], pair[1]);
    }
}
