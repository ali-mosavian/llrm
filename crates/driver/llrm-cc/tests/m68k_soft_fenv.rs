//! glibc's m68k <fenv.h> names the rounding modes only with an FPU: without
//! one (`-mcpu=68000`, or `-msoft-float`) QuickrBasic's pfpu.c was refused
//! ("use of undeclared identifier 'FE_DOWNWARD'"), and the 68000 QB bar had 125
//! of 126 modules. Needs the patched clang (`LLRM_CLANG_M68K`) and the m68k
//! glibc headers.

use std::path::Path;
use std::process::Command;

const SOURCE: &str = "#include <fenv.h>
int mode(int m) { return m == 1 ? FE_DOWNWARD : m == 2 ? FE_UPWARD : m == 3 ? FE_TOWARDZERO : FE_TONEAREST; }
";

#[test]
fn a_program_naming_the_rounding_modes_compiles_without_an_fpu() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("m68ksoftfenv-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("f.c"), SOURCE).unwrap();
    for (target, flags) in [("m68k-68000", &[][..]), ("m68k-68020", &["-msoft-float"][..]), ("m68k-68020", &[][..])] {
        let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
            .env("LLRM_CC_TARGET", target)
            .args(["-O0", "-S"])
            .args(flags)
            .arg("-o")
            .arg(dir.join("f.s"))
            .arg(dir.join("f.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{target} {flags:?}: {}", String::from_utf8_lossy(&run.stderr));
    }
}
