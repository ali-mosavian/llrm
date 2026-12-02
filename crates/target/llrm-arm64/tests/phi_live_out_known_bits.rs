//! A phi of integer constants knows its upper bits are zero
//! (`ComputePHILiveOutRegInfo`, run per block by `SelectAllBasicBlocks` at
//! every level but none), so the `and x, 0xffff` of `icmp eq i16 %p, -1`
//! goes and the compare is `subs`. arm64 never ran it: the compare was
//! `bics` + `cbz` (QB `exec.c` -O1: 38 `bics` against the pin's 15).
//!
//! Pin: `llc -O1 -relocation-model=pic` on this IR prints `cmp w8, w23` for
//! `@f` (const-only phi: 0 `bics`) and `bics wzr, w23, w0` for `@g` (a call
//! result among the incomings: 1 `bics`). `--no-opt` keeps the mid-end from
//! turning the phi into a boolean.

use std::process::Command;

fn ir() -> String {
    let stores: String = (0..14).map(|at| format!("  store volatile i32 {at}, ptr %p\n")).collect();
    let function = |name: &str, handler: &str, incoming: &str| {
        format!(
            "define void @{name}(ptr %p) {{
entry:
  br label %loop
loop:
  %v = load volatile i32, ptr %p
  switch i32 %v, label %d [i32 0, label %x
                           i32 1, label %y]
x:
  call void @a()
  br label %join
y:
{handler}  br label %join
d:
  call void @b()
  br label %join
join:
  %q = phi i16 {incoming}
{stores}  %c = icmp eq i16 %q, -1
  br i1 %c, label %yes, label %no
yes:
  call void @a()
  br label %loop
no:
  call void @b()
  br label %loop
}}
"
        )
    };
    format!(
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"
target triple = \"aarch64-unknown-linux-gnu\"
declare i16 @h()
declare void @a()
declare void @b()
{}{}",
        function("f", "  call void @b()\n", "[-1, %x], [14, %y], [10, %d]"),
        function("g", "  %t = call i16 @h()\n", "[-1, %x], [%t, %y], [10, %d]"),
    )
}

#[test]
fn a_phi_of_constants_compares_with_subs_not_bics() {
    let scratch = tempfile::tempdir().unwrap();
    let source = scratch.path().join("f.ll");
    std::fs::write(&source, ir()).unwrap();
    let done = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", "--no-opt", "-o", "/dev/stdout", source.to_str().unwrap()])
        .output()
        .expect("the driver runs");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let asm = String::from_utf8_lossy(&done.stdout);
    let (f, g) = asm.split_once("\ng:").expect("both functions");
    let count = |text: &str| text.matches("bics").count();
    assert_eq!((count(f), count(g)), (0, 1), "bics in @f, @g (pin: 0, 1):\n{asm}");
}
