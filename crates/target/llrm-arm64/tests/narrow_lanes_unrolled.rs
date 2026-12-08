//! A shift by a vector of amounts, a division or a remainder of 8 or 16-bit
//! lanes was refused (`CannotSelect("ScalarToVector")`, `"InsertVectorElt"`):
//! unrolled after type legalization, the lanes kept their illegal type.

use std::process::Command;

const HEAD: &str = "target triple = \"aarch64-unknown-linux-gnu\"\n\
target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n";

/// `(instruction, C operator, signed operands)`.
const OPS: [(&str, &str, bool); 7] = [
    ("shl", "<<", false),
    ("lshr", ">>", false),
    ("ashr", ">>", true),
    ("sdiv", "/", true),
    ("udiv", "/", false),
    ("srem", "%", true),
    ("urem", "%", false),
];

/// `(lane bits, lanes)`: both widths of both illegal lane types.
const TYPES: [(u32, u32); 4] = [(8, 8), (8, 16), (16, 4), (16, 8)];

#[test]
fn a_narrow_lane_operation_is_unrolled_in_the_wider_type() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    let (ir, c, program) = (dir.join("r.ll"), dir.join("d.c"), dir.join("r"));
    let mut module = String::from(HEAD);
    let mut declared = String::from("#include <stdio.h>\n#include <stdint.h>\n");
    let mut body = String::new();
    for (op, c_op, signed) in OPS {
        for (bits, lanes) in TYPES {
            let (name, ty) = (format!("{op}_{lanes}_{bits}"), format!("<{lanes} x i{bits}>"));
            module += &format!(
                "define void @{name}(ptr %p, ptr %q, ptr %o) {{\n  %x = load {ty}, ptr %p, align 16\n  \
                 %y = load {ty}, ptr %q, align 16\n  %r = {op} {ty} %x, %y\n  \
                 store {ty} %r, ptr %o, align 16\n  ret void\n}}\n"
            );
            declared += &format!("void {name}(const void *, const void *, void *);\n");
            let lane = format!("{}int{bits}_t", if signed { "" } else { "u" });
            // High bits set in every value, so a missing extension shows; a
            // shift amount below the lane's width, a divisor not 0 or -1.
            let by = if op.ends_with("shr") || op == "shl" {
                format!("i % {bits}")
            } else {
                "(i & 1 ? -3 - i : 3 + i)".into()
            };
            body += &format!(
                "  {{ _Alignas(16) {lane} x[{lanes}], y[{lanes}], r[{lanes}];\n    \
                 for (int i = 0; i < {lanes}; i++) {{ x[i] = (i & 2 ? 0x7b - i : -7 - 13 * i); y[i] = {by}; }}\n    \
                 {name}(x, y, r);\n    for (int i = 0; i < {lanes}; i++)\n      \
                 if (r[i] != ({lane})(x[i] {c_op} y[i])) {{ printf(\"{name} lane %d\\n\", i); bad = 1; }} }}\n"
            );
        }
    }
    std::fs::write(&ir, module).unwrap();
    std::fs::write(&c, format!("{declared}int main(void) {{\n  int bad = 0;\n{body}  return bad;\n}}\n")).unwrap();
    let tools =
        ["aarch64-linux-gnu-gcc", "qemu-aarch64"].iter().all(|t| Command::new(t).arg("--version").output().is_ok());
    for level in ["-O0", "-O2"] {
        let object = dir.join("r.o");
        let said = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
            .args([level, "-o"])
            .arg(&object)
            .arg(&ir)
            .output()
            .expect("llc starts");
        assert!(said.status.success(), "{level}: {}", String::from_utf8_lossy(&said.stderr));
        if !tools {
            eprintln!("skipped the run: needs aarch64-linux-gnu-gcc and qemu-aarch64");
            continue;
        }
        let said = Command::new("aarch64-linux-gnu-gcc")
            .args(["-O1", "-static", "-o"])
            .arg(&program)
            .arg(&c)
            .arg(&object)
            .output()
            .expect("gcc starts");
        assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
        let ran = Command::new("qemu-aarch64").arg(&program).output().expect("qemu starts");
        assert!(ran.status.success(), "{level}: {}", String::from_utf8_lossy(&ran.stdout));
    }
}
