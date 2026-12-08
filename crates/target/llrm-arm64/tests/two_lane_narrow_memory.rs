//! A load of `<2 x i8>` was refused (`CannotSelect("Load")`, which stopped
//! `memory_expansion.c` at -O3), and a store of `<2 x i8>` or `<2 x i16>`
//! (`CannotSelect("Store")`).

use std::process::Command;

const HEAD: &str = "target triple = \"aarch64-unknown-linux-gnu\"\n\
target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n";

#[test]
fn two_narrow_lanes_load_extended_and_store_truncated() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    let (ir, c, object, program) = (dir.join("r.ll"), dir.join("d.c"), dir.join("r.o"), dir.join("r"));
    let mut module = String::from(HEAD);
    let mut declared = String::from("#include <stdio.h>\n#include <stdint.h>\n#include <string.h>\n");
    let mut body = String::new();
    for (narrow, wide) in [(8, 16), (8, 32), (8, 64), (16, 32), (16, 64)] {
        let (small, big) = (format!("<2 x i{narrow}>"), format!("<2 x i{wide}>"));
        for (op, sign) in [("zext", "u"), ("sext", "")] {
            let name = format!("{op}_{narrow}_{wide}");
            module += &format!(
                "define void @{name}(ptr %p, ptr %o) {{\n  %a = load {small}, ptr %p, align 1\n  \
                 %x = {op} {small} %a to {big}\n  store {big} %x, ptr %o, align 1\n  ret void\n}}\n"
            );
            declared += &format!("void {name}(const void *, void *);\n");
            body += &format!(
                "  {{ {sign}int{narrow}_t x[2] = {{ -7, 93 }}; {sign}int{wide}_t r[2];\n    {name}(x, r);\n    \
                 if (r[0] != x[0] || r[1] != x[1]) {{ puts(\"{name}\"); bad = 1; }} }}\n"
            );
        }
        let name = format!("trunc_{wide}_{narrow}");
        module += &format!(
            "define void @{name}(ptr %p, ptr %o) {{\n  %a = load {big}, ptr %p, align 1\n  \
             %x = trunc {big} %a to {small}\n  store {small} %x, ptr %o, align 1\n  ret void\n}}\n"
        );
        declared += &format!("void {name}(const void *, void *);\n");
        // Guard bytes on both sides: only the two lanes are written.
        body += &format!(
            "  {{ uint{wide}_t x[2] = {{ 0x1234567, 0x7654321 }}; unsigned char r[8], want[8];\n    \
             uint{narrow}_t low[2] = {{ x[0], x[1] }};\n    memset(r, 0xee, 8); memset(want, 0xee, 8); \
             memcpy(want + 1, low, sizeof low);\n    {name}(x, r + 1);\n    \
             if (memcmp(r, want, 8)) {{ puts(\"{name}\"); bad = 1; }} }}\n"
        );
    }
    std::fs::write(&ir, module).unwrap();
    std::fs::write(&c, format!("{declared}int main(void) {{\n  int bad = 0;\n{body}  return bad;\n}}\n")).unwrap();
    for level in ["-O0", "-O2"] {
        let said = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
            .args([level, "-o"])
            .arg(&object)
            .arg(&ir)
            .output()
            .expect("llc starts");
        assert!(said.status.success(), "{level}: {}", String::from_utf8_lossy(&said.stderr));
        let said = Command::new("aarch64-linux-gnu-gcc")
            .args(["-O1", "-static", "-o"])
            .arg(&program)
            .arg(&c)
            .arg(&object)
            .output()
            .expect("aarch64-linux-gnu-gcc starts");
        assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
        let ran = Command::new("qemu-aarch64").arg(&program).output().expect("qemu-aarch64 starts");
        assert!(ran.status.success(), "{level}: {}", String::from_utf8_lossy(&ran.stdout));
    }
}
