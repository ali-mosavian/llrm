//! A vectorized early-exit scan was never unrolled: the cost model priced
//! neither `xor <16 x i1>` nor `llvm.vector.reduce.or.v16i1`, so the unroller
//! found "no size" for the loop (early_exit_index -O3: 18,552 instructions,
//! the pin's 15,623, which unrolls the scan by 3). Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

fn compares(level: &str) -> usize {
    let llc = tools::llc();
    let dir = scratch::dir("early-exit-unroll");
    let object = dir.join("a.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args([level, "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/early_exit_scan.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn"]).arg(&object).output().unwrap();
    String::from_utf8_lossy(&dump.stdout).matches("pcmpeqb").count()
}

#[test]
fn a_vector_early_exit_scan_is_unrolled_by_three_at_speed() {
    for level in ["-O2", "-O3"] {
        assert_eq!(compares(level), 3, "{level}: three 16-byte compares a trip");
    }
}
