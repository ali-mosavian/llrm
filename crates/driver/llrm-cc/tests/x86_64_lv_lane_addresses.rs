//! x86-64 -O3: a store into a 48-byte record, scalarized by lane, is a copy of
//! the address arithmetic per lane (`gep [48 x i8], @A, index + lane`, one a
//! lane and array) as the pin's `VPReplicateRecipe` makes it. Ours stepped the
//! first lane's pointer (`gep float, ptr, 12 * lane`) and copied the address
//! once per access: 76 indexed `gep`s, then none shared, where the pin has 8.
//! The loop priced 12 instructions a trip below the pin's, so its unroll
//! verdict and the instruction counts of the kernels with such a loop drifted
//! from the pin's (object_extent_loop_f32). Needs `LLRM_PIN_CLANG` and
//! `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

/// The IR after the loop vectorizer's first run on `lv_record_stores.c`.
fn after_loop_vectorize() -> String {
    let llc = tools::llc();
    let dir = scratch::dir("lv-lane-addresses");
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
        .filter(|path| path.file_name().unwrap().to_string_lossy().contains("-loop-vectorize@"))
        .collect();
    stages.sort();
    std::fs::read_to_string(stages.first().expect("a loop-vectorize stage")).unwrap()
}

#[test]
fn a_scalarized_store_into_a_record_replicates_its_address_once_per_lane() {
    let ir = after_loop_vectorize();
    let lane_steps = ir.matches("getelementptr float, ptr").count();
    assert_eq!(lane_steps, 0, "a lane's pointer stepped off the first lane's:\n{ir}");
    let indexed = ir.matches("getelementptr inbounds nuw [48 x i8]").count();
    assert!(indexed <= 12, "{indexed} indexed geps (the pin: 8): one copy per access, not per lane:\n{ir}");
}
