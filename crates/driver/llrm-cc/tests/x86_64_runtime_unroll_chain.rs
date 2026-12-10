//! A loop whose chain runs through memory was kept rolled by a veto the pin
//! lacks (RU-REC): loop_countdown_sum -O2 ran 625,886 instructions, the pin's
//! 609,372, which unrolls `down_oracle` by 2. Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_volatile_chain_loop_is_runtime_unrolled_by_two() {
    let llc = tools::llc();
    let dir = scratch::dir("runtime-unroll-chain");
    let object = dir.join("a.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O2", "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/runtime_unroll_volatile_chain.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn", "-M", "intel"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&dump.stdout);
    // The peeled first trip and the two of the unrolled body.
    assert_eq!(text.matches("add    DWORD PTR [rsp").count(), 3, "{text}");
}
