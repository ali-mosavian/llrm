//! C5 (the shortest-encoding register of equal ones) is held to -Os functions:
//! at -O2 its m64 QB bytes were +422 B over the pin with no clock measured.
//! `byte_multiply.c` at -O2 took `ebp` for a counter the pin gives `r9d`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

fn listing(level: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let dir = scratch::dir(&format!("c5-os-only-{level}"));
    let done = tools::cc("x86_64-linux")
        .env("LLRM_LLC", tools::llc())
        .args([level, "-w", "-S", "-fno-pic", "-fno-pie", "-o"])
        .arg(dir.join("d.s"))
        .arg(root.join("tests/run/c/byte_multiply.c"))
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    std::fs::read_to_string(dir.join("d.s")).unwrap()
}

#[test]
fn at_o2_the_register_is_the_pins_first_free_one() {
    let asm = listing("-O2");
    assert!(asm.contains("mov r9d, 252"), "the pin's pick is r9d:\n{asm}");
    assert!(!asm.contains("mov ebp, 252"), "C5 chose ebp at -O2:\n{asm}");
}

#[test]
fn at_os_the_shortest_encoding_is_taken() {
    let asm = listing("-Os");
    assert!(asm.contains("movzx ebp, sil"), "C5 takes ebp, which needs no REX byte:\n{asm}");
}
