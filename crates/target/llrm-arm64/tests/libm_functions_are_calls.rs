//! A float function arm64 has no instruction for is a call of libm's. The table
//! named no routine, so `llvm.cos` and its kin did not compile and
//! `gorillas.bas` stopped at `Unsupported { op: FCos }`.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

#[test]
fn a_float_function_calls_its_routine() {
    let unary =
        ["sin", "cos", "tan", "asin", "acos", "atan", "sinh", "cosh", "tanh", "exp", "exp2", "log", "log2", "log10"];
    for name in unary.into_iter().chain(["pow", "atan2"]) {
        for (suffix, ty, end) in [("f64", "double", ""), ("f32", "float", "f")] {
            let two = matches!(name, "pow" | "atan2");
            let (params, args) = if two {
                (format!("{ty}, {ty}"), format!("{ty} %x, {ty} %x"))
            } else {
                (ty.to_owned(), format!("{ty} %x"))
            };
            let source = format!(
                r#"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"
declare {ty} @llvm.{name}.{suffix}({params})
define {ty} @f({ty} %x) {{
  %r = call {ty} @llvm.{name}.{suffix}({args})
  ret {ty} %r
}}
"#
            );
            let asm =
                driver::assembly(&source, Platform::Linux, Level::O1).unwrap_or_else(|why| panic!("{name}: {why}"));
            let routine = format!("{name}{end}");
            assert!(
                asm.lines().any(|line| line.trim() == format!("b {routine}") || line.trim() == format!("bl {routine}")),
                "no call of `{routine}`: {asm}"
            );
        }
    }
}
