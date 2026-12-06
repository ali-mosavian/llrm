//! x86-64: the population count, bit reversal and
//! absolute value of vectors. SSE2 has no vector form of them, so the
//! legalizer does each lane as a scalar (`VectorLegalizer::Expand`), after the
//! type legalizer widened or split the vector (`WidenVecRes_Unary`,
//! `SplitVecRes_UnaryOp`). Before, these stopped the file with
//! `CannotSelect("CtPop")` (and `Abs`, `BitReverse`, ...) at a register-wide
//! type and `Unsupported "widen result"` or `"split result"` at the others.
//! The program prints what the pin's clang prints (`vector_bit_ops.out`).
//! Needs `LLRM_LLC` and a host `cc` for the link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn the_bit_counts_and_absolute_value_of_vectors_are_done_lane_by_lane() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    let expected = std::fs::read_to_string(tests.join("vector_bit_ops.out")).unwrap();
    for level in ["-O0", "-O1", "-O2", "-O3"] {
        let dir = scratch::dir("vector-bit-ops");
        let object = dir.join("a.o");
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", tools::llc())
            .args(["-m64", "-fno-pic", level, "-w", "-c", "-o"])
            .arg(&object)
            .arg(tests.join("vector_bit_ops.c"))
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
