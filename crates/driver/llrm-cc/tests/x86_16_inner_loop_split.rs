//! m16: a far tree walk kept its node address in a frame slot inside the inner
//! loop (`mov [bp-4],di; add [bp-4],si; ... mov bx,[bp-4]`) while the outer
//! counter sat in a register the inner loop never reads. The address's base
//! use confined the whole value to `bx`, so greedy could neither move it nor
//! split it (`tryInstructionSplit` saw no larger class).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::Path;
use std::process::Command;

const WALK: &str = r#"target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

define void @walk(ptr addrspace(1) %nodes, ptr addrspace(1) %keys, i16 %v, ptr %out) {
entry:
  br label %outer
outer:
  %i = phi i16 [ 0, %entry ], [ %i1, %done ]
  %w = phi i16 [ %v, %entry ], [ %w1, %done ]
  br label %inner
inner:
  %n = phi i16 [ 0, %outer ], [ %child, %inner ]
  %node = getelementptr inbounds [8 x i8], ptr addrspace(1) %nodes, i16 %n
  %k = load i16, ptr addrspace(1) %node, align 2
  %kp = getelementptr inbounds [2 x i8], ptr addrspace(1) %keys, i16 %k
  %key = load i16, ptr addrspace(1) %kp, align 2
  %lt = icmp slt i16 %key, %w
  %side = zext i1 %lt to i16
  %kids = getelementptr inbounds i8, ptr addrspace(1) %node, i16 2
  %cp = getelementptr inbounds [2 x i8], ptr addrspace(1) %kids, i16 %side
  %child = load i16, ptr addrspace(1) %cp, align 2
  %more = icmp sgt i16 %child, -1
  br i1 %more, label %inner, label %done
done:
  %slot = getelementptr inbounds [2 x i8], ptr %out, i16 %i
  store i16 %child, ptr %slot, align 2
  %w1 = add i16 %w, 3
  %i1 = add nuw nsw i16 %i, 1
  %end = icmp eq i16 %i1, 9
  br i1 %end, label %exit, label %outer
exit:
  ret void
}
"#;

/// The instructions of the inner loop: from the label its back edge names to
/// that back edge.
fn inner_loop(level: &str) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let dir = scratch::dir("m16innersplit");
    let (source, asm) = (dir.join("walk.ll"), dir.join("walk.s"));
    std::fs::write(&source, WALK).unwrap();
    let out = Command::new(target_dir::llc(&root))
        .args(["-march=i486", level, "-S", "-o"])
        .arg(&asm)
        .arg(&source)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let back = lines.iter().position(|line| line.starts_with("jns ")).expect("the inner loop's back edge");
    let label = format!("{}:", lines[back].trim_start_matches("jns ").trim());
    let head = lines[..back].iter().rposition(|line| *line == label).expect("the inner loop's label");
    lines[head + 1..=back].iter().map(|line| (*line).to_owned()).collect()
}

#[test]
fn for_size_the_inner_loop_keeps_the_node_address_in_a_register() {
    let body = inner_loop("-Os");
    assert!(!body.iter().any(|line| line.contains("[bp-")), "{body:#?}");
}

#[test]
fn at_speed_the_inner_loop_keeps_the_node_address_in_a_register() {
    let body = inner_loop("-O2");
    assert!(!body.iter().any(|line| line.contains("[bp-")), "{body:#?}");
}
