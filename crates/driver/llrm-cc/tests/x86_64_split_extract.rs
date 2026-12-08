//! x86-64: reading a lane at a runtime index out of a vector wider than a
//! register was refused (`split extract at a variable index`); the pin stores
//! the vector and loads the lane.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_lane_of_a_split_vector_is_read_at_a_runtime_index() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    let dir = scratch::dir("split-extract");
    for level in ["-O1", "-O2", "-Os"] {
        let program = dir.join(format!("a{level}"));
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", tools::llc())
            .args(["-m64", level, "-w", "-o"])
            .arg(&program)
            .arg(here.join("split_extract.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
        let ran = Command::new(&program).output().unwrap();
        let expected = std::fs::read_to_string(here.join("split_extract.out")).unwrap();
        assert_eq!(String::from_utf8_lossy(&ran.stdout), expected, "{level}");
    }
}
