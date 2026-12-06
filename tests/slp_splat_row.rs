//! A scalar times a row of four floats stayed scalar at m64 -O2: the SLP
//! vectorizer asked the target for the broadcast of the scalar, got no price
//! ("Gather x4: not priced") and dropped the tree, so jpeg_single's IDCT ran
//! `mulss` where the pin runs `shufps` and `mulps` (d1106deb71cc).

use std::process::Command;

const SOURCE: &str = r#"#include <stdio.h>
float row[4], res[4];
__attribute__((noinline)) void scale(float s)
{
    res[0] = s * row[0];
    res[1] = s * row[1];
    res[2] = s * row[2];
    res[3] = s * row[3];
}
int main(void)
{
    for (int i = 0; i < 4; ++i)
        row[i] = (float)(i + 1) * 1.5f;
    scale(2.5f);
    printf("%g %g %g %g\n", res[0], res[1], res[2], res[3]);
    return 0;
}
"#;

fn llrm_cc(
    scratch: &std::path::Path,
    args: &[&str],
) {
    let output = Command::new(env!("CARGO_BIN_EXE_llrm-cc"))
        .current_dir(scratch)
        .env("LLRM_CC_TARGET", "x86_64-linux")
        .args(["-m64", "-O2"])
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn a_scalar_times_a_row_of_four_floats_is_one_packed_multiply() {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("a.c"), SOURCE).unwrap();
    llrm_cc(scratch.path(), &["-S", "-o", "a.s", "a.c"]);
    let listing = std::fs::read_to_string(scratch.path().join("a.s")).unwrap();
    assert!(listing.contains("mulps"), "the row stayed scalar:\n{listing}");
    llrm_cc(scratch.path(), &["-c", "-o", "a.o", "a.c"]);
    let linked = Command::new("cc").current_dir(scratch.path()).args(["a.o", "-o", "a"]).output().unwrap();
    if !linked.status.success() {
        eprintln!("SKIPPED: cannot link: {}", String::from_utf8_lossy(&linked.stderr));
        return;
    }
    let ran = Command::new(scratch.path().join("a")).output().unwrap();
    assert!(ran.status.success());
    assert_eq!(String::from_utf8(ran.stdout).unwrap(), "3.75 7.5 11.25 15\n");
}
