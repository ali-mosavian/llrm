//! Parameters that shift one argument register up (`f(s, t, p, o)` calls
//! `probe(s, "PRINT ", t, p, o)`) at x86-64 -Os and -O2: the pin copies them
//! out of their registers last first (`mov r8, rcx; mov ecx, edx; mov rdx,
//! rsi`). We copied in parameter order, so each target register was still held
//! and the values went through rax, r8d and r9 first (8 instructions, not 5;
//! QB `debug.o` +20 B). Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

fn asm(level: &str) -> String {
    let dir = scratch::dir(&format!("entry-copy-chain{level}"));
    let out = dir.join("a.s");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-m64", "-fno-pic", level, "-w", "-S", "-o"])
        .arg(&out)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/entry_copy_chain.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(out).unwrap()
}

#[test]
fn shifted_parameters_move_straight_into_their_argument_registers() {
    for level in ["-Os", "-O2"] {
        let text = asm(level);
        for want in ["mov r8, rcx", "mov ecx, edx", "mov rdx, rsi"] {
            assert!(text.contains(want), "{level}: no `{want}`:\n{text}");
        }
        assert!(!text.contains("mov rax, rsi"), "{level}: through a temporary:\n{text}");
    }
}
