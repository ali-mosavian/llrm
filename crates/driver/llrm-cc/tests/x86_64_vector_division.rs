//! x86-64: `/` and `%` of vectors. SSE2 has no vector divide, so the legalizer
//! does each lane as a scalar (`UnrollVectorOp`), and a vector narrower than
//! a register is widened with only its own lanes divided
//! (`WidenVecRes_BinaryCanTrap`). Before, the 128-bit types stopped the file
//! with `CannotSelect("SDiv")` and the narrow ones with `Unsupported { op:
//! SDiv, "widen integer division" }`. The program prints what the pin's clang
//! prints (`vector_division.out`). Needs `LLRM_LLC` and a host `cc` for the
//! link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_vector_divide_or_remainder_does_each_lane_as_the_pin_does() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    let expected = std::fs::read_to_string(tests.join("vector_division.out")).unwrap();
    for level in ["-O0", "-O1", "-O2", "-O3"] {
        let dir = scratch::dir("vector-division");
        let object = dir.join("a.o");
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", tools::llc())
            .args(["-m64", "-fno-pic", level, "-w", "-c", "-o"])
            .arg(&object)
            .arg(tests.join("vector_division.c"))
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
