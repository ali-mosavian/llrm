//! A `shufflevector` no arm64 permute or `DUP` matches was refused
//! (`Legalize("custom lowering of VectorShuffle")`): the target recorded every
//! declined custom lowering as a failure, so the legalizer's expansion was
//! thrown away. `bench/stft_single` did not compile at -O2 and -O3 once the SLP
//! vectorizer swapped the two lanes of a `<2 x float>`. A shift by a vector
//! of amounts, declined the same way, was refused too.

use std::process::Command;

const HEAD: &str = "target triple = \"aarch64-unknown-linux-gnu\"\n\
target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n";

/// `(lane type, lane bytes, input lanes, mask)`; `-1` is a poison lane. None is
/// a zip, unzip, transpose or a splat `DUPLANE` takes.
const CASES: [(&str, usize, usize, &[i32]); 9] = [
    ("float", 4, 2, &[1, 0]),
    ("float", 4, 2, &[1, 1]),
    ("i32", 4, 4, &[3, 2, 1, 0]),
    ("float", 4, 4, &[5, -1, 0, 3]),
    ("i64", 8, 2, &[1, 0]),
    ("double", 8, 2, &[1, 2]),
    ("i16", 2, 8, &[7, 6, 13, 4, -1, 2, 9, 0]),
    ("i8", 1, 8, &[7, 6, 5, 4, 3, 2, 1, 8]),
    ("i8", 1, 16, &[15, 30, 13, 28, 11, 26, 9, 24, 7, 22, 5, 20, 3, 18, 1, 16]),
];

/// `(name, instruction, C operator, C signedness)`.
const SHIFTS: [(&str, &str, &str, &str); 3] =
    [("shl", "shl", "<<", "unsigned"), ("lshr", "lshr", ">>", "unsigned"), ("ashr", "ashr", ">>", "signed")];

fn module() -> String {
    let mut text = String::from(HEAD);
    text += "declare double @llvm.copysign.f64(double, double)\n\
             define void @sign(ptr %p, ptr %q, ptr %o) {\n  %x = load double, ptr %p\n  %y = load double, ptr %q\n  \
             %r = call double @llvm.copysign.f64(double %x, double %y)\n  store double %r, ptr %o\n  ret void\n}\n";
    for (name, op, ..) in SHIFTS {
        text += &format!(
            "define void @{name}(ptr %p, ptr %q, ptr %o) {{\n  %x = load <4 x i32>, ptr %p, align 16\n  \
             %y = load <4 x i32>, ptr %q, align 16\n  %r = {op} <4 x i32> %x, %y\n  \
             store <4 x i32> %r, ptr %o, align 16\n  ret void\n}}\n"
        );
    }
    for (at, &(ty, _, lanes, mask)) in CASES.iter().enumerate() {
        let picks: Vec<String> =
            mask.iter().map(|&m| if m < 0 { "i32 poison".into() } else { format!("i32 {m}") }).collect();
        let (n, picks) = (mask.len(), picks.join(", "));
        text += &format!(
            "define void @s{at}(ptr %p, ptr %q, ptr %o) {{\n  %x = load <{lanes} x {ty}>, ptr %p, align 16\n  \
             %y = load <{lanes} x {ty}>, ptr %q, align 16\n  \
             %r = shufflevector <{lanes} x {ty}> %x, <{lanes} x {ty}> %y, <{n} x i32> <{picks}>\n  \
             store <{n} x {ty}> %r, ptr %o, align 16\n  ret void\n}}\n"
        );
    }
    text
}

fn run_command(command: &mut Command) {
    let said = command.output().expect("the tool starts");
    assert!(said.status.success(), "{command:?}: {}", String::from_utf8_lossy(&said.stderr));
}

/// Every shuffle compiles, and run under qemu stores the lanes its mask names.
/// Skipped without the cross gcc and qemu (the compile still runs).
#[test]
fn a_shuffle_no_permute_matches_is_expanded_to_its_lanes() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    let (ir, c, driver_object, program) = (dir.join("r.ll"), dir.join("d.c"), dir.join("d.o"), dir.join("r"));
    std::fs::write(&ir, module()).unwrap();
    let tools =
        ["aarch64-linux-gnu-gcc", "qemu-aarch64"].iter().all(|t| Command::new(t).arg("--version").output().is_ok());
    let mut driver = String::from("#include <stdio.h>\n#include <string.h>\n");
    let mut checks = String::new();
    for (at, &(_, size, lanes, mask)) in CASES.iter().enumerate() {
        driver += &format!("void s{at}(const void *, const void *, void *);\n");
        for (lane, &pick) in mask.iter().enumerate().filter(|(_, pick)| **pick >= 0) {
            let (input, from) =
                if (pick as usize) < lanes { ("x", pick as usize) } else { ("y", pick as usize - lanes) };
            checks += &format!(
                "  s{at}(x, y, o);\n  if (memcmp(o + {}, {input} + {}, {size})) {{ puts(\"s{at} lane {lane}\"); bad = 1; }}\n",
                lane * size,
                from * size
            );
        }
    }
    driver += "int main(void) {\n  int bad = 0;\n  _Alignas(16) unsigned char x[16], y[16], o[16];\n  \
               for (int i = 0; i < 16; i++) { x[i] = i + 1; y[i] = i + 101; }\n";
    driver += &checks;
    for (name, _, c_op, sign) in SHIFTS {
        driver = driver.replacen("int main", &format!("void {name}(const void *, const void *, void *);\nint main"), 1);
        driver += &format!(
            "  {{ _Alignas(16) {sign} v[4] = {{0x80000001u, 0xfedcba98u, 7, 0x40000000}}, r[4];\n    \
             _Alignas(16) int by[4] = {{1, 4, 0, 31}};\n    {name}(v, by, r);\n    \
             for (int i = 0; i < 4; i++) if (r[i] != ({sign})(v[i] {c_op} by[i])) {{ puts(\"{name}\"); bad = 1; }} }}\n"
        );
    }
    driver = driver.replacen("int main", "void sign(const double *, const double *, double *);\nint main", 1);
    driver += "  { double a[3] = {2.5, -2.5, 0.0}, r;\n    for (int i = 0; i < 3; i++) { sign(a + i, a + 1, &r); if (!__builtin_signbit(r) || __builtin_fabs(r) != __builtin_fabs(a[i])) { puts(\"copysign\"); bad = 1; } } }\n";
    driver += "  return bad;\n}\n";
    std::fs::write(&c, driver).unwrap();
    if tools {
        run_command(Command::new("aarch64-linux-gnu-gcc").args(["-O1", "-c", "-o"]).arg(&driver_object).arg(&c));
    } else {
        eprintln!("skipped the run: needs aarch64-linux-gnu-gcc and qemu-aarch64");
    }
    for level in ["-O0", "-O2"] {
        let object = dir.join("r.o");
        run_command(Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc")).args([level, "-o"]).arg(&object).arg(&ir));
        if tools {
            run_command(
                Command::new("aarch64-linux-gnu-gcc")
                    .arg("-static")
                    .arg("-o")
                    .arg(&program)
                    .arg(&object)
                    .arg(&driver_object),
            );
            let ran = Command::new("qemu-aarch64").arg(&program).output().expect("qemu starts");
            assert!(ran.status.success(), "{level}: {}", String::from_utf8_lossy(&ran.stdout));
        }
    }
}
