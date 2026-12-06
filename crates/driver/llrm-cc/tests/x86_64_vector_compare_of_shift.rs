//! x86-64 -O1 and up: `icmp ne (lshr x, 1), 0` of a vector was folded to an
//! `icmp uge` of type `i1`; the `sext` of it read a scalar and the function
//! stored all zeros. The program prints what the pin's clang prints. Needs a
//! host `cc` for the link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_compare_of_a_shifted_vector_keeps_its_lanes() {
    let llc = tools::llc();
    let dir = scratch::dir("vector-compare-of-shift");
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    for level in ["-O1", "-O2", "-O3"] {
        let object = dir.join("a.o");
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", &llc)
            .args(["-m64", "-fno-pic", level, "-w", "-c", "-o"])
            .arg(&object)
            .arg(tests.join("vector_compare_of_shift.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
        let exe = dir.join("a.out");
        let link = Command::new("cc").args(["-static", "-no-pie", "-o"]).arg(&exe).arg(&object).output().unwrap();
        assert!(link.status.success(), "{}", String::from_utf8_lossy(&link.stderr));
        let out = Command::new(&exe).output().unwrap();
        let expected = std::fs::read_to_string(tests.join("vector_compare_of_shift.out")).unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected, "{level}");
    }
}
