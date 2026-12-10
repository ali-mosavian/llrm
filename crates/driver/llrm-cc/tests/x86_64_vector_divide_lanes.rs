//! X86V2: a vector divide by constants that differ by lane, and of bytes,
//! was scalarized (`udiv_lanes` 4 `div` and 27 instructions against the pin's
//! 17; `udiv_bytes` 16 `div` and 75 instructions against 13): `BuildUDIV` and
//! `BuildSDIV` took a splat only, and `v16i8` had no `MULHU`/`MULHS`. Needs
//! `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

fn build(
    level: &str,
    name: &str,
) -> (std::process::Output, std::path::PathBuf) {
    let llc = tools::llc();
    let exe = scratch::dir(&format!("vector-divide-lanes-{name}-{level}")).join("a.out");
    let built = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args([&format!("-{level}"), "-w", "-o"])
        .arg(&exe)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/c/{name}.c")))
        .output()
        .unwrap();
    (built, exe)
}

#[test]
fn a_vector_divide_by_lane_constants_or_of_bytes_has_no_div_and_the_pins_length() {
    let llc = tools::llc();
    let dir = scratch::dir("vector-divide-lanes");
    let object = dir.join("a.o");
    let built = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O2", "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/vector_divide_lanes.c"))
        .output()
        .unwrap();
    assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn", "-M", "intel"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&dump.stdout);
    // The pin: 17, 24, 26, 19, 13, 15 instructions; ours may run longer where
    // the shuffle and shift lowerings do (X86V3, X86V5), never past 45.
    for (name, bound) in [
        ("udiv_lanes", 30),
        ("sdiv_lanes", 40),
        ("urem_lanes", 42),
        ("sdiv_words", 45),
        ("udiv_bytes", 16),
        ("sdiv_bytes", 22),
    ] {
        let body: Vec<&str> = text
            .lines()
            .skip_while(|line| !line.ends_with(&format!("<{name}>:")))
            .skip(1)
            .take_while(|line| !line.is_empty())
            .collect();
        assert!(!body.is_empty(), "{name} not found:\n{text}");
        assert!(
            !body.iter().any(|line| line.contains("\tdiv")
                || line.contains("\tidiv")
                || line.contains(" div ")
                || line.contains(" idiv ")),
            "{name} divides:\n{}",
            body.join("\n")
        );
        assert!(body.len() <= bound, "{name} is {} instructions, over {bound}:\n{}", body.len(), body.join("\n"));
    }
}

#[test]
fn divides_by_lane_constants_and_of_bytes_give_the_scalar_results() {
    for level in ["O1", "O2", "O3"] {
        let (built, exe) = build(level, "vector_divide_lanes_run");
        assert!(built.status.success(), "{level}: {}", String::from_utf8_lossy(&built.stderr));
        let ran = Command::new(&exe).output().unwrap();
        assert!(ran.status.success(), "{level}: {} lanes differ from the scalar operators", ran.status);
    }
}
