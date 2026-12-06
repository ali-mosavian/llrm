//! x86-64: a local initialised from a constant is a memcpy of a constant
//! global, and the inline copy reads the global's bytes. A vector member (a
//! struct of one, an array of them) was read as no bytes, so the copy stored
//! zeros for it: `struct { v2d a; double d; } p = {{1.5, 2.5}, 3.5}` held
//! `{0, 0, 3.5}` at -O1 and up. The program prints the bytes of each local, as
//! the pin's clang does (`vector_const_copy.out`). Needs `LLRM_LLC` and a host
//! `cc` for the link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_local_copied_from_a_constant_with_vectors_holds_the_constants_bytes() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    let expected = std::fs::read_to_string(tests.join("vector_const_copy.out")).unwrap();
    for level in ["-O0", "-O1", "-O2", "-O3"] {
        let dir = scratch::dir("vector-const-copy");
        let object = dir.join("a.o");
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", tools::llc())
            .args(["-m64", "-fno-pic", level, "-w", "-c", "-o"])
            .arg(&object)
            .arg(tests.join("vector_const_copy.c"))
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
