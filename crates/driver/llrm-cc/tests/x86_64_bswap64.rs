//! x86-64: `__builtin_bswap64` and `__builtin_bitreverse64`. `BSWAP64r` had no
//! instruction form in the m64 table, so both stopped the compile with
//! `Emit(Unmapped("BSWAP64r"))`. The program prints what the pin's clang prints
//! (`bswap64.out`). Needs `LLRM_LLC` and a host `cc` for the link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_64_bit_byte_swap_and_bit_reversal_run_as_the_pins_do() {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    let expected = std::fs::read_to_string(tests.join("bswap64.out")).unwrap();
    for level in ["-O0", "-O1", "-O2", "-O3"] {
        let dir = scratch::dir("bswap64");
        let object = dir.join("a.o");
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", tools::llc())
            .args(["-m64", "-fno-pic", level, "-w", "-c", "-o"])
            .arg(&object)
            .arg(tests.join("bswap64.c"))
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
