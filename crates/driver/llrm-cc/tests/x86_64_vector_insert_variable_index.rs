//! x86-64: a vector built by a loop of lane writes is `insertelement` at a
//! variable index, which the selection builder refused ("an insertelement at a
//! variable index") at -O1; at -O2 the loop unrolled and hid it. The pin spills
//! the vector, stores the lane through the clamped index and reloads. The
//! program prints what the pin's clang prints. Needs a host `cc` for the link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_vector_filled_lane_by_lane_in_a_loop_holds_what_was_written() {
    let llc = tools::llc();
    let dir = scratch::dir("vector-insert-variable-index");
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    for level in ["-O0", "-O1", "-O2", "-O3"] {
        let object = dir.join("a.o");
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", &llc)
            .args(["-m64", "-fno-pic", level, "-w", "-c", "-o"])
            .arg(&object)
            .arg(tests.join("vector_insert_variable_index.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
        let exe = dir.join("a.out");
        let link = Command::new("cc").args(["-static", "-no-pie", "-o"]).arg(&exe).arg(&object).output().unwrap();
        assert!(link.status.success(), "{}", String::from_utf8_lossy(&link.stderr));
        let out = Command::new(&exe).output().unwrap();
        let expected = std::fs::read_to_string(tests.join("vector_insert_variable_index.out")).unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected, "{level}");
    }
}
