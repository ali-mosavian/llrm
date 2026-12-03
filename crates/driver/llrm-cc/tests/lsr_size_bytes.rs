//! m32 -Os: LSR ranks formulae by bytes. Four fill/copy loops over globals.
//! Judged on allocated bytes, code and initialised data: the `-Os` trial calls
//! `memcpy` where that is a byte less code, and the object file then grows by
//! the extern's records (371 -> 391 B for 138 -> 137 B of code). The pin's
//! clang takes 164 B, calling `memcpy` too (`clang -m32 -march=i486 -Os
//! -fno-pic -w -c f.c; size -A f.o`, d1106deb71cc, f.c = `SOURCE`). Needs the
//! Open Watcom tree (tools/ow-fetch.sh) and the m16 clang (`LLRM_CLANG_M16`).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::process::Command;

const SOURCE: &str = "long L[40], M[40];
short a[64], b[64];
void fill_long(short n, long v) { short i; for (i = 0; i < n; ++i) L[i] = v; }
void copy_long(short n) { short i; for (i = 0; i < n; ++i) M[i] = L[i]; }
void fill_w(short n, short v) { short i; for (i = 0; i < n; ++i) a[i] = v; }
void copy_w(short n) { short i; for (i = 0; i < n; ++i) b[i] = a[i]; }
";

#[test]
fn test_m32_os_lsr_picks_the_smaller_loop_formulae() {
    if !tools::ow() {
        return;
    }
    let Some(m16) = tools::require("LLRM_CLANG_M16") else { return };
    let dir = scratch::dir("lsrsize");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("f.c"), SOURCE).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CLANG_M16", &m16)
        .env("LLRM_CC_TARGET", "x86_32-wat")
        .env("LLRM_LLC", tools::llc())
        .args(["-Os", "-w", "-c", "-march=i486", "-mabi=sysv", "-o"])
        .arg(dir.join("f.o"))
        .arg(dir.join("f.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let records = llrm_omf::omf::read(dir.join("f.o")).expect("an OMF object");
    let size: i64 = llrm_omf::omf::segments(&records)
        .into_iter()
        .flatten()
        .filter(|(name, _)| name != "_BSS")
        .map(|(_, length)| length)
        .sum();
    assert!(size <= 137, "code and data are {size} B, 137 at best");
}
