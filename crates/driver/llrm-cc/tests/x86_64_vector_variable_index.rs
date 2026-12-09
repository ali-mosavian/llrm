//! x86-64: a vector filled lane by lane in a loop is `insertelement` at a
//! variable index, and a lane read at a runtime position is `extractelement`
//! at one. The selection builder refused both ("an insertelement at a variable
//! index"; at -O2 the loop unrolled and hid it). The pin spills the vector and
//! stores or loads the lane through the clamped index. The program prints what
//! the pin's clang prints. Needs a host `cc` for the link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_vector_lane_written_or_read_at_a_runtime_index_holds_what_the_pin_holds() {
    holds_what_the_pin_holds("vector_variable_index");
}

/// A vector of 32 bytes was refused ("split insert at a variable index"), and
/// with the split in place the x86 address matcher got a dead node back for the
/// index ("operand ZeroExtend before its definition"). Expected lines: the
/// pin's clang (d1106deb71cc) at -O2.
#[test]
fn a_lane_of_a_vector_wider_than_a_register_written_at_a_runtime_index_holds_what_the_pin_holds() {
    holds_what_the_pin_holds("vector_variable_index_wide");
}

fn holds_what_the_pin_holds(program: &str) {
    let llc = tools::llc();
    let dir = scratch::dir(program);
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    for level in ["-O0", "-O1", "-O2", "-O3"] {
        let object = dir.join("a.o");
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", &llc)
            .args(["-m64", "-fno-pic", level, "-w", "-c", "-o"])
            .arg(&object)
            .arg(tests.join(format!("{program}.c")))
            .output()
            .unwrap();
        assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
        let exe = dir.join("a.out");
        let link = Command::new("cc").args(["-static", "-no-pie", "-o"]).arg(&exe).arg(&object).output().unwrap();
        assert!(link.status.success(), "{}", String::from_utf8_lossy(&link.stderr));
        let out = Command::new(&exe).output().unwrap();
        let expected = std::fs::read_to_string(tests.join(format!("{program}.out"))).unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected, "{level}");
    }
}
