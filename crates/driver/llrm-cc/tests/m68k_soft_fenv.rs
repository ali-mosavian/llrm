//! m68k without a 68881 (68000, or `-msoft-float`) has no rounding modes:
//! soft-float arithmetic ignores fesetround, so 1/3 read the same in all four.
//! A shim that named FE_DOWNWARD there made `#ifdef FE_DOWNWARD` say the mode
//! exists, and a program that checks for it before relying on it was silently
//! wrong. The modes stay unnamed without an FPU and named with one. Needs the
//! patched clang (`LLRM_CLANG_M68K`) and the m68k glibc headers.

#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

const DETECTS: &str = "#include <fenv.h>
#ifdef FE_DOWNWARD
int mode(void) { return FE_DOWNWARD; }
#else
int mode(void) { return -1; }
#endif
";

const NAMES: &str = "#include <fenv.h>
int mode(void) { return FE_DOWNWARD; }
";

fn compile(
    clang: &Path,
    target: &str,
    flags: &[&str],
    source: &str,
) -> Result<String, String> {
    // the tests run at once: a directory per compile
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("m68ksoftfenv-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("f.c"), source).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", target)
        .env("LLRM_CLANG_M68K", clang)
        .args(["-O1", "-S"])
        .args(flags)
        .arg("-o")
        .arg(dir.join("f.s"))
        .arg(dir.join("f.c"))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&run.stderr).into_owned();
    if run.status.success() { Ok(std::fs::read_to_string(dir.join("f.s")).unwrap()) } else { Err(said) }
}

#[test]
fn without_an_fpu_no_rounding_mode_is_named() {
    let Some(m68k) = tools::require("LLRM_CLANG_M68K") else { return };
    for (target, flags) in [("m68k-68000", &[][..]), ("m68k-68020", &["-msoft-float"][..])] {
        let asm = compile(&m68k, target, flags, DETECTS).unwrap_or_else(|why| panic!("{target} {flags:?}: {why}"));
        assert!(!asm.contains("#32") && asm.contains("#-1"), "{target} {flags:?} named FE_DOWNWARD:\n{asm}");
        let why = compile(&m68k, target, flags, NAMES).expect_err("compiled a use of FE_DOWNWARD without an FPU");
        assert!(why.contains("FE_DOWNWARD"), "{target} {flags:?}: {why}");
    }
}

#[test]
fn with_the_68881_the_rounding_modes_are_named() {
    let Some(m68k) = tools::require("LLRM_CLANG_M68K") else { return };
    let asm = compile(&m68k, "m68k-68020", &[], NAMES).unwrap_or_else(|why| panic!("{why}"));
    assert!(asm.contains("#32"), "FE_DOWNWARD is not glibc's 0x20:\n{asm}");
}
