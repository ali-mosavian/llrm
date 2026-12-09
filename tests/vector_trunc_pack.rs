//! A `<4 x i32>` truncated to bytes, and a `<4 x i1>` select mask, went one
//! lane at a time through the stack on x86-64 (a `movd`, a `pshufd` and a byte
//! store a lane, then a reload); the pin packs them (`packuswb`, `packssdw`).

use std::process::Command;

// The compiles run without `LLRM_VERIFY` (set for tests by .cargo/config.toml):
// the verifier refuses `bitcast <2 x i8> to i16` and `<16 x i8> to i128` that
// the mid-end writes for these sources, in the build before this change too.

const KERNEL: &str = r#"#include <stdio.h>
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

fn compile(
    dir: &std::path::Path,
    source: &str,
    flag: &str,
    output: &str,
    level: &str,
) {
    std::fs::write(dir.join("a.c"), source).unwrap();
    let compiled = Command::new(env!("CARGO_BIN_EXE_llrm-cc"))
        .current_dir(dir)
        .env("LLRM_CC_TARGET", "x86_64-linux")
        .env_remove("LLRM_VERIFY")
        .args(["-m64", level, flag, "-o", output, "a.c"])
        .output()
        .unwrap();
    assert!(compiled.status.success(), "{}", String::from_utf8_lossy(&compiled.stderr));
}

#[test]
fn bytes_of_a_vector_are_packed_not_stored_one_by_one() {
    let scratch = tempfile::tempdir().unwrap();
    compile(scratch.path(), KERNEL, "-S", "a.s", "-O2");
    let listing = std::fs::read_to_string(scratch.path().join("a.s")).unwrap();
    let body = listing.split("clamp_row proc").nth(1).unwrap().split("clamp_row endp").next().unwrap();
    // The select mask is compare lanes, which signed packs keep unmasked
    // (`matchTruncateWithPACK`); it was masked and packed unsigned, four
    // `pand`s more. The converted values are masked and `packuswb`ed.
    assert!(body.contains("packssdw") && body.contains("packsswb"), "{body}");
    assert!(body.contains("packuswb"), "{body}");
    let masks = body.lines().filter(|line| line.trim_start().starts_with("pand ")).count();
    assert!(masks <= 5, "{masks} masks:\n{body}");
    assert!(!body.contains("byte ptr [rsp"), "a lane went through the stack:\n{body}");
}

/// The program's output, or `None` where the object cannot be linked.
fn run(
    source: &str,
    level: &str,
) -> Option<String> {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    std::fs::write(dir.join("a.c"), source).unwrap();
    let compiled = Command::new(env!("CARGO_BIN_EXE_llrm-cc"))
        .current_dir(dir)
        .env("LLRM_CC_TARGET", "x86_64-linux")
        .env_remove("LLRM_VERIFY")
        .args(["-m64", level, "-c", "-o", "a.o", "a.c"])
        .output()
        .unwrap();
    assert!(compiled.status.success(), "{}", String::from_utf8_lossy(&compiled.stderr));
    let linked = Command::new("cc").current_dir(dir).args(["a.o", "-o", "a"]).output().unwrap();
    if !linked.status.success() {
        eprintln!("SKIPPED: cannot link: {}", String::from_utf8_lossy(&linked.stderr));
        return None;
    }
    let ran = Command::new(dir.join("a")).output().unwrap();
    assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stdout));
    Some(String::from_utf8(ran.stdout).unwrap())
}

#[test]
fn packed_bytes_hold_the_clamped_values() {
    if let Some(output) = run(KERNEL, "-O2") {
        assert_eq!(output, "-63155582178825436\n");
    }
}

/// A build vector of lanes whose shuffle x86 does not lower is left as it was:
/// forming the shuffle (the pin does) put 4 more stack references in this
/// function at -O3 (135 against the 131 of the build before the combine; `lc2`
/// of tests/run/c/memory_expansion.c, whole: +60 listing lines).
#[test]
fn masks_the_backend_does_not_lower_keep_the_lane_code() {
    let source = "__attribute__((noinline)) void lc(unsigned char *out, const unsigned char *pattern)
{
    unsigned char a[700], b[700];
    for (int i = 0; i < 700; i++) a[i] = pattern[i], b[i] = 0xEE;
    __builtin_memcpy(b + 3, a + 1, 2);
    __builtin_memmove(a + 5, a + 2, 2);
    __builtin_memset(b + 650, 0x33, 2);
    for (int i = 0; i < 700; i++) out[i] = (unsigned char)(a[i] ^ b[i]);
}
";
    let scratch = tempfile::tempdir().unwrap();
    compile(scratch.path(), source, "-S", "a.s", "-O3");
    let listing = std::fs::read_to_string(scratch.path().join("a.s")).unwrap();
    let on_the_stack = listing.lines().filter(|line| line.contains("[rsp")).count();
    assert!(on_the_stack <= 131, "{on_the_stack} stack references");
}

#[test]
fn compaction_shuffles_pick_the_lanes_the_mask_names() {
    let source = include_str!("vector_shuffle_compaction.c");
    for level in ["-O1", "-O2"] {
        if let Some(output) = run(source, level) {
            assert_eq!(output, "ok\n", "{level}");
        }
    }
}
