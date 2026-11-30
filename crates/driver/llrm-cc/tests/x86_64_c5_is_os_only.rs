//! C5 (the shortest-encoding register of equal ones) is held to -Os functions:
//! at -O2 its m64 QB bytes were +422 B over the pin with no clock measured.
//! `byte_multiply.c` at -O2 took `ebp` for a counter the pin gives `r9d`.

#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::Path;
use std::process::Command;

fn listing(level: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("c5-os-only-{level}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let done = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "x86_64-linux")
        .env(
            "LLRM_LLC",
            std::env::var_os("LLRM_LLC").unwrap_or_else(|| target_dir::of(&root).join("release/llrm-llc").into()),
        )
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
