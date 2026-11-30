//! x86-32 -O3: a loop whose body already fills the registers keeps no pointer
//! induction variables (DEVIATE LSR-SPILL-PRICE). The soft-float add loop
//! stepped two pointers by 44 beside its counter and index, every one held in
//! a stack slot: x_sf_sub 42,196 clk against 38,807 without them (gcc 35,654).
//! Needs the Open Watcom tree (tools/ow-fetch.sh) and `LLRM_LLC`.

#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn a_loop_with_no_free_register_steps_no_pointer_by_the_row_size() {
    if !tools::needs("x86_32-wat") {
        return;
    }
    let llc = tools::llc();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("lsr-saturated-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let done = tools::cc("x86_32-wat")
        .env("LLRM_LLC", llc)
        .args(["-O3", "-w", "-S", "-march=i486", "-o"])
        .arg(dir.join("d.s"))
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/lsr_saturated_loop.c"))
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let asm = std::fs::read_to_string(dir.join("d.s")).unwrap();
    let steps = asm.lines().filter(|line| line.trim().ends_with(", 44") && line.trim().starts_with("add ")).count();
    assert_eq!(steps, 0, "the loop steps {steps} pointers by 44:\n{asm}");
}
