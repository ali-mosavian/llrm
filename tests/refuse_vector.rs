//! A vector in the IR is refused, not a panic, where the target has no vector
//! values (x86-32, x86-16). x86-64 has them, and the code must be right.
//!
//! `<4 x i32>` reached `combine_shared::width` and panicked ("an integer", exit
//! 101); it is refused as isel refuses a type with no registers, exit 1.

use std::process::Command;

/// x86-64 compiles the vector add, and a C caller gets the four sums, one of
/// them wrapped. The expected refusal here went stale and left the tip red.
#[test]
fn a_vector_add_on_x86_64_returns_the_four_sums() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    std::fs::write(
        dir.join("g.ll"),
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\ntarget triple = \"x86_64-unknown-linux-gnu\"\n\
         define <4 x i32> @g(<4 x i32> %a, <4 x i32> %b) {\n  %r = add <4 x i32> %a, %b\n  ret <4 x i32> %r\n}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("main.c"),
        "#include <stdio.h>\n\
         typedef unsigned v4 __attribute__((vector_size(16)));\n\
         v4 g(v4, v4);\n\
         int main(void) {\n\
         \x20 volatile v4 a = {1, 2, 3, 0xffffffffu}, b = {10, 200, 3000, 5};\n\
         \x20 v4 r = g(a, b);\n\
         \x20 printf(\"%u %u %u %u\\n\", r[0], r[1], r[2], r[3]);\n\
         \x20 return 0;\n\
         }\n",
    )
    .unwrap();
    let done = Command::new(env!("CARGO_BIN_EXE_llrm-llc"))
        .current_dir(dir)
        .args(["-o", "g.o", "g.ll"])
        .output()
        .expect("the driver runs");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let linked = Command::new("cc").current_dir(dir).args(["main.c", "g.o", "-o", "a"]).output().unwrap();
    if !linked.status.success() {
        eprintln!("SKIPPED: cannot link: {}", String::from_utf8_lossy(&linked.stderr));
        return;
    }
    let ran = Command::new(dir.join("a")).output().unwrap();
    assert!(ran.status.success());
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "11 202 3003 4\n");
}

/// The DOS targets of `llrm-llc` (`-m32`).
#[test]
fn a_vector_value_is_refused_not_a_panic_x86_32() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    let source = dir.join("g.ll");
    std::fs::write(
        &source,
        "target datalayout = \"e-p:32:32-i8:8-i16:16-i32:32-i64:32-f32:32-f64:32-f80:32-n8:16:32-S32\"\ntarget triple = \"i386-unknown-linux-gnu\"\n\
         define <4 x i32> @g(<4 x i32> %a, <4 x i32> %b) {\n  %r = add <4 x i32> %a, %b\n  ret <4 x i32> %r\n}\n",
    )
    .unwrap();
    let done = Command::new(env!("CARGO_BIN_EXE_llrm-llc"))
        .args(["-m32", "-S", "-o", dir.join("g.s").to_str().unwrap(), source.to_str().unwrap()])
        .output()
        .expect("the driver runs");
    let stderr = String::from_utf8_lossy(&done.stderr);
    assert_eq!(done.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("a <4 x i32> value"), "{stderr}");
}

/// The DOS targets of `llrm-llc` (`-m16`).
#[test]
fn a_vector_value_is_refused_not_a_panic_x86_16() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    let source = dir.join("g.ll");
    std::fs::write(
        &source,
        "target datalayout = \"e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3\"\ntarget triple = \"i386-unknown-unknown-code16\"\n\
         define <4 x i32> @g(<4 x i32> %a, <4 x i32> %b) {\n  %r = add <4 x i32> %a, %b\n  ret <4 x i32> %r\n}\n",
    )
    .unwrap();
    let done = Command::new(env!("CARGO_BIN_EXE_llrm-llc"))
        .args(["-m16", "-S", "-o", dir.join("g.s").to_str().unwrap(), source.to_str().unwrap()])
        .output()
        .expect("the driver runs");
    let stderr = String::from_utf8_lossy(&done.stderr);
    assert_eq!(done.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("a <4 x i32> value"), "{stderr}");
}
