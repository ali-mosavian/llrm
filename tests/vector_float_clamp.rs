//! A float-vector clamp (`select (fcmp oge x, 255), 255, x`) is `minps`, as the
//! pin selects it. `minps` returns its second operand for a NaN and for the two
//! zeros, so the checksum over NaN, -0, 255 and the infinities is the pin's:
//! the fixture is clang's -O2 IR of a C clamp (d1106deb71cc), and the sum is
//! that clang's output of it.

use std::process::Command;

#[test]
fn a_float_vector_clamp_keeps_the_pins_nan_and_zero_results() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    let compiled = Command::new(env!("CARGO_BIN_EXE_llrm-llc"))
        .current_dir(dir)
        .args(["--no-midend", "-O2", "-o", "a.o"])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/vector_float_clamp.ll"))
        .output()
        .unwrap();
    assert!(compiled.status.success(), "{}", String::from_utf8_lossy(&compiled.stderr));
    let linked = Command::new("cc").current_dir(dir).args(["a.o", "-o", "a", "-lm"]).output().unwrap();
    if !linked.status.success() {
        eprintln!("SKIPPED: cannot link: {}", String::from_utf8_lossy(&linked.stderr));
        return;
    }
    let ran = Command::new(dir.join("a")).output().unwrap();
    assert_eq!(String::from_utf8(ran.stdout).unwrap(), "10281188363226192139\n");
}
