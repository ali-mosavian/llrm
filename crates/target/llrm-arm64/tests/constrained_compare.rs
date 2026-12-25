//! Constrained `f32`/`f64` compares on arm64. All were refused
//! (`CannotSelect("StrictFSetCC")`).

use llrm_arm64::driver;
use llrm_arm64::machine::Platform;

const LAYOUT: &str = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n";

/// Each condition and the inverse of its flags, as the pin's
/// `llc -O2 -mtriple=aarch64` (d1106deb71cc) prints `cset` and `b.cc`.
const ONE_FLAG_TEST: [(&str, &str); 12] = [
    ("oeq", "ne"),
    ("ogt", "le"),
    ("oge", "lt"),
    ("olt", "pl"),
    ("ole", "hi"),
    ("ord", "vs"),
    ("uno", "vc"),
    ("ugt", "ls"),
    ("uge", "mi"),
    ("ult", "ge"),
    ("ule", "gt"),
    ("une", "eq"),
];

fn compiled(
    compare: &str,
    condition: &str,
    ty: &str,
    body: &str,
) -> String {
    let short = if ty == "float" { "f32" } else { "f64" };
    let callee = format!("i1 @llvm.experimental.constrained.{compare}.{short}");
    let ir = format!(
        "{LAYOUT}declare {callee}({ty}, {ty}, metadata, metadata)\ndeclare void @g()\n\
         define i32 @f({ty} %x, {ty} %y) strictfp {{\n\
         \x20 %c = call {callee}({ty} %x, {ty} %y, metadata !\"{condition}\", metadata !\"fpexcept.strict\") strictfp\n\
         {body}}}\n"
    );
    driver::assembly(&ir, Platform::Linux, true).unwrap_or_else(|why| panic!("{compare} {ty} {condition}: {why}"))
}

#[test]
fn a_constrained_compare_is_one_compare_and_its_condition() {
    let value = "  %z = zext i1 %c to i32\n  ret i32 %z\n";
    for (compare, instruction) in [("fcmp", "fcmp"), ("fcmps", "fcmpe")] {
        for (ty, registers) in [("float", "s0, s1"), ("double", "d0, d1")] {
            for (condition, inverse) in ONE_FLAG_TEST {
                let asm = compiled(compare, condition, ty, value);
                assert!(asm.contains(&format!("\t{instruction} {registers}\n")), "{condition}: {asm}");
                assert!(asm.contains(&format!("\tcsinc w0, wzr, wzr, {inverse}\n")), "{condition}: {asm}");
            }
            for condition in ["one", "ueq"] {
                let asm = compiled(compare, condition, ty, value);
                assert_eq!((asm.matches(instruction).count(), asm.matches("\tcs").count()), (1, 2), "{asm}");
            }
        }
    }
}

#[test]
fn a_branch_on_a_constrained_compare_reads_its_flags() {
    let branch = "  br i1 %c, label %t, label %e\nt:\n  call void @g() strictfp\n  br label %e\ne:\n  ret i32 0\n";
    for (condition, inverse) in ONE_FLAG_TEST {
        let asm = compiled("fcmp", condition, "double", branch);
        assert!(asm.contains(&format!("\tb.{inverse} ")) && !asm.contains("\tcs"), "{condition}: {asm}");
    }
}
