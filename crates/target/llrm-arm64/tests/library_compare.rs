//! `memcmp(p, q, n) == 0` stayed a `memcmp` call on arm64 Linux: the target's
//! library did not state `bcmp`, so `SimplifyLibCalls` never formed it.

use llrm_arm64::driver;
use llrm_arm64::machine::Platform;

fn compare_for_equality(platform: Platform) -> String {
    let text = format!(
        "target datalayout = \"e-m:o-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n32:64-S128-Fn32\"
target triple = \"{}\"
declare i32 @memcmp(ptr, ptr, i64)
define i1 @same(ptr %p, ptr %q, i64 %n) {{
  %r = call i32 @memcmp(ptr %p, ptr %q, i64 %n)
  %c = icmp eq i32 %r, 0
  ret i1 %c
}}
",
        platform.triple()
    );
    driver::assembly(&text, platform, true).expect("lowers")
}

/// The pin's calls: `clang --target=aarch64-linux-gnu -Os` makes it `bcmp`,
/// `--target=arm64-apple-macos13` leaves it `memcmp`.
#[test]
fn a_memcmp_tested_for_equality_calls_bcmp_where_the_library_has_it() {
    let linux = compare_for_equality(Platform::Linux);
    assert!(linux.contains("bcmp") && !linux.contains("memcmp"), "{linux}");
    let darwin = compare_for_equality(Platform::Darwin);
    assert!(darwin.contains("memcmp") && !darwin.contains("bcmp"), "{darwin}");
}
