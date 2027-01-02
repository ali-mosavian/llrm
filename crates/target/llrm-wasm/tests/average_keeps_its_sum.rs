//! The pin averages two `i32` by their bits, `(a & b) + ((a ^ b) >> 1)`, for
//! 3 B and an instruction more than halving their `i64` sum (DEVIATE AVG-SUM).

use std::path::Path;
use std::process::Command;

#[test]
fn an_average_rounded_down_halves_the_i64_sum() {
    for level in ["-Os", "-O2"] {
        let out = Command::new(env!("CARGO_BIN_EXE_llrm-wasm-llc"))
            .args(["-S", level, "-o", "-"])
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ir/average.ll"))
            .output()
            .expect("llrm-wasm-llc");
        let asm = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        assert!(asm.contains("i64.add") && !asm.contains("i32.xor"), "{level}:\n{asm}");
    }
}
