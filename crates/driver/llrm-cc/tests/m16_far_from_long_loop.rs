//! A far pointer made from a `long` (`inttoptr i32`) was taken by
//! CodeGenPrepare's cast sinking for a register rename and made again in the
//! loop that reads it. Isel holds a far pointer as a selector and an offset, so
//! every trip of a -Os copy loop rebuilt both selectors from the `long`
//! (`shld ecx, esi, 16; mov es, cx` before each access).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::Path;
use std::process::Command;

const LAYOUT: &str = r#"target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3""#;

const COPY: &str = "define void @copy(i32 %a, i32 %b) {
entry:
  %src = inttoptr i32 %a to ptr addrspace(1)
  %dst = inttoptr i32 %b to ptr addrspace(1)
  br label %loop

loop:
  %i = phi i16 [ 0, %entry ], [ %n, %loop ]
  %s = getelementptr i8, ptr addrspace(1) %src, i16 %i
  %v = load i8, ptr addrspace(1) %s
  %d = getelementptr i8, ptr addrspace(1) %dst, i16 %i
  store i8 %v, ptr addrspace(1) %d
  %n = add i16 %i, 1
  %c = icmp eq i16 %n, 128
  br i1 %c, label %exit, label %loop

exit:
  ret void
}
";

/// The listing's lines from the loop's label to its backward branch.
fn loop_body(level: &str) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let dir = scratch::dir("m16farlong");
    let (source, asm) = (dir.join("copy.ll"), dir.join("copy.s"));
    std::fs::write(&source, format!("{LAYOUT}\n{COPY}")).unwrap();
    let out = Command::new(target_dir::of(&root).join("release/llrm-llc"))
        .args(["-march=i386", level, "-S", "-o"])
        .arg(&asm)
        .arg(&source)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let back = lines.iter().position(|line| line.starts_with("jne ")).expect("a backward branch");
    let label = format!("{}:", &lines[back][4..]);
    let head = lines.iter().position(|line| *line == label).expect("the loop's label");
    lines[head + 1..=back].iter().map(|line| (*line).to_owned()).collect()
}

#[test]
fn a_far_pointer_made_from_a_long_has_its_selectors_set_before_the_loop() {
    for level in ["-O1", "-O2", "-Os"] {
        let body = loop_body(level);
        let set = body
            .iter()
            .filter(|line| line.starts_with("mov es,") || line.starts_with("mov fs,") || line.starts_with("mov gs,"))
            .count();
        assert_eq!(set, 0, "{level}: a segment register is set on every trip:\n{}", body.join("\n"));
    }
}
