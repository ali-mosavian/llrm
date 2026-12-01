//! The m16 clang writes a label's address as `bitcast (ptr addrspace(1)
//! blockaddress(..) to ptr)`. Before, the backend refused it ("cast of a far
//! pointer") and the parser took the label for the function's first block, so
//! `jump_to(1, 10)` at -O1 returned 0: tests/run computed_goto failed on
//! x86-m16.

#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::Path;
use std::process::Command;

const IR: &str = r#"target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"
define i16 @jump_to(i16 %0, i16 %1) {
  %3 = icmp eq i16 %0, 0
  %4 = select i1 %3, ptr bitcast (ptr addrspace(1) blockaddress(@jump_to, %7) to ptr), ptr bitcast (ptr addrspace(1) blockaddress(@jump_to, %5) to ptr)
  indirectbr ptr %4, [label %5, label %7]

5:
  %6 = add i16 %1, 1
  br label %9

7:
  %8 = shl i16 %1, 1
  br label %9

9:
  %10 = phi i16 [ %6, %5 ], [ %8, %7 ]
  ret i16 %10
}
"#;

#[test]
fn a_label_address_through_an_address_space_bitcast_picks_its_label() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let source = dir.join(format!("bacast-{}.ll", std::process::id()));
    let asm = dir.join(format!("bacast-{}.s", std::process::id()));
    std::fs::write(&source, IR).unwrap();
    let out = Command::new(target_dir::of(&root).join("release/llrm-llc"))
        .args(["-march=i386", "-O1", "-S", "-o"])
        .arg(&asm)
        .arg(&source)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    assert!(text.contains("je ") || text.contains("jne "), "the condition picks no label:\n{text}");
    assert!(
        text.contains("inc ") && (text.contains("shl ") || text.contains("add ax, ax")),
        "a label is gone:\n{text}"
    );
}
