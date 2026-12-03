//! x86-64 -Os: a two-trip loop of a double that folds when unrolled stayed a
//! loop (138 B; gcc peels it to 19 B, float_in_place_update.c). The -Os unroll
//! trial (DEVIATE UNROLL-OS-TRIAL) is on at m64 and keeps the unroll where the
//! object is smaller. Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn a_two_trip_double_loop_that_folds_is_unrolled_at_x86_64_os() {
    let llc = tools::llc();
    let dir = scratch::dir("unroll-trial");
    let asm = dir.join("u.s");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-Os", "-w", "-S", "-o"])
        .arg(&asm)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/unroll_trial_os.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    assert!(!text.contains("divsd"), "the loop stayed rolled:\n{text}");
}

/// The unroll drops a 16 B constant table for 10 B more code: 98 B allocated
/// against 104 rolled, so it is kept. The pin is 129 (113 `.text` + 16
/// `.rodata.cst16`, `clang --target=x86_64-linux-gnu -Os -c` on this file).
/// A trial that weighs code alone put it back.
#[test]
fn an_unroll_that_drops_more_constants_than_the_code_it_adds_is_kept_at_x86_64_os() {
    let llc = tools::llc();
    let dir = scratch::dir("unroll-trial-code");
    let object = dir.join("u.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-Os", "-w", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/unroll_trial_constants.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let bytes = allocated_bytes(&object);
    assert!(bytes <= 98, "code and constants are {bytes} B, unrolled they are 98");
}

/// `.text*`, `.rodata*` and `.data*` of an object.
fn allocated_bytes(object: &Path) -> u32 {
    let sizes = std::process::Command::new("size").arg("-A").arg(object).output().unwrap();
    String::from_utf8_lossy(&sizes.stdout)
        .lines()
        .filter(|line| [".text", ".rodata", ".data"].iter().any(|name| line.starts_with(name)))
        .filter_map(|line| line.split_whitespace().nth(1)?.parse::<u32>().ok())
        .sum()
}
