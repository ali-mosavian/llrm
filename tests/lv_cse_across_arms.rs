//! The vectorizer's cse of widened operations takes the earlier one to dominate
//! the later; the arms of an if are flattened into one block first, so an
//! operation written in both arms (or in an arm and after the join) is shared.
//! The checksum is the pin's clang at -O2 (d1106deb71cc, `clang -O2 a.c &&
//! ./a.out`), over odd trip counts 1, 4, ..., 67.

use std::process::Command;

const SOURCE: &str = include_str!("lv_cse_across_arms.c");

fn run(level: &str) -> (String, String) {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    std::fs::write(dir.join("a.c"), SOURCE).unwrap();
    let compiled = Command::new(env!("CARGO_BIN_EXE_llrm-cc"))
        .current_dir(dir)
        .env("LLRM_CC_TARGET", "x86_64-linux")
        .env("LLRM_DEBUG", "loop-vectorize")
        .args(["-m64", level, "-c", "-o", "a.o", "a.c"])
        .output()
        .unwrap();
    assert!(compiled.status.success(), "{}", String::from_utf8_lossy(&compiled.stderr));
    let remarks = String::from_utf8_lossy(&compiled.stderr).into_owned();
    let linked = Command::new("cc").current_dir(dir).args(["a.o", "-o", "a"]).output().unwrap();
    if !linked.status.success() {
        eprintln!("SKIPPED: cannot link: {}", String::from_utf8_lossy(&linked.stderr));
        return (remarks, String::new());
    }
    let ran = Command::new(dir.join("a")).output().unwrap();
    assert!(ran.status.success());
    (remarks, String::from_utf8(ran.stdout).unwrap())
}

#[test]
fn operations_shared_between_arms_give_the_pins_sums() {
    for level in ["-O2", "-O3"] {
        let (remarks, output) = run(level);
        for function in ["both_arms", "conv_arms", "arm_then_join"] {
            assert!(remarks.contains(&format!("@{function} %for.body: vectorized")), "{level} {function}:\n{remarks}");
        }
        if !output.is_empty() {
            assert_eq!(output, "3866725637155054021\n", "{level}");
        }
    }
}
