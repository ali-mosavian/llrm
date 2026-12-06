//! x86-64: the minimum and maximum of vectors. SSE2 has `pminub`/`pmaxub` on
//! bytes and `pminsw`/`pmaxsw` on words; the other types are a compare and a
//! select (`expandIntMINMAX`), after the type legalizer widened or split a
//! vector narrower or wider than a register. Before, these stopped the file
//! with `CannotSelect("SMin")` and the like. The program prints what the pin's
//! clang prints (`vector_min_max.out`). Needs `LLRM_LLC` and a host `cc` for
//! the link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn the_minimum_and_maximum_of_vectors_run_as_the_pins_do() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    let expected = std::fs::read_to_string(tests.join("vector_min_max.out")).unwrap();
    for level in ["-O0", "-O1", "-O2", "-O3"] {
        let dir = scratch::dir("vector-min-max");
        let object = dir.join("a.o");
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", tools::llc())
            .args(["-m64", "-fno-pic", level, "-w", "-c", "-o"])
            .arg(&object)
            .arg(tests.join("vector_min_max.c"))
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
