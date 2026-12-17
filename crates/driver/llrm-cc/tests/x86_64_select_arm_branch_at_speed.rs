//! `c ? x >> 29 : x` (64-bit) and `c ? -x : x` at x86-64 -O2: a select whose
//! arm is one operation on its other operand is a branch around it, not a
//! `cmov` after a copy and the operation on both outcomes (div_constants_short
//! -O2 left the 64-bit one a `cmov` while its 32-bit neighbour became a branch:
//! +6.8K instructions:u; `single` -3.8% from the same form). Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

fn asm(level: &str) -> String {
    let dir = scratch::dir(&format!("select-arm-branch{level}"));
    let out = dir.join("a.s");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-m64", "-fno-pic", level, "-w", "-S", "-o"])
        .arg(&out)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/select_arm_branch_o2.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(out).unwrap()
}

#[test]
fn a_select_arm_on_the_other_operand_is_a_branch_at_speed() {
    let text = asm("-O2");
    assert!(!text.contains("cmov"), "a cmov after both operands:\n{text}");
}

#[test]
fn a_select_arm_on_the_other_operand_is_still_a_cmov_at_size() {
    let text = asm("-Os");
    assert!(text.contains("cmov"), "-Os left the cmov form:\n{text}");
}
