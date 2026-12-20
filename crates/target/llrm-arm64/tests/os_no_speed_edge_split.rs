//! Under optsize no edge is split for speed (DEVIATE EDGE-SPLIT-OS). The
//! driver ran the shared `MachineSink` and `PhiElimination` as a speed build
//! at -Os, so their splits stayed: a QB module -Os 1364 B against tip's 1332.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

/// `%g`'s load reaches only `join`'s phi along the critical edge `test ->
/// join`; a speed build sinks it onto that edge.
const SOURCE: &str = r#"target triple = "aarch64-unknown-linux-gnu"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
@g = external global i32
declare void @use(i32)
define i32 @f(i32 %a, i32 %b) ATTR {
entry:
  call void @use(i32 %a)
  %g = load i32, ptr @g
  %c = icmp eq i32 %a, 1
  br i1 %c, label %one, label %test
test:
  %d = icmp eq i32 %a, 2
  br i1 %d, label %two, label %join
one:
  call void @use(i32 %b)
  br label %join
two:
  call void @use(i32 %a)
  br label %join
join:
  %r = phi i32 [ %g, %test ], [ %b, %one ], [ %a, %two ]
  ret i32 %r
}
"#;

fn assembly(
    attr: &str,
    level: Level,
) -> String {
    driver::assembly(&SOURCE.replace("ATTR", attr), Platform::Linux, level).expect("lowers")
}

fn edge_blocks(asm: &str) -> usize {
    asm.lines().filter(|line| line.contains(".made") && line.trim_end().ends_with(':')).count()
}

#[test]
fn at_optsize_no_edge_gets_a_block_for_speed() {
    let speed = assembly("", Level::O2);
    assert!(edge_blocks(&speed) > 0, "the premise: a speed build splits the edge:\n{speed}");
    let size = assembly("optsize", Level::Os);
    assert_eq!(edge_blocks(&size), 0, "an -Os build keeps the load above the branch:\n{size}");
}
