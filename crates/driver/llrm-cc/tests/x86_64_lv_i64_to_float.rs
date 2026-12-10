//! x86-64 -O3: a loop converting `i64` to `float` is vectorized, as the pin
//! does (`sitofp <2 x i64> to <2 x float>` costs 8, `<4 x ..>` 16: four a
//! lane). The cast had no row, so every VF was "not priced" and the loop stayed
//! scalar (jpeg_single's `i64`-to-`float` loops). Needs `LLRM_PIN_CLANG` and
//! `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

/// The IR after the loop vectorizer's first run on `lv_i64_to_float.c`.
fn after_loop_vectorize() -> String {
    let llc = tools::llc();
    let dir = scratch::dir("lv-i64-to-float");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/lv_i64_to_float.c");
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
fn an_i64_to_float_loop_is_vectorized() {
    let ir = after_loop_vectorize();
    assert!(ir.contains("vector.ph"), "the loop stayed scalar:\n{ir}");
}
