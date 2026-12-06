//! A loop with a conditional block ("Control flow cannot be substituted for a
//! select") stayed scalar at m64 -O2: jpeg_single's clamp of a float to a
//! byte ran 11.4 M instructions against the pin's 7.3 M, which widens it (VF 4,
//! `cvttps2dq`). The pin's clang gives the printed sum (d1106deb71cc).

use std::process::Command;

const SOURCE: &str = r#"#include <stdio.h>
float in[64];
unsigned char out[64];
__attribute__((noinline)) void clamp_row(const float *restrict a, unsigned char *restrict b)
{
    for (int i = 0; i < 64; ++i) {
        float r = a[i] * 1.5f + 3.0f;
        b[i] = r <= 0.0f ? 0 : r >= 255.0f ? 255 : (int)r;
    }
}
int main(void)
{
    for (int i = 0; i < 64; ++i)
        in[i] = (float)(i * 7 % 40) * 9.0f - 100.0f;
    clamp_row(in, out);
    long sum = 0;
    for (int i = 0; i < 64; ++i)
        sum = sum * 31 + out[i];
    printf("%ld\n", sum);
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
fn a_clamp_with_a_conditional_block_is_widened_as_the_pin_does() {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("a.c"), SOURCE).unwrap();
    llrm_cc(scratch.path(), &["-S", "-o", "a.s", "a.c"]);
    let listing = std::fs::read_to_string(scratch.path().join("a.s")).unwrap();
    assert!(listing.contains("cvttps2dq"), "the clamp stayed scalar:\n{listing}");
    llrm_cc(scratch.path(), &["-c", "-o", "a.o", "a.c"]);
    let linked = Command::new("cc").current_dir(scratch.path()).args(["a.o", "-o", "a"]).output().unwrap();
    if !linked.status.success() {
        eprintln!("SKIPPED: cannot link: {}", String::from_utf8_lossy(&linked.stderr));
        return;
    }
    let ran = Command::new(scratch.path().join("a")).output().unwrap();
    assert!(ran.status.success());
    assert_eq!(String::from_utf8(ran.stdout).unwrap(), "-63155582178825436\n");
}
