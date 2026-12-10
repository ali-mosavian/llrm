//! x86-64 -O2: a radix-2 butterfly loop (stft_single's) is vectorized, as the pin
//! does (VF 4). Its `fneg <N x float>` had no price (`float_arithmetic_cost` knew
//! `fadd`..`fdiv` only; the pin's row is 1), so every VF was "not priced" and
//! the loop stayed scalar: +1.1M instructions of stft_single's 18.4M. Needs
//! `LLRM_PIN_CLANG` and `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

/// The IR after the loop vectorizer's first run on `lv_butterfly_fneg.c`.
fn after_loop_vectorize() -> String {
    let llc = tools::llc();
    let dir = scratch::dir("lv-butterfly-fneg");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/lv_butterfly_fneg.c");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O2", "-w", "-c", "-o"])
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
fn a_butterfly_loop_with_a_negated_lane_is_vectorized() {
    let ir = after_loop_vectorize();
    assert!(ir.contains("vector.ph"), "the loop stayed scalar:\n{ir}");
}
