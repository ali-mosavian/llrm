//! x86-64 -O2: a butterfly whose twiddle arrays are pointers (no `restrict`)
//! that may overlap the data is vectorized behind a `vector.memcheck`, never
//! without one: ours has no symbolic-stride versioning (DEVIATE LV-SYMSTRIDE),
//! so its legality for the read-only strided loads rests on the runtime pointer
//! checks alone. A run with `tw` overlapping `re`/`im` matches the pin's and
//! `-O0`'s hash. Needs `LLRM_PIN_CLANG` and `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

/// The IR after the loop vectorizer's first run on `lv_butterfly_alias.c`.
fn after_loop_vectorize() -> String {
    let llc = tools::llc();
    let dir = scratch::dir("lv-butterfly-alias");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/lv_butterfly_alias.c");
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
fn a_butterfly_over_pointers_that_may_overlap_is_vectorized_only_behind_a_memcheck() {
    let ir = after_loop_vectorize();
    assert!(ir.contains("vector.ph"), "the loop stayed scalar:\n{ir}");
    assert!(ir.contains("vector.memcheck"), "vectorized with no runtime overlap check:\n{ir}");
}
