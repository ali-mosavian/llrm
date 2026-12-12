//! `*pp = p + 1; return ext(*p);` at x86-64 -Os and -O2: the add whose source
//! lives on is a `lea rcx, [rax+1]`, as the pin's. A block ending in a tail
//! call counted the flags as live (the `jmp` had no effect), so we kept
//! `mov rcx, rax; inc rcx` (+2 B, 2 instructions); 9 QB modules had it.
//! Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

fn asm(level: &str) -> String {
    let dir = scratch::dir(&format!("tail-call-inc{level}"));
    let out = dir.join("a.s");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-m64", "-fno-pic", level, "-w", "-S", "-o"])
        .arg(&out)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/tail_call_inc_is_lea.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(out).unwrap()
}

#[test]
fn an_add_before_a_tail_call_is_a_lea_not_a_copy_and_inc() {
    for level in ["-Os", "-O2"] {
        let text = asm(level);
        assert!(!text.contains("inc rcx"), "{level}: copy and inc:\n{text}");
        assert!(text.contains("lea rcx, [rax+1]"), "{level}:\n{text}");
    }
}
