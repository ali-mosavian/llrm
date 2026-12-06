//! x86-64 -O1 and up: `icmp eq (select c, a, b), b` on byte vectors was folded
//! to `select i1 %c, i1 %m, i1 true` over a `<16 x i1>` (the compare simplifier
//! answered with an `i1` where the operands were vectors), and the compile
//! stopped with `CannotSelect("AnyExtend")`. The program prints what the pin's
//! clang prints. Needs a host `cc` for the link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_vector_compare_against_the_other_arm_of_a_select_compiles_and_counts_the_lanes() {
    let llc = tools::llc();
    let dir = scratch::dir("vector-icmp-of-select");
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    for level in ["-O1", "-O2", "-O3"] {
        let object = dir.join("a.o");
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", &llc)
            .args(["-m64", "-fno-pic", level, "-w", "-c", "-o"])
            .arg(&object)
            .arg(tests.join("vector_icmp_of_select.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
        let exe = dir.join("a.out");
        let link = Command::new("cc").args(["-static", "-no-pie", "-o"]).arg(&exe).arg(&object).output().unwrap();
        assert!(link.status.success(), "{}", String::from_utf8_lossy(&link.stderr));
        let out = Command::new(&exe).output().unwrap();
        let expected = std::fs::read_to_string(tests.join("vector_icmp_of_select.out")).unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected, "{level}");
    }
}
