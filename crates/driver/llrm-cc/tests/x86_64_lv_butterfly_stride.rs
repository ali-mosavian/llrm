//! x86-64 -O2: a butterfly with a run-time twiddle stride is vectorized (ours
//! scalarizes the strided loads: DEVIATE LV-SYMSTRIDE) and computes what the
//! scalar -O0 build does for strides 1, 2, 3 and half-widths 1 to 129, over
//! distinct arrays and over pointers that overlap. Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

fn build(
    dir: &Path,
    level: &str,
) -> std::path::PathBuf {
    let object = dir.join(format!("a{level}.o"));
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", tools::llc())
        .args([level, "-w", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/lv_butterfly_stride.c"))
        .arg("--dump")
        .arg(dir.join(format!("stages{level}")))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let exe = dir.join(format!("a{level}.out"));
    let link = Command::new("cc").args(["-no-pie", "-o"]).arg(&exe).arg(&object).output().unwrap();
    assert!(link.status.success(), "{}", String::from_utf8_lossy(&link.stderr));
    exe
}

#[test]
fn a_butterfly_over_a_run_time_stride_matches_the_scalar_build_for_every_stride() {
    let dir = scratch::dir("lv-butterfly-stride");
    let vector = build(&dir, "-O2");
    let scalar = build(&dir, "-O0");
    // The dump has one directory per function, in order: `fg` (01), `fp` (02).
    for (at, name) in [("01", "fg"), ("02", "fp")] {
        let stage = std::fs::read_dir(dir.join("stages-O2").join(at))
            .unwrap()
            .map(|one| one.unwrap().path())
            .find(|path| path.file_name().unwrap().to_string_lossy().contains("-loop-vectorize@"))
            .unwrap_or_else(|| panic!("{name} was not vectorized: no loop-vectorize stage"));
        let ir = std::fs::read_to_string(stage).unwrap();
        assert!(ir.contains("vector.ph"), "{name} was not vectorized:\n{ir}");
    }
    let out = |exe: &Path| String::from_utf8(Command::new(exe).output().unwrap().stdout).unwrap();
    let expected = out(&scalar);
    assert!(!expected.is_empty());
    assert_eq!(out(&vector), expected, "the vectorized butterfly computes other values than -O0");
}
