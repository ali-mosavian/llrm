//! A store of 48 bytes (`<48 x i8>`) was refused (`Unsupported "widen store"`):
//! the widened value is stored in `<16 x i8>` pieces. Its three-source byte
//! shuffles are built from shuffles of two. The checksum is the pin's clang at
//! -O2 (d1106deb71cc, `clang -O2 a.c && ./a.out`).

use std::process::Command;

const SOURCE: &str = include_str!("vector_wide_store.c");

fn run(level: &str) -> Option<String> {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    std::fs::write(dir.join("a.c"), SOURCE).unwrap();
    let compiled = Command::new(env!("CARGO_BIN_EXE_llrm-cc"))
        .current_dir(dir)
        .env("LLRM_CC_TARGET", "x86_64-linux")
        .args(["-m64", level, "-c", "-o", "a.o", "a.c"])
        .output()
        .unwrap();
    assert!(compiled.status.success(), "{level}: {}", String::from_utf8_lossy(&compiled.stderr));
    let linked = Command::new("cc").current_dir(dir).args(["a.o", "-o", "a"]).output().unwrap();
    if !linked.status.success() {
        eprintln!("SKIPPED: cannot link: {}", String::from_utf8_lossy(&linked.stderr));
        return None;
    }
    let ran = Command::new(dir.join("a")).output().unwrap();
    assert!(ran.status.success());
    Some(String::from_utf8(ran.stdout).unwrap())
}

#[test]
fn a_48_byte_vector_is_stored_and_its_bytes_are_where_the_pin_puts_them() {
    for level in ["-O1", "-O2", "-O3"] {
        if let Some(output) = run(level) {
            assert_eq!(output, "-8005901319587119712\n", "{level}");
        }
    }
}
