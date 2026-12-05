//! `fptosi <4 x float> to <4 x i32>` stopped at `CannotSelect("FpToSInt")` on
//! x86-64 (the lowering took only scalars); the pin selects `cvttps2dq`.

use std::process::Command;

#[test]
fn four_floats_convert_to_four_ints_as_the_pin_does() {
    let scratch = tempfile::tempdir().unwrap();
    let source = r#"#include <stdio.h>
typedef float f4 __attribute__((vector_size(16)));
typedef int i4 __attribute__((vector_size(16)));
__attribute__((noinline)) void convert(f4 *p, i4 *q) { *q = __builtin_convertvector(*p, i4); }
int main(void) {
    f4 a = {1.9f, -2.9f, 0.5f, 300.7f};
    i4 r;
    convert(&a, &r);
    printf("%d %d %d %d\n", r[0], r[1], r[2], r[3]);
    return 0;
}
"#;
    std::fs::write(scratch.path().join("a.c"), source).unwrap();
    let compiled = Command::new(env!("CARGO_BIN_EXE_llrm-cc"))
        .current_dir(scratch.path())
        .env("LLRM_CC_TARGET", "x86_64-linux")
        .args(["-m64", "-O2", "-c", "-o", "a.o", "a.c"])
        .output()
        .unwrap();
    assert!(compiled.status.success(), "{}", String::from_utf8_lossy(&compiled.stderr));
    let linked = Command::new("cc").current_dir(scratch.path()).args(["a.o", "-o", "a"]).output().unwrap();
    if !linked.status.success() {
        eprintln!("SKIPPED: cannot link: {}", String::from_utf8_lossy(&linked.stderr));
        return;
    }
    let ran = Command::new(scratch.path().join("a")).output().unwrap();
    assert!(ran.status.success());
    assert_eq!(String::from_utf8(ran.stdout).unwrap(), "1 -2 0 300\n");
}
