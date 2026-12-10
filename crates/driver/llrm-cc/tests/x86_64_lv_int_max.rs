//! x86-64 -O2: a loop of an integer max is vectorized, as the pin does (VF 4,
//! IC 2). `llvm.smax` of a vector had no price on x86 (the pin: `<4 x i32>` 2),
//! so every VF was "not priced" and the loop stayed scalar. Needs
//! `LLRM_PIN_CLANG` and `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

/// The IR after the loop vectorizer's first run on `lv_int_max.c`.
fn after_loop_vectorize() -> String {
    let llc = tools::llc();
    let dir = scratch::dir("lv-int-max");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/lv_int_max.c");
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
fn an_integer_max_loop_is_vectorized() {
    let ir = after_loop_vectorize();
    assert!(ir.contains("vector.ph"), "the loop stayed scalar:\n{ir}");
}
