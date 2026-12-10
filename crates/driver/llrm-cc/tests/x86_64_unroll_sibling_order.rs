//! A loop the unroll made goes through indvars before its parent's unroll
//! estimate (`LPMUpdater::addSiblingLoops`): the second copy of the six-trip
//! `shift` loop measures 49, not 52, and is unrolled as the pin does (.text
//! 4,147 B; 1.6-1.9 KB with the copy left rolled; 3.4 KB with the remainder
//! loops vectorized as epilogues). Needs `LLRM_LLC`.

#[path = "common/code_bytes.rs"]
mod code_bytes;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn a_sibling_loop_is_simplified_before_its_parents_estimate_at_x86_64_o3() {
    let dir = scratch::dir("unroll-sibling-order");
    let object = dir.join("a.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-O3", "-w", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/unroll_sibling_estimate.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let bytes = code_bytes::code_bytes(&object);
    assert!(bytes > 3000, ".text is {bytes} B: the second copy of the loop stayed rolled (1.6-1.9 KB)");
}
