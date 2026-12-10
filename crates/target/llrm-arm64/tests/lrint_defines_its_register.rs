//! `lrint` is `frintx` then `fcvtzs`. The pin's table types the inner `frintx`
//! `i64`, so its result was given an integer register nothing wrote: every
//! `llvm.lrint` read an undefined value, and `gorillas.bas` did not compile
//! (`value#194 is read but never defined`).

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

fn lowered(
    intrinsic: &str,
    result: &str,
    suffix: &str,
    operand: &str,
) -> String {
    let source = format!(
        r#"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"
declare {result} @llvm.{intrinsic}.{result}.{suffix}({operand})
define {result} @f({operand} %x) {{
  %r = call {result} @llvm.{intrinsic}.{result}.{suffix}({operand} %x)
  ret {result} %r
}}
"#
    );
    driver::assembly(&source, Platform::Linux, Level::O1).unwrap_or_else(|why| panic!("{intrinsic} {result}: {why}"))
}

#[test]
fn lrint_converts_the_rounded_value() {
    for (intrinsic, result, register) in
        [("lrint", "i16", "w"), ("lrint", "i32", "w"), ("lrint", "i64", "x"), ("llrint", "i64", "x")]
    {
        for (suffix, operand, float) in [("f64", "double", "d"), ("f32", "float", "s")] {
            let asm = lowered(intrinsic, result, suffix, operand);
            let rounded = asm
                .lines()
                .find_map(|line| line.trim().strip_prefix("frintx ")?.split(',').next().map(str::to_owned))
                .unwrap_or_else(|| panic!("{asm}"));
            assert!(rounded.starts_with(float), "{asm}");
            let converted = format!("fcvtzs {register}0, {rounded}");
            assert!(asm.lines().any(|line| line.trim() == converted), "no `{converted}`: {asm}");
        }
    }
}
