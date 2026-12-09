//! Darwin packs a stack argument by its size, and the vector and array
//! placements there are not checked against the pin: a vector or block that
//! lands on Darwin's stack is refused by name. Compiled before, with Linux's
//! 8 and 16-byte slots.

use std::process::Command;

fn llc(args: usize) -> std::process::Output {
    let params = (0..args).map(|i| format!("<4 x i32> %a{i}")).collect::<Vec<_>>().join(", ");
    let ir = format!(
        "target datalayout = \"e-m:o-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n32:64-S128-Fn32\"\ntarget triple = \"arm64-apple-macosx\"\n\
         define <4 x i32> @g({params}) {{\n  %r = add <4 x i32> %a0, %a{}\n  ret <4 x i32> %r\n}}\n",
        args - 1
    );
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("g.ll");
    std::fs::write(&source, ir).unwrap();
    Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", "-o", dir.path().join("g.s").to_str().unwrap(), source.to_str().unwrap()])
        .output()
        .expect("the driver runs")
}

#[test]
fn a_vector_on_darwins_stack_is_refused_by_name() {
    let done = llc(9);
    assert_eq!(done.status.code(), Some(1), "{}", String::from_utf8_lossy(&done.stderr));
    assert!(String::from_utf8_lossy(&done.stderr).contains("on Darwin's stack"));
}

#[test]
fn vectors_in_registers_compile_on_darwin() {
    let done = llc(8);
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
}
