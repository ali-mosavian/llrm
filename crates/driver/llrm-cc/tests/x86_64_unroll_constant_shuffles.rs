//! x86-64 -O3: the full-unroll analysis shows the cost model the operands it
//! folded, and a shuffle of constants is free there
//! (`X86TTIImpl::getShuffleCost`, "all args constant: constant folded away").
//! Ours priced every such shuffle two, so the 3-trip vector loop that
//! initializes two 12 x 12 arrays came to 514 against a bar of 462 and stayed a
//! loop; the pin's 384 unrolled it (object_extent_loop_f32: 185,492
//! instructions against the pin's 163,627). Needs `LLRM_PIN_CLANG` and
//! `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

/// The IR after the loop unroller's first run on `lv_record_stores.c`.
fn after_unroll() -> String {
    let llc = tools::llc();
    let dir = scratch::dir("unroll-constant-shuffles");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/lv_record_stores.c");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O3", "-w", "-c", "-o"])
        .arg(dir.join("a.o"))
        .arg(source)
        .arg("--dump")
        .arg(dir.join("stages"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let mut stages: Vec<_> = std::fs::read_dir(dir.join("stages").join("01"))
        .unwrap()
        .map(|one| one.unwrap().path())
        .filter(|path| path.file_name().unwrap().to_string_lossy().contains("-unroll@"))
        .collect();
    stages.sort();
    std::fs::read_to_string(stages.first().expect("an unroll stage")).unwrap()
}

#[test]
fn a_vector_loop_of_folded_lanes_is_unrolled_whole() {
    let ir = after_unroll();
    let inductions = ir.matches("phi <4 x i32>").count();
    assert_eq!(inductions, 0, "the vector loop stayed a loop ({inductions} vector inductions):\n{ir}");
}
