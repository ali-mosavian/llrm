//! `selects_odd_sized_integers` is on for arm64: SROA now makes `i24`, `i40`,
//! `i48` and `i56` loads, stores and arithmetic. Each width, at every offset
//! 0..9 of a buffer (so some cross an 8-byte boundary), copies, extends and
//! adds the bytes the C semantics say, at each level, and writes no byte
//! beyond its width.

use std::process::Command;

#[path = "../../../driver/llrm-cc/tests/common/env_fault.rs"]
mod env_fault;

const WIDTHS: [u32; 4] = [24, 40, 48, 56];

fn module() -> String {
    let mut text = String::from(
        "target triple = \"aarch64-unknown-linux-gnu\"\n\
         target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n",
    );
    for w in WIDTHS {
        // A copy through an i64 local, as an inlined struct copy leaves it.
        text += &format!(
            "define void @copy{w}(ptr %p, ptr %q) {{\n  %s = alloca i64, align 8\n  %v = load i{w}, ptr %p, align 1\n  \
             store i{w} %v, ptr %s, align 8\n  %l = load i64, ptr %s, align 8\n  %t = trunc i64 %l to i{w}\n  \
             store i{w} %t, ptr %q, align 1\n  ret void\n}}\n\
             define i64 @zext{w}(ptr %p) {{\n  %v = load i{w}, ptr %p, align 1\n  %r = zext i{w} %v to i64\n  ret i64 %r\n}}\n\
             define i64 @sext{w}(ptr %p) {{\n  %v = load i{w}, ptr %p, align 1\n  %r = sext i{w} %v to i64\n  ret i64 %r\n}}\n\
             define void @add{w}(ptr %p, ptr %q, ptr %o) {{\n  %a = load i{w}, ptr %p, align 1\n  \
             %b = load i{w}, ptr %q, align 1\n  %r = add i{w} %a, %b\n  store i{w} %r, ptr %o, align 1\n  ret void\n}}\n"
        );
    }
    text
}

fn driver() -> String {
    let mut c = String::from("#include <stdint.h>\n#include <stdio.h>\n#include <string.h>\n");
    for w in WIDTHS {
        c += &format!(
            "void copy{w}(const void *, void *);\nint64_t zext{w}(const void *);\nint64_t sext{w}(const void *);\n\
             void add{w}(const void *, const void *, void *);\n"
        );
    }
    c += "static unsigned char fill(int i, int salt) { return (unsigned char)(i * 37 + salt * 91 + 0x8d); }\n\
          int main(void) {\n  int bad = 0;\n  for (int off = 0; off < 10; off++) {\n";
    for w in WIDTHS {
        let n = w / 8;
        c += &format!(
            "    {{\n      unsigned char a[32], b[32], d[32], e[32];\n      \
             for (int i = 0; i < 32; i++) {{ a[i] = fill(i, {n}); b[i] = fill(i, {n} + 7); d[i] = 0xEE; e[i] = 0xEE; }}\n      \
             copy{w}(a + off, d + off);\n      \
             for (int i = 0; i < 32; i++) {{ unsigned char want = (i >= off && i < off + {n}) ? a[i] : 0xEE; \
             if (d[i] != want) {{ printf(\"copy{w} off %d byte %d\\n\", off, i); bad = 1; }} }}\n      \
             uint64_t v = 0; memcpy(&v, a + off, {n});\n      \
             if ((uint64_t)zext{w}(a + off) != v) {{ printf(\"zext{w} off %d\\n\", off); bad = 1; }}\n      \
             int64_t s = (int64_t)(v << (64 - {w})) >> (64 - {w});\n      \
             if (sext{w}(a + off) != s) {{ printf(\"sext{w} off %d\\n\", off); bad = 1; }}\n      \
             uint64_t u = 0; memcpy(&u, b + off, {n}); uint64_t sum = (v + u) & ((1ull << {w}) - 1);\n      \
             add{w}(a + off, b + off, e + off);\n      \
             uint64_t got = 0; memcpy(&got, e + off, {n});\n      \
             for (int i = 0; i < 32; i++) if ((i < off || i >= off + {n}) && e[i] != 0xEE) {{ printf(\"add{w} wrote byte %d\\n\", i); bad = 1; }}\n      \
             if (got != sum) {{ printf(\"add{w} off %d\\n\", off); bad = 1; }}\n    }}\n"
        );
    }
    c += "  }\n  return bad;\n}\n";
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

/// A struct copy through a local kept its `alloca` and the stack stores (QB
/// strings.bas +1.07% against the pin) until arm64 said yes; the odd widths
/// SROA cuts now must still compute the same bytes as the C semantics.
#[test]
fn odd_width_accesses_compute_their_bytes_at_every_level() {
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
