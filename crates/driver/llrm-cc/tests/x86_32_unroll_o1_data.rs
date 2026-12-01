//! m32 -O1 prices a full unroll in bytes against clocks (DEVIATE UNROLL-O1),
//! but the price never saw the data the unroll leads to: a 21-trip scan of a
//! constant string became a chain of compares, then a switch with a jump table
//! in `.data` (QB keymap.c: 2518 B, 1182 B rolled). An unroll that grows the
//! loop waits for the trial, where the finished object decides. Needs
//! `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

/// `.text*` and `.data*`/`.rodata*` bytes of the object.
fn object_bytes(object: &Path) -> u32 {
    let sizes = Command::new("size").arg("-A").arg(object).output().unwrap();
    String::from_utf8_lossy(&sizes.stdout)
        .lines()
        .filter(|line| [".text", ".data", ".rodata"].iter().any(|name| line.starts_with(name)))
        .filter_map(|line| line.split_whitespace().nth(1)?.parse::<u32>().ok())
        .sum()
}

#[test]
fn a_constant_string_scan_is_not_unrolled_into_a_jump_table_at_m32_o1() {
    let dir = scratch::dir("unroll-o1-string-scan");
    let object = dir.join("a.o");
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-O1", "-w", "-march=i486", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/unroll_o1_string_scan.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let bytes = object_bytes(&object);
    assert!(bytes <= 200, "code and data are {bytes} B; the rolled scans are about 150");
}
