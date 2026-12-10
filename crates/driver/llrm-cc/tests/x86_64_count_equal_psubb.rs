//! A count of equal bytes added `pand mask, 1` of each `pcmpeqb` result
//! (`clos_bs` in QB closers.c: 2 more instructions and a constant per vector
//! than the pin); the compare is all ones or zero, so the pin subtracts it
//! (`foldAddSubMasked1`: `psubb`). Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_count_of_equal_bytes_subtracts_the_compare_and_does_not_mask_it() {
    for level in ["-O2", "-O3"] {
        let dir = scratch::dir("count-equal-psubb");
        let object = dir.join("a.o");
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", tools::llc())
            .args([level, "-w", "-ffreestanding", "-c", "-o"])
            .arg(&object)
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/count_equal.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
        let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn"]).arg(&object).output().unwrap();
        let text = String::from_utf8_lossy(&dump.stdout);
        assert!(text.contains("psubb"), "{level}: no psubb:\n{text}");
        assert!(!text.contains("pand"), "{level}: the compare is masked to 0/1:\n{text}");
    }
}
