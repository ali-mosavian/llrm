//! The forms the SLP vectorizer's `<2 x float>` code selects had no encoding:
//! `bench/stft_single` -O2 stopped at "machine opcode ST1i32_POST has no arm64
//! instruction yet", then at `FMLAv2i32_indexed`.

use std::process::Command;

const IR: &str = r#"target triple = "aarch64-unknown-linux-gnu"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
declare <2 x float> @llvm.fmuladd.v2f32(<2 x float>, <2 x float>, <2 x float>)

define void @lanes(ptr %p, ptr %o) {
entry:
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %next, %loop ]
  %from = getelementptr <2 x float>, ptr %p, i64 %i
  %v = load <2 x float>, ptr %from, align 8
  %high = extractelement <2 x float> %v, i64 1
  %to = getelementptr float, ptr %o, i64 %i
  store float %high, ptr %to, align 4
  %next = add i64 %i, 1
  %done = icmp eq i64 %next, 8
  br i1 %done, label %exit, label %loop
exit:
  ret void
}

define void @by_element(ptr %p, ptr %o) {
  %a = load <2 x float>, ptr %p, align 8
  %bp = getelementptr <2 x float>, ptr %p, i64 1
  %b = load <2 x float>, ptr %bp, align 8
  %cp = getelementptr <2 x float>, ptr %p, i64 2
  %c = load <2 x float>, ptr %cp, align 8
  %s = shufflevector <2 x float> %b, <2 x float> poison, <2 x i32> <i32 1, i32 1>
  %mul = fmul <2 x float> %a, %s
  %add = call <2 x float> @llvm.fmuladd.v2f32(<2 x float> %a, <2 x float> %s, <2 x float> %c)
  %neg = fneg <2 x float> %a
  %sub = call <2 x float> @llvm.fmuladd.v2f32(<2 x float> %neg, <2 x float> %s, <2 x float> %c)
  store <2 x float> %mul, ptr %o, align 8
  %o1 = getelementptr <2 x float>, ptr %o, i64 1
  store <2 x float> %add, ptr %o1, align 8
  %o2 = getelementptr <2 x float>, ptr %o, i64 2
  store <2 x float> %sub, ptr %o2, align 8
  ret void
}
"#;

const DRIVER: &str = r#"#include <stdio.h>
void lanes(const float *, float *);
void by_element(const float *, float *);
int main(void) {
  _Alignas(16) float in[16], out[8], six[6];
  for (int i = 0; i < 16; i++) in[i] = i + 1;
  lanes(in, out);
  for (int i = 0; i < 8; i++) if (out[i] != in[2 * i + 1]) { printf("lanes %d\n", i); return 1; }
  by_element(in, six);
  for (int i = 0; i < 2; i++) {
    float a = in[i], s = in[3], c = in[4 + i];
    if (six[i] != a * s || six[2 + i] != a * s + c || six[4 + i] != c - a * s) { printf("by element %d\n", i); return 1; }
  }
  return 0;
}
"#;

fn run_command(command: &mut Command) {
    let said = command.output().expect("the tool starts");
    assert!(said.status.success(), "{command:?}: {}", String::from_utf8_lossy(&said.stderr));
}

/// The two functions compile to the post-indexed lane store and the by-element
/// forms, and under qemu give what the C says. The run is skipped without the
/// cross gcc and qemu.
#[test]
fn a_two_lane_float_vector_is_stored_by_lane_and_multiplied_by_element() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    let (ir, asm, object, c, program) =
        (dir.join("r.ll"), dir.join("r.s"), dir.join("r.o"), dir.join("d.c"), dir.join("r"));
    std::fs::write(&ir, IR).unwrap();
    std::fs::write(&c, DRIVER).unwrap();
    let llc = env!("CARGO_BIN_EXE_llrm-arm64-llc");
    run_command(Command::new(llc).args(["-O2", "-S", "-o"]).arg(&asm).arg(&ir));
    let asm = std::fs::read_to_string(&asm).unwrap();
    for form in ["}[1], [x", "], #4", ".2s, v", "fmla v", "fmls v"] {
        assert!(asm.contains(form), "{form}:\n{asm}");
    }
    run_command(Command::new(llc).args(["-O2", "-o"]).arg(&object).arg(&ir));
    if !["aarch64-linux-gnu-gcc", "qemu-aarch64"].iter().all(|t| Command::new(t).arg("--version").output().is_ok()) {
        eprintln!("skipped the run: needs aarch64-linux-gnu-gcc and qemu-aarch64");
        return;
    }
    run_command(Command::new("aarch64-linux-gnu-gcc").arg("-static").arg("-o").arg(&program).arg(&c).arg(&object));
    let ran = Command::new("qemu-aarch64").arg(&program).output().expect("qemu starts");
    assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stdout));
}
