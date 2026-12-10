//! x86-64 -O3: a loop storing one converted byte a row (`planes[y][x] = (u8)
//! (int)(f * 0.5f + 128.5f)`) is vectorized, as the pin does (VF 4, cost 44
//! against 56 scalar). The byte lanes' extracts had no price (`<N x i8>` had
//! no extract row), so every VF was "not priced" and the loop stayed scalar:
//! jpeg_single's IDCT column loops, 8.69M instructions against the pin's 7.3M.
//! Needs `LLRM_PIN_CLANG` and `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

/// The IR after the loop vectorizer's first run on `lv_byte_lane_store.c`.
fn after_loop_vectorize() -> String {
    let llc = tools::llc();
    let dir = scratch::dir("lv-byte-lane-store");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/lv_byte_lane_store.c");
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
fn a_byte_store_down_a_column_is_vectorized() {
    let ir = after_loop_vectorize();
    assert!(ir.contains("vector.ph"), "the loop stayed scalar:\n{ir}");
}
