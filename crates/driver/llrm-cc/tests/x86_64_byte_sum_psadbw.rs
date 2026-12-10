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
        // `count_quotes` has the vector epilogue's total too (four bytes).
        for name in ["count_fixed", "count_quotes"] {
            let start = text.find(&format!("<{name}>:")).unwrap();
            let end = text[start..].find("\n\n").map_or(text.len(), |at| start + at);
            let body = &text[start..end];
            assert!(body.contains("psadbw"), "{level} {name}: no psadbw:\n{body}");
            assert!(!body.contains("psrlw"), "{level} {name}: the total is shifted lane by lane:\n{body}");
        }
    }
}

/// The sums of 4, 8 and 16 bytes (`<4 x i8>` widened and moved by `movd`, `<8
/// x i8>` by `movq`, `<16 x i8>` after the halves are added) are each one
/// `psadbw` (`combineArithReduction`), and add the lanes right.
#[test]
fn the_sums_of_four_eight_and_sixteen_bytes_are_psadbw_and_right() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    for level in ["-O2", "-O3"] {
        let dir = scratch::dir("byte-reduce");
        let object = dir.join("a.o");
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", tools::llc())
            .args([level, "-w", "-ffreestanding", "-fno-pic", "-c", "-o"])
            .arg(&object)
            .arg(tests.join("byte_reduce.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
        let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn"]).arg(&object).output().unwrap();
        let text = String::from_utf8_lossy(&dump.stdout);
        for name in ["rsum4", "rsum8", "rsum16"] {
            let start = text.find(&format!("<{name}>:")).unwrap();
            let end = text[start..].find("ret").map_or(text.len(), |at| start + at);
            let body = &text[start..end];
            assert!(body.contains("psadbw"), "{level} {name}: no psadbw:\n{body}");
            assert!(!body.contains("psrlw") && !body.contains("psllw"), "{level} {name}: shifted lanes:\n{body}");
        }
        let exe = dir.join("a.out");
        let link = Command::new("cc")
            .args(["-static", "-no-pie", "-o"])
            .arg(&exe)
            .arg(&object)
            .arg(tests.join("byte_reduce_main.c"))
            .output()
            .unwrap();
        assert!(link.status.success(), "{}", String::from_utf8_lossy(&link.stderr));
        assert!(Command::new(&exe).status().unwrap().success(), "{level}: a byte sum is wrong");
    }
}
