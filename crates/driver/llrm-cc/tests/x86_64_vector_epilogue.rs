//! The remainder of a vector loop was never widened on x86-64: a 700-trip byte
//! loop (VF 16, IC 2) left 28 scalar trips, unrolled to 28 `movzbl` + `xor` +
//! `mov` (memory_expansion -O3 196,340 B against the pin's 161,516; the pin
//! widens them, 7 vectors of 4 bytes). Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

fn disassembly(level: &str) -> String {
    let llc = tools::llc();
    let dir = scratch::dir("vector-epilogue");
    let object = dir.join("a.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args([level, "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/vector_epilogue.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn"]).arg(&object).output().unwrap();
    String::from_utf8_lossy(&dump.stdout).into_owned()
}

#[test]
fn the_remainder_of_a_vector_loop_is_not_28_scalar_trips() {
    for level in ["-O2", "-O3"] {
        let text = disassembly(level);
        let loads = text.matches("movzbl").count();
        assert!(loads <= 1, "{level}: {loads} byte loads, a scalar remainder:\n{text}");
    }
}
