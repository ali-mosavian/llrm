//! A scalar product of a lane of a vector (`fmul d0, d1, v2.d[1]`) stopped the
//! compile (QB `gdraw.c` at -O2, once SLP made a vector phi whose lane a scalar
//! multiply read: `@move_by: machine opcode FMULv1i64_indexed has no arm64
//! instruction yet`).

use std::process::Command;

const HEAD: &str = "target triple = \"aarch64-unknown-linux-gnu\"\n\
target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n";

fn compile(function: &str) -> Result<String, String> {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.s"));
    std::fs::write(&input, format!("{HEAD}{function}")).unwrap();
    let said = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", "-O2", "-o"])
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap();
    if said.status.success() {
        Ok(std::fs::read_to_string(&output).unwrap())
    } else {
        Err(String::from_utf8_lossy(&said.stderr).into_owned())
    }
}

/// A double lane times a double: one `fmul` by element.
#[test]
fn a_double_lane_times_a_scalar_is_one_fmul_by_element() {
    let text = compile(
        "define void @f(ptr %p, ptr %q, double %x) {\n  %a = load <2 x double>, ptr %p, align 16\n  \
         %p2 = getelementptr <2 x double>, ptr %p, i64 1\n  %b = load <2 x double>, ptr %p2, align 16\n  \
         %v = fadd <2 x double> %a, %b\n  %e = extractelement <2 x double> %v, i64 1\n  %m = fmul double %e, %x\n  store double %m, ptr %q, align 8\n  \
         ret void\n}\n",
    )
    .unwrap();
    assert!(text.contains(".d[1]") && text.contains("fmul"), "{text}");
}

/// A float lane times a float: the `s` form.
#[test]
fn a_float_lane_times_a_scalar_is_one_fmul_by_element() {
    let text = compile(
        "define void @f(ptr %p, ptr %q, float %x) {\n  %a = load <4 x float>, ptr %p, align 16\n  \
         %p2 = getelementptr <4 x float>, ptr %p, i64 1\n  %b = load <4 x float>, ptr %p2, align 16\n  \
         %v = fadd <4 x float> %a, %b\n  %e = extractelement <4 x float> %v, i64 3\n  %m = fmul float %e, %x\n  store float %m, ptr %q, align 4\n  \
         ret void\n}\n",
    )
    .unwrap();
    assert!(text.contains(".s[3]") && text.contains("fmul"), "{text}");
}
