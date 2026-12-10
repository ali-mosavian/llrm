//! `llvm.aarch64.neon.{ld,st}{2,3,4}` had no selection: a stride-3 byte store
//! vectorized by the planner was refused ("intrinsic call
//! llvm.aarch64.neon.st3.v16i8.p0"). Each count and lane type must move the
//! bytes a scalar interleave moves, at every level (the vectors travel
//! through the fixed run `v16..`).

use std::process::Command;

#[path = "../../../driver/llrm-cc/tests/common/env_fault.rs"]
mod env_fault;

/// (suffix of the intrinsic, IR vector type, element bytes, lanes)
const TYPES: [(&str, &str, usize, usize); 9] = [
    ("v8i8", "<8 x i8>", 1, 8),
    ("v16i8", "<16 x i8>", 1, 16),
    ("v4i16", "<4 x i16>", 2, 4),
    ("v8i16", "<8 x i16>", 2, 8),
    ("v2i32", "<2 x i32>", 4, 2),
    ("v4i32", "<4 x i32>", 4, 4),
    ("v2i64", "<2 x i64>", 8, 2),
    ("v4f32", "<4 x float>", 4, 4),
    ("v2f64", "<2 x double>", 8, 2),
];

fn module() -> String {
    let mut text = String::from(
        "target triple = \"aarch64-unknown-linux-gnu\"\n\
         target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n",
    );
    for (suffix, ty, bytes, lanes) in TYPES {
        let size = bytes * lanes;
        for n in 2..=4usize {
            let args = vec![ty; n].join(", ");
            let result = format!("{{ {args} }}");
            text += &format!("declare void @llvm.aarch64.neon.st{n}.{suffix}.p0({args}, ptr)\n");
            text += &format!("declare {result} @llvm.aarch64.neon.ld{n}.{suffix}.p0(ptr)\n");
            // st: N vectors read from `p`, one after the other, stored
            // interleaved at `q`.
            text += &format!("define void @st{n}_{suffix}(ptr %p, ptr %q) {{\n");
            for k in 0..n {
                text += &format!(
                    "  %a{k} = getelementptr i8, ptr %p, i64 {}\n  %v{k} = load {ty}, ptr %a{k}, align 1\n",
                    k * size
                );
            }
            let list: Vec<String> = (0..n).map(|k| format!("{ty} %v{k}")).collect();
            text += &format!(
                "  call void @llvm.aarch64.neon.st{n}.{suffix}.p0({}, ptr %q)\n  ret void\n}}\n",
                list.join(", ")
            );
            // ld: interleaved bytes at `p` into N vectors stored one after the
            // other at `q`.
            text += &format!(
                "define void @ld{n}_{suffix}(ptr %p, ptr %q) {{\n  %r = call {result} @llvm.aarch64.neon.ld{n}.{suffix}.p0(ptr %p)\n"
            );
            for k in 0..n {
                text += &format!(
                    "  %x{k} = extractvalue {result} %r, {k}\n  %b{k} = getelementptr i8, ptr %q, i64 {}\n  store {ty} %x{k}, ptr %b{k}, align 1\n",
                    k * size
                );
            }
            text += "  ret void\n}\n";
        }
    }
    text
}

fn driver() -> String {
    let mut c = String::from("#include <stdio.h>\n#include <string.h>\n");
    for (suffix, _, _, _) in TYPES {
        for n in 2..=4 {
            c += &format!("void st{n}_{suffix}(const void *, void *);\nvoid ld{n}_{suffix}(const void *, void *);\n");
        }
    }
    c += "static unsigned char fill(int i, int salt) { return (unsigned char)(i * 37 + salt * 91 + 0x8d); }\n\
          int main(void) {\n  int bad = 0;\n";
    for (suffix, _, bytes, lanes) in TYPES {
        let size = bytes * lanes;
        for n in 2..=4usize {
            let total = n * size;
            c += &format!(
                "  {{\n    unsigned char in[64], out[64], want[64];\n    \
                 for (int i = 0; i < 64; i++) {{ in[i] = fill(i, {n}); out[i] = 0xEE; want[i] = 0xEE; }}\n    \
                 for (int k = 0; k < {n}; k++) for (int i = 0; i < {lanes}; i++)\n      \
                 memcpy(want + (i * {n} + k) * {bytes}, in + k * {size} + i * {bytes}, {bytes});\n    \
                 st{n}_{suffix}(in, out);\n    \
                 if (memcmp(out, want, 64)) {{ printf(\"st{n}_{suffix}\\n\"); bad = 1; }}\n    \
                 for (int i = 0; i < 64; i++) {{ out[i] = 0xEE; want[i] = 0xEE; }}\n    \
                 for (int k = 0; k < {n}; k++) for (int i = 0; i < {lanes}; i++)\n      \
                 memcpy(want + k * {size} + i * {bytes}, in + (i * {n} + k) * {bytes}, {bytes});\n    \
                 ld{n}_{suffix}(in, out);\n    \
                 if (memcmp(out, want, 64)) {{ printf(\"ld{n}_{suffix}\\n\"); bad = 1; }}\n  }}\n    \
                 /* {total} bytes touched */\n"
            );
        }
    }
    c += "  return bad;\n}\n";
    c
}

fn run(command: &mut Command) -> String {
    let said = command.output().expect("the tool starts");
    assert!(
        said.status.success(),
        "{command:?}: {}{}",
        String::from_utf8_lossy(&said.stdout),
        String::from_utf8_lossy(&said.stderr)
    );
    String::from_utf8_lossy(&said.stdout).into_owned()
}

#[test]
fn structure_accesses_move_the_bytes_of_a_scalar_interleave_at_every_level() {
    for tool in ["aarch64-linux-gnu-gcc", "qemu-aarch64"] {
        if Command::new(tool).arg("--version").output().is_err() {
            env_fault::fail(env_fault::message(
                &format!("{tool} is missing"),
                "apt install gcc-aarch64-linux-gnu qemu-user",
            ));
        }
    }
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    let (ir, c, driver_object) = (dir.join("r.ll"), dir.join("d.c"), dir.join("d.o"));
    std::fs::write(&ir, module()).unwrap();
    std::fs::write(&c, driver()).unwrap();
    run(Command::new("aarch64-linux-gnu-gcc").args(["-O1", "-c", "-o"]).arg(&driver_object).arg(&c));
    for level in ["-O0", "-O1", "-O2", "-O3", "-Os"] {
        let (object, program) = (dir.join("r.o"), dir.join("r"));
        run(Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc")).args([level, "-o"]).arg(&object).arg(&ir));
        run(Command::new("aarch64-linux-gnu-gcc")
            .arg("-static")
            .arg("-o")
            .arg(&program)
            .arg(&object)
            .arg(&driver_object));
        let ran = Command::new("qemu-aarch64").arg(&program).output().expect("qemu starts");
        assert!(ran.status.success(), "{level}:\n{}", String::from_utf8_lossy(&ran.stdout));
    }
}
