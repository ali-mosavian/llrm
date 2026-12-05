//! A power-of-two vector with no `MVT` (`<64 x i32>`, `<64 x i64>`: the pin's
//! `MVT` list has them, ours stops at `v32i64`) was typed `WidenVector` to
//! itself and refused ("vector with no register class"): `int a[]` summed
//! into a `long` over 64 constant lanes failed at -O3. `getTypeConversion`
//! splits it.

use std::process::Command;

const HEAD: &str = "target triple = \"aarch64-unknown-linux-gnu\"\n\
target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n";

/// `(extension, source lane bits, lanes, sum lane bits)`: the sum of the
/// extended lanes, every one with a vector that has no `MVT` at the source or
/// the sum.
const CASES: [(&str, u32, u32, u32); 8] = [
    ("sext", 32, 64, 64),
    ("zext", 32, 64, 64),
    ("sext", 16, 64, 64),
    ("zext", 8, 64, 32),
    ("sext", 8, 64, 64),
    ("sext", 32, 128, 64),
    ("zext", 16, 256, 32),
    ("sext", 32, 16, 64),
];

fn name(
    extension: &str,
    src: u32,
    lanes: u32,
    dst: u32,
) -> String {
    format!("{extension}_{lanes}x{src}_to_{dst}")
}

fn module() -> String {
    let mut text = String::from(HEAD);
    let mut declared = std::collections::BTreeSet::new();
    for &(extension, src, lanes, dst) in &CASES {
        let name = name(extension, src, lanes, dst);
        text += &format!(
            "define i{dst} @{name}(ptr %p) {{\n  %x = load <{lanes} x i{src}>, ptr %p, align 4\n  \
             %e = {extension} <{lanes} x i{src}> %x to <{lanes} x i{dst}>\n  \
             %r = call i{dst} @llvm.vector.reduce.add.v{lanes}i{dst}(<{lanes} x i{dst}> %e)\n  ret i{dst} %r\n}}\n"
        );
        declared.insert(format!("declare i{dst} @llvm.vector.reduce.add.v{lanes}i{dst}(<{lanes} x i{dst}>)\n"));
    }
    text + &declared.into_iter().collect::<String>()
}

fn run_command(command: &mut Command) {
    let said = command.output().expect("the tool starts");
    assert!(said.status.success(), "{command:?}: {}", String::from_utf8_lossy(&said.stderr));
}

/// Every shape compiles, and run under qemu returns what the scalar loop
/// returns. Skipped without the cross gcc and qemu (the compile still runs).
#[test]
fn a_sum_of_extended_lanes_over_a_vector_with_no_mvt_matches_the_scalar_loop() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    let (ir, object, c, driver_object, program) =
        (dir.join("r.ll"), dir.join("r.o"), dir.join("d.c"), dir.join("d.o"), dir.join("r"));
    std::fs::write(&ir, module()).unwrap();
    run_command(Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc")).args(["-O2", "-o"]).arg(&object).arg(&ir));
    let tools =
        ["aarch64-linux-gnu-gcc", "qemu-aarch64"].iter().all(|t| Command::new(t).arg("--version").output().is_ok());
    if !tools {
        eprintln!("skipped the run: needs aarch64-linux-gnu-gcc and qemu-aarch64");
        return;
    }
    let mut driver = String::from("#include <stdint.h>\n#include <stdio.h>\n");
    let mut checks = String::new();
    for &(extension, src, lanes, dst) in &CASES {
        let name = name(extension, src, lanes, dst);
        let (sign, dst_sign) = if extension == "sext" { ("", "") } else { ("u", "u") };
        driver += &format!("{dst_sign}int{dst}_t {name}(const void *);\n");
        checks += &format!(
            "    {{ const {sign}int{src}_t *v = (const {sign}int{src}_t *)buf; {dst_sign}int{dst}_t acc = 0;\n      \
             for (int i = 0; i < {lanes}; i++) acc += ({dst_sign}int{dst}_t)v[i];\n      \
             if ({name}(buf) != acc) {{ printf(\"{name} seed %d\\n\", seed); bad = 1; }} }}\n"
        );
    }
    driver += "int main(void) {\n  int bad = 0;\n  _Alignas(16) uint8_t buf[1024];\n  for (int seed = 0; seed < 40; seed++) {\n    \
               uint32_t x = 12345u + seed * 2654435761u;\n    for (int i = 0; i < 1024; i++) {\n      x = x * 1664525u + 1013904223u;\n      \
               buf[i] = seed == 37 ? 0xff : seed == 38 ? 0x80 : seed == 39 ? 0x7f : (uint8_t)(x >> 24);\n    }\n";
    driver += &checks;
    driver += "  }\n  return bad;\n}\n";
    std::fs::write(&c, driver).unwrap();
    run_command(Command::new("aarch64-linux-gnu-gcc").args(["-O1", "-c", "-o"]).arg(&driver_object).arg(&c));
    run_command(
        Command::new("aarch64-linux-gnu-gcc").arg("-static").arg("-o").arg(&program).arg(&object).arg(&driver_object),
    );
    let ran = Command::new("qemu-aarch64").arg(&program).output().expect("qemu starts");
    assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stdout));
}
