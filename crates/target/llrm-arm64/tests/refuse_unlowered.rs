//! An over-aligned object was refused by name; the frame now realigns for it,
//! and the address it hands out is a multiple of the alignment.

use std::process::Command;

const HEAD: &str = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\ntarget triple = \"aarch64-unknown-linux-gnu\"\n";

/// Compiles `body` and runs `f` from a C `main` under qemu: its exit status is
/// `f(n) & 63`.
fn address_modulo_64(body: &str) -> i32 {
    for tool in ["aarch64-linux-gnu-gcc", "qemu-aarch64"] {
        assert!(
            Command::new(tool).arg("--version").output().is_ok_and(|said| said.status.success()),
            "environment fault: {tool} is missing"
        );
    }
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    let (source, object, main, elf) = (dir.join("g.ll"), dir.join("g.o"), dir.join("m.c"), dir.join("g.elf"));
    std::fs::write(&source, format!("{HEAD}{body}")).unwrap();
    std::fs::write(&main, "long f(long);\nint main(void) { return (int)(f(40) & 63) + (int)(f(3000) & 63); }\n")
        .unwrap();
    let done = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-O2", "-o", object.to_str().unwrap(), source.to_str().unwrap()])
        .output()
        .expect("the driver runs");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let linked = Command::new("aarch64-linux-gnu-gcc")
        .args(["-static", main.to_str().unwrap(), object.to_str().unwrap(), "-o", elf.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(linked.status.success(), "{}", String::from_utf8_lossy(&linked.stderr));
    Command::new("qemu-aarch64").arg(&elf).status().unwrap().code().unwrap()
}

/// `alloca [64 x i8], align 64` got `add x0, sp, #16` (sp is 16 aligned) and
/// the mid-end folds `ptr & 63` to zero on the promised alignment; it was
/// refused. The frame now masks the stack pointer.
#[test]
fn an_object_aligned_past_the_stack_is_aligned() {
    let status = address_modulo_64(
        "define i64 @f(i64 %n) \"frame-pointer\"=\"all\" {\n  %a = alloca [64 x i8], align 64\n  store volatile i8 1, ptr %a\n  %i = ptrtoint ptr %a to i64\n  ret i64 %i\n}\n",
    );
    assert_eq!(status, 0, "an address off a multiple of 64 by {status}");
}

#[test]
fn a_dynamic_object_aligned_past_the_stack_is_aligned() {
    let status = address_modulo_64(
        "define i64 @f(i64 %n) \"frame-pointer\"=\"all\" {\n  %a = alloca i8, i64 %n, align 64\n  store volatile i8 1, ptr %a\n  %i = ptrtoint ptr %a to i64\n  ret i64 %i\n}\n",
    );
    assert_eq!(status, 0, "an address off a multiple of 64 by {status}");
}
