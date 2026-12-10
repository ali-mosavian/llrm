//! `a / b` and `a % b` of 64-bit operands on a hosted 32-bit object. The
//! target said it had a divide returning both, so `DivRemPairs` kept the pair
//! and the object called `__divdi3` and `__moddi3` (4 libgcc calls for the
//! signed and unsigned pairs; int64_divmod_edges ran 7% more instructions
//! than the pin). The pin has none: one call and a multiply-subtract each.
//! Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

fn calls(level: &str) -> (usize, usize) {
    let dir = scratch::dir(&format!("x86-32-wide-remainder-pair-{level}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let object = dir.join("a.o");
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", tools::llc())
        .args([level, "-w", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/m32_wide_remainder_pair.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dump =
        Command::new("objdump").args(["-dr", "--no-show-raw-insn", "-M", "intel"]).arg(&object).output().unwrap();
    let listing = String::from_utf8_lossy(&dump.stdout);
    let count = |name: &str| listing.lines().filter(|line| line.contains(name)).count();
    (count("__divdi3") + count("__udivdi3"), count("__moddi3") + count("__umoddi3"))
}

#[test]
fn a_hosted_wide_remainder_is_the_quotient_less_a_product() {
    assert_eq!(calls("-O2"), (2, 0));
}

/// -Os keeps the two calls: fewer bytes than the multiply and subtract (DR1).
#[test]
fn a_size_build_keeps_the_pairs_two_calls() {
    assert_eq!(calls("-Os"), (2, 2));
}
