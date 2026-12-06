//! x86-64: a `<4 x i16>` carried across blocks by a phi sits in an xmm register
//! of eight lanes. The copy to it was an any-extend and the copy back a
//! truncate between vectors of different lane counts; `zext (trunc x)` then
//! folded to an any-extend of the wide register and the whole file failed with
//! `CannotSelect("AnyExtend")` (a sign extension: `ConcatVectors`). The program
//! prints what the pin's clang prints (`vector_widened_across_blocks.out`).
//! Needs `LLRM_LLC` and a host `cc` for the link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_narrow_vector_carried_across_blocks_and_extended_runs_as_the_pins_does() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    let expected = std::fs::read_to_string(tests.join("vector_widened_across_blocks.out")).unwrap();
    for level in ["-O1", "-O2", "-O3"] {
        let dir = scratch::dir("widened-across-blocks");
        let object = dir.join("a.o");
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", tools::llc())
            .args(["-m64", "-fno-pic", level, "-w", "-c", "-o"])
            .arg(&object)
            .arg(tests.join("vector_widened_across_blocks.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
        let exe = dir.join("a.out");
        let link = Command::new("cc").args(["-static", "-no-pie", "-o"]).arg(&exe).arg(&object).output().unwrap();
        assert!(link.status.success(), "{}", String::from_utf8_lossy(&link.stderr));
        let out = Command::new(&exe).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected, "{level}");
    }
}
