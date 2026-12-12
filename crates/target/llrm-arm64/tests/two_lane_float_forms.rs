//! The forms the SLP vectorizer's `<2 x float>` code selects had no encoding:
//! `bench/stft_single` -O2 stopped at "machine opcode ST1i32_POST has no arm64
//! instruction yet", then at `FMLAv2i32_indexed`.

use std::process::Command;

const HEAD: &str = "target triple = \"aarch64-unknown-linux-gnu\"\n\
target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n";

const LANES_IR: &str = r#"
define void @lanes(ptr %p, ptr %o, i64 %n) {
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
  %done = icmp eq i64 %next, %n
  br i1 %done, label %exit, label %loop
exit:
  ret void
}
"#;

const ELEMENT_IR: &str = r#"
declare <2 x float> @llvm.fmuladd.v2f32(<2 x float>, <2 x float>, <2 x float>)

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

const LANES_C: &str = r#"#include <stdio.h>
void lanes(const float *, float *, long);
int main(void) {
  _Alignas(16) float in[16], out[8];
  for (int i = 0; i < 16; i++) in[i] = i + 1;
  lanes(in, out, 8);
  for (int i = 0; i < 8; i++) if (out[i] != in[2 * i + 1]) { printf("lanes %d\n", i); return 1; }
  return 0;
}
"#;

const ELEMENT_C: &str = r#"#include <stdio.h>
void by_element(const float *, float *);
int main(void) {
  _Alignas(16) float in[6], six[6];
  for (int i = 0; i < 6; i++) in[i] = i + 1;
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

/// The assembly of `ir`, after its object has run under qemu against `driver`.
/// The run is skipped without the cross gcc and qemu.
fn compiled_and_run(
    ir: &str,
    driver: &str,
) -> String {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    let (input, asm, object, c, program) =
        (dir.join("r.ll"), dir.join("r.s"), dir.join("r.o"), dir.join("d.c"), dir.join("r"));
    std::fs::write(&input, format!("{HEAD}{ir}")).unwrap();
    std::fs::write(&c, driver).unwrap();
    let llc = env!("CARGO_BIN_EXE_llrm-arm64-llc");
    run_command(Command::new(llc).args(["-O2", "-S", "-o"]).arg(&asm).arg(&input));
    run_command(Command::new(llc).args(["-O2", "-o"]).arg(&object).arg(&input));
    if ["aarch64-linux-gnu-gcc", "qemu-aarch64"].iter().all(|t| Command::new(t).arg("--version").output().is_ok()) {
        run_command(Command::new("aarch64-linux-gnu-gcc").arg("-static").arg("-o").arg(&program).arg(&c).arg(&object));
        let ran = Command::new("qemu-aarch64").arg(&program).output().expect("qemu starts");
        assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stdout));
    } else {
        eprintln!("skipped the run: needs aarch64-linux-gnu-gcc and qemu-aarch64");
    }
    std::fs::read_to_string(&asm).unwrap()
}

/// `st1 { v.s }[1], [x], #4`: lane 1 stored and the pointer stepped in one. The
/// trip count is unknown: the pin fully unrolls a count of 8 (-O2), no loop
/// left.
#[test]
fn a_high_lane_stored_in_a_loop_is_a_post_indexed_st1() {
    let asm = compiled_and_run(LANES_IR, LANES_C);
    assert!(asm.lines().any(|l| l.contains("st1") && l.contains(".s }[1], [x") && l.ends_with("], #4")), "{asm}");
}

/// `fmul`, `fmla` and `fmls` of two lanes by one lane of a register, as the
/// pin's `llc -O2` selects them.
#[test]
fn two_float_lanes_multiplied_by_a_lane_use_the_by_element_forms() {
    let asm = compiled_and_run(ELEMENT_IR, ELEMENT_C);
    for name in ["fmul", "fmla", "fmls"] {
        assert!(asm.lines().any(|l| l.contains(name) && l.contains(".2s, v") && l.contains(".s[")), "{name}:\n{asm}");
    }
}
