//! `<2 x i32> % 11` was scalarized (`imul` and shifts a lane): `BuildSDIV` ran
//! only on legal types, so the divide was never made a multiply-high before
//! the type widened, and the legalizer had no `MULHS` to widen. The pin's
//! `QueryVT` is the widened type; the ladder is `pmuludq`. Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_remainder_of_two_lanes_by_a_constant_is_pmuludq_not_a_scalar_multiply() {
    let llc = tools::llc();
    let dir = scratch::dir("narrow-vector-divide");
    let object = dir.join("a.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O2", "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/narrow_vector_divide.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn", "-M", "intel"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&dump.stdout);
    assert!(text.matches("pmuludq").count() >= 4, "{text}");
    assert!(!text.contains("imul"), "{text}");
}
