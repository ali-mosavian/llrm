//! x86-64: vectors of 3, 5, 6, 7 and 10 lanes are widened to a power of two,
//! and their loads and stores touch only their own bytes. Before, `<6 x i8>`
//! stopped the file at `Unsupported { op: Load, "widen load" }`, as did every
//! one that widens past a register (`<5 x i32>`, `<3 x double>`). The program
//! prints the result and the bytes after it, as the pin's clang does
//! (`vector_odd_lanes.out`). Needs `LLRM_LLC` and a host `cc` for the link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_vector_of_odd_lanes_loads_and_stores_only_its_own_bytes() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    let expected = std::fs::read_to_string(tests.join("vector_odd_lanes.out")).unwrap();
    for level in ["-O0", "-O1", "-O2", "-O3"] {
        let dir = scratch::dir("vector-odd-lanes");
        let object = dir.join("a.o");
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", tools::llc())
            .args(["-m64", "-fno-pic", level, "-w", "-c", "-o"])
            .arg(&object)
            .arg(tests.join("vector_odd_lanes.c"))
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
