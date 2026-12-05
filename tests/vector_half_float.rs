//! A `<2 x float>` (half a register) operation is widened to `<4 x float>`.
//! Each program is built at m64 -O2 by llrm-cc, linked with `cc` and run; the
//! expected text is what the pin's clang (d1106deb71cc) prints for it.

use std::process::Command;

/// Builds `source` and returns what it prints; a host that cannot link is
/// skipped (`None`).
fn run(source: &str) -> Option<String> {
    let scratch = tempfile::tempdir().unwrap();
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
        return None;
    }
    let ran = Command::new(scratch.path().join("a")).output().unwrap();
    assert!(ran.status.success());
    Some(String::from_utf8(ran.stdout).unwrap())
}

/// A shuffle of `<2 x float>` was refused (`VectorShuffle` "widen result"),
/// so a swap, a broadcast and a two-source shuffle of two floats failed to
/// build.
#[test]
fn a_shuffle_of_two_floats_runs_as_the_pin_does() {
    let source = r#"#include <stdio.h>
typedef float f2 __attribute__((vector_size(8)));
__attribute__((noinline)) void swap(f2 *p) { *p = __builtin_shufflevector(*p, *p, 1, 0); }
__attribute__((noinline)) void bcast(f2 *p) { *p = __builtin_shufflevector(*p, *p, 0, 0); }
__attribute__((noinline)) void two(f2 *p, f2 *q) { *p = __builtin_shufflevector(*p, *q, 0, 3); }
__attribute__((noinline)) void low(f2 *p, f2 *q) { *p = __builtin_shufflevector(*p, *q, 2, 1); }
int main(void) {
    f2 a = {1.5f, 2.0f}, b = {3.0f, 4.0f}, c = a, d = a, e = b;
    swap(&a); bcast(&b); two(&c, &e); low(&d, &e);
    printf("%g %g | %g %g | %g %g | %g %g\n", a[0], a[1], b[0], b[1], c[0], c[1], d[0], d[1]);
    return 0;
}
"#;
    if let Some(printed) = run(source) {
        assert_eq!(printed, "2 1.5 | 3 3 | 1.5 4 | 3 2\n");
    }
}
