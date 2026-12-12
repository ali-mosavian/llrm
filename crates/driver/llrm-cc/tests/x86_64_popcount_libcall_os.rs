//! x86-64 -Os calls libgcc's `__popcountdi2` (the `i32` count too, as gcc) for
//! a population count without `popcnt` (DEVIATE CTPOP-LIBCALL-OS): the inline
//! bit-twiddle was 90 B per count (bitcount_u64.c `ones`, gcc 8 B). Speed
//! levels keep the inline form. Needs `LLRM_LLC`, a host `cc` and libgcc.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

fn build(level: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let dir = scratch::dir(&format!("popcount-libcall{level}"));
    let object = dir.join("a.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-m64", "-fno-pic", level, "-w", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/popcount_libcall_os.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
    (dir, object)
}

fn undefined(object: &Path) -> String {
    String::from_utf8_lossy(&Command::new("nm").arg("-u").arg(object).output().unwrap().stdout).into_owned()
}

#[test]
fn a_population_count_is_a_libgcc_call_at_os_only() {
    let expected =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/popcount_libcall_os.out")).unwrap();
    for (level, called) in [("-Os", true), ("-O2", false)] {
        let (dir, object) = build(level);
        let symbols = undefined(&object);
        for routine in ["__popcountdi2"] {
            assert_eq!(symbols.contains(routine), called, "{level} {routine}:\n{symbols}");
        }
        let exe = dir.join("a.out");
        let link = Command::new("cc").args(["-static", "-no-pie", "-o"]).arg(&exe).arg(&object).output().unwrap();
        assert!(link.status.success(), "{level}: {}", String::from_utf8_lossy(&link.stderr));
        let out = Command::new(&exe).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected, "{level}");
    }
}

/// The first cut turned the call on wherever the legalizer saw a -Os count:
/// x86-32 -Os (and so DOS, whose libc has no such routine) called
/// `__popcountsi2` too (`c_bitcount_u32`/`u64` changed in the identity run).
#[test]
fn x86_32_keeps_the_inline_count_at_os() {
    let dir = scratch::dir("popcount-libcall-m32");
    let asm = dir.join("a.s");
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-m32", "-Os", "-w", "-S", "-o"])
        .arg(&asm)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/popcount_libcall_os.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    assert!(!text.contains("__popcount"), "{text}");
}
