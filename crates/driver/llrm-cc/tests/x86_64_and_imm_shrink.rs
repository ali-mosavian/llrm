//! `(zext32 + 15) & 0x1fffffff0` at x86-64 -Os and -O2: the pin's
//! `shrinkAndImmediate` takes the mask as -16 (`and rax, -16`). Before it we
//! emitted `movabs rcx, 0x1fffffff0; and rcx, rax` (+6 B, 2 instructions).
//! Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

fn asm(level: &str) -> String {
    let dir = scratch::dir(&format!("and-imm-shrink{level}"));
    let out = dir.join("a.s");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-m64", "-fno-pic", level, "-w", "-S", "-o"])
        .arg(&out)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/and_imm_shrink.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(out).unwrap()
}

#[test]
fn a_mask_with_high_zeros_over_a_zero_extended_value_is_a_sign_extended_immediate() {
    for level in ["-Os", "-O2"] {
        let text = asm(level);
        assert!(!text.contains("movabs"), "{level}: mask materialised:\n{text}");
        assert!(text.contains("andq\t$-16") || text.contains("and\t") && text.contains("-16"), "{level}:\n{text}");
    }
}
