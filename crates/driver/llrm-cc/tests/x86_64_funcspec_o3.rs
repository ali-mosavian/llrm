//! DEVIATE FUNCSPEC-O3: at m64 -O3 the specializer takes functions under the
//! pin's 500-instruction minimum. `funcspec_o3.c` (`fib(20)`) keeps `fib`
//! unspecialized at -O2 and makes `fib.specialized.N` at -O3; without the
//! deviation -O3 made none and bench `fib` ran 139,567 instructions against
//! 128,603. Needs `LLRM_PIN_CLANG` and `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

/// The IR after the early interprocedural stage of `funcspec_o3.c` at `level`.
fn early_ipo(level: &str) -> Option<String> {
    let llc = tools::llc();
    let dir = scratch::dir(&format!("funcspec-o3-{level}"));
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/funcspec_o3.c");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args([level, "-w", "-c", "-o"])
        .arg(dir.join("a.o"))
        .arg(source)
        .arg("--dump")
        .arg(dir.join("stages"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let stage = std::fs::read_dir(dir.join("stages"))
        .unwrap()
        .map(|one| one.unwrap().path())
        .find(|path| path.file_name().unwrap().to_string_lossy().ends_with("-ipo-early.ll"))?;
    Some(std::fs::read_to_string(stage).unwrap())
}

#[test]
fn a_small_recursive_function_called_with_a_constant_is_specialized_at_o3_only() {
    let o3 = early_ipo("-O3").expect("an ipo-early stage at -O3");
    assert!(o3.contains("@fib.specialized."), "-O3 made no clone of fib:\n{o3}");
    let o2 = early_ipo("-O2").expect("an ipo-early stage at -O2");
    assert!(!o2.contains(".specialized."), "-O2 specialized below the pin's minimum:\n{o2}");
}
