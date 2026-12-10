//! The total of a `v16i8` sum was folded by `pshufd`, `psrld` and `psrlw`
//! shifts and adds (`clos_bs` in QB closers.c: 585 B against the pin's 521);
//! the pin adds the halves and sums the eight bytes by `psadbw`. Needs
//! `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_byte_sum_total_is_psadbw_and_not_shifted_lanes() {
    for level in ["-O2", "-O3"] {
        let dir = scratch::dir("byte-sum-psadbw");
        let object = dir.join("a.o");
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", tools::llc())
            .args([level, "-w", "-ffreestanding", "-c", "-o"])
            .arg(&object)
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/byte_sum.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
        let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn"]).arg(&object).output().unwrap();
        let text = String::from_utf8_lossy(&dump.stdout);
        let start = text.find("<count_fixed>:").unwrap();
        let end = text[start..].find("ret").map_or(text.len(), |at| start + at);
        let body = &text[start..end];
        assert!(body.contains("psadbw"), "{level}: no psadbw:\n{body}");
        assert!(!body.contains("psrlw"), "{level}: the total is shifted lane by lane:\n{body}");
    }
}
