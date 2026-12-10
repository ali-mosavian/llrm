//! A float select on `a - b == 0`, where the difference is also stored, reads
//! the flags of the `subs`. The liveness of NZCV left out `fcsel`, so the
//! `subs` became a `sub` and the `fcsel` was scheduled ahead of it: `fcsel
//! d0, d0, d1, eq` was the function's first instruction, on stale flags.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

const SELECT: &str = r#"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"
define double @f(i32 %a, i32 %b, double %x, double %y, ptr %p) {
  %s = sub i32 %a, %b
  store i32 %s, ptr %p
  %c = icmp eq i32 %s, 0
  %r = select i1 %c, double %x, double %y
  ret double %r
}
"#;

#[test]
fn the_flags_a_float_select_reads_are_set_before_it() {
    let asm = driver::assembly(SELECT, Platform::Linux, Level::O2).expect("lowers");
    let at = |what: &str| asm.lines().position(|line| line.trim_start().starts_with(what));
    let set = at("subs ").unwrap_or_else(|| panic!("nothing sets the flags: {asm}"));
    assert!(at("fcsel ").is_some_and(|select| set < select), "{asm}");
}
