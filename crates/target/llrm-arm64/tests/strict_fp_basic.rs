//! A constrained `fmul`/`fadd`/`fdiv` was refused on arm64
//! ("Unsupported StrictFMul F32: convert node to libcall"): the pin makes the
//! basic strict ops legal for f32 and f64 (AArch64ISelLowering.cpp L1015, pin
//! d1106deb71cc), one instruction each.

use std::process::Command;

fn assembly(body: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.s"));
    std::fs::write(
        &input,
        format!(
            "target triple = \"aarch64-unknown-linux-gnu\"\n\
             target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n{body}\n"
        ),
    )
    .unwrap();
    let said = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", "-O2", "-o"])
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    String::from_utf8(std::fs::read(&output).unwrap()).unwrap()
}

#[test]
fn constrained_basic_arithmetic_selects_one_instruction_each() {
    let text = assembly(
        "define float @f(float %a, float %b) strictfp {\n\
         %m = call float @llvm.experimental.constrained.fmul.f32(float %a, float %b, metadata !\"round.dynamic\", metadata !\"fpexcept.strict\") strictfp\n\
         %s = call float @llvm.experimental.constrained.fadd.f32(float %m, float %b, metadata !\"round.dynamic\", metadata !\"fpexcept.strict\") strictfp\n\
         %q = call float @llvm.experimental.constrained.fdiv.f32(float %s, float %a, metadata !\"round.dynamic\", metadata !\"fpexcept.strict\") strictfp\n\
         ret float %q\n}\n\
         declare float @llvm.experimental.constrained.fmul.f32(float, float, metadata, metadata)\n\
         declare float @llvm.experimental.constrained.fadd.f32(float, float, metadata, metadata)\n\
         declare float @llvm.experimental.constrained.fdiv.f32(float, float, metadata, metadata)\n",
    );
    for mnemonic in ["fmul", "fadd", "fdiv"] {
        assert!(text.contains(mnemonic), "{mnemonic}: {text}");
    }
    assert!(!text.contains("bl\t"), "{text}");
}

mod support;

/// Constrained f32 and f64 `+ - * /` built and run under qemu: `(6*4+6)/4 -
/// (6-4) = 5.5`, times 4 is 22, per type.
#[test]
fn constrained_arithmetic_runs() {
    if let Some(said) = support::output("strict_fp_basic", "-O2") {
        assert_eq!(said, "22 22\n");
    }
}
