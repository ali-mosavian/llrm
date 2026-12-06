//! x86-64: saturating addition and subtraction of vectors. SSE2 has `paddusb`,
//! `paddsb`, `psubusb`, `psubsb` and the word forms; the other types are
//! `expandAddSubSat`, after the type legalizer widened or split a vector
//! narrower or wider than a register. Before, these stopped the file with
//! `Emit(Unmapped("PADDUSWrm"))`, `CannotSelect("UAddSat")` or
//! `Unsupported "widen result"`. The program prints what the pin's
//! clang prints (`vector_sat_arith.out`). Needs `LLRM_LLC` and a host `cc` for
//! the link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn saturating_addition_and_subtraction_of_vectors_run_as_the_pins_do() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    let expected = std::fs::read_to_string(tests.join("vector_sat_arith.out")).unwrap();
    for level in ["-O0", "-O1", "-O2", "-O3"] {
        let dir = scratch::dir("vector-sat-arith");
        let object = dir.join("a.o");
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", tools::llc())
            .args(["-m64", "-fno-pic", level, "-w", "-c", "-o"])
            .arg(&object)
            .arg(tests.join("vector_sat_arith.c"))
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
