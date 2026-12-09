//! A `select` of two vectors on one `i1` did not compile: `CannotSelect` for
//! 8- and 16-bit lanes (the mask's lane was selected in the lane's own type,
//! after types were legal), and `Unsupported` for a vector wider than a
//! register or of three lanes (no split or widening of the node).

use std::process::Command;

const HEAD: &str = "target triple = \"aarch64-unknown-linux-gnu\"\n\
target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n";

/// `(lane type, lane bytes, lanes)`.
const CASES: [(&str, usize, usize); 17] = [
    ("i8", 1, 2),
    ("i16", 2, 2),
    ("i8", 1, 8),
    ("i8", 1, 16),
    ("i16", 2, 4),
    ("i16", 2, 8),
    ("i32", 4, 2),
    ("i32", 4, 4),
    ("i64", 8, 2),
    ("float", 4, 2),
    ("float", 4, 4),
    ("double", 8, 2),
    ("i32", 4, 3),
    ("i32", 4, 8),
    ("i16", 2, 16),
    ("i64", 8, 4),
    ("double", 8, 4),
];

fn module() -> String {
    let mut text = String::from(HEAD);
    for (at, &(ty, _, lanes)) in CASES.iter().enumerate() {
        let v = format!("<{lanes} x {ty}>");
        text += &format!(
            "define void @s{at}(i32 %c, ptr %p, ptr %q, ptr %o) {{\n  %b = icmp ne i32 %c, 0\n  \
             %x = load {v}, ptr %p, align 16\n  %y = load {v}, ptr %q, align 16\n  \
             %r = select i1 %b, {v} %x, {v} %y\n  store {v} %r, ptr %o, align 16\n  ret void\n}}\n"
        );
    }
    text
}

fn run_command(command: &mut Command) {
    let said = command.output().expect("the tool starts");
    assert!(
        said.status.success(),
        "{command:?}: {}{}",
        String::from_utf8_lossy(&said.stdout),
        String::from_utf8_lossy(&said.stderr)
    );
}

/// Every select compiles, and run under qemu stores the arm the condition
/// names. A missing cross gcc or qemu is an environment fault, as the other
/// arm64 tests report it; a failed link or run fails.
#[test]
fn a_select_of_vectors_stores_the_arm_its_condition_names() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    let (ir, c, object, program) = (dir.join("r.ll"), dir.join("d.c"), dir.join("r.o"), dir.join("r"));
    std::fs::write(&ir, module()).unwrap();
    run_command(Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc")).args(["-O1", "-o"]).arg(&object).arg(&ir));
    for (tool, package) in [("aarch64-linux-gnu-gcc", "gcc-aarch64-linux-gnu"), ("qemu-aarch64", "qemu-user")] {
        if Command::new(tool).arg("--version").output().is_err() {
            panic!("environment fault: {tool} is missing; build it with `apt install {package}`");
        }
    }
    let mut driver = String::from("#include <stdio.h>\n#include <string.h>\n");
    let mut checks = String::new();
    for (at, &(_, size, lanes)) in CASES.iter().enumerate() {
        driver += &format!("void s{at}(int, const void *, const void *, void *);\n");
        let bytes = size * lanes;
        checks += &format!(
            "  for (int c = 0; c < 2; c++) {{\n    memset(o, 0, sizeof o); s{at}(c, x, y, o);\n    \
             if (memcmp(o, c ? x : y, {bytes})) {{ printf(\"s{at} c=%d\\n\", c); bad = 1; }}\n  }}\n"
        );
    }
    driver += "int main(void) {\n  int bad = 0;\n  _Alignas(16) unsigned char x[32], y[32], o[32];\n  \
               for (int i = 0; i < 32; i++) { x[i] = i + 1; y[i] = i + 101; }\n";
    driver += &checks;
    driver += "  return bad;\n}\n";
    std::fs::write(&c, driver).unwrap();
    run_command(Command::new("aarch64-linux-gnu-gcc").arg("-static").arg(&c).arg(&object).arg("-o").arg(&program));
    run_command(Command::new("qemu-aarch64").arg(&program));
}
