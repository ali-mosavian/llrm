//! A `<4 x i64>` truncated to `<4 x i32>` took two `pshufd` and a `punpcklqdq`
//! on x86-64; the pin shuffles the halves `[0, 2, 4, 6]`: one `shufps`.

use std::process::Command;

const KERNEL: &str = r#"typedef long long v4 __attribute__((vector_size(32)));
typedef int w4 __attribute__((vector_size(16)));
w4 narrow(v4 x) { return __builtin_convertvector(x, w4); }
"#;

#[test]
fn a_quadword_vector_truncates_to_doublewords_with_one_shufps() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    std::fs::write(dir.join("a.c"), KERNEL).unwrap();
    let compiled = Command::new(env!("CARGO_BIN_EXE_llrm-cc"))
        .current_dir(dir)
        .env("LLRM_CC_TARGET", "x86_64-linux")
        .args(["-m64", "-O2", "-S", "-o", "a.s", "a.c"])
        .output()
        .unwrap();
    assert!(compiled.status.success(), "{}", String::from_utf8_lossy(&compiled.stderr));
    let listing = std::fs::read_to_string(dir.join("a.s")).unwrap();
    let body = listing.split("narrow proc").nth(1).unwrap().split("narrow endp").next().unwrap();
    assert!(body.contains("shufps"), "{body}");
    assert!(!body.contains("punpcklqdq") && !body.contains("pshufd"), "{body}");
}
