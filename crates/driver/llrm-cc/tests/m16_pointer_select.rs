//! A `select` of two pointers was branched in MIR before selection while the
//! same `select` of the integer of its width (`i16` for a near pointer, `i32`
//! for a far one, `ptr addrspace(1)`) went to the DAG's `EmitLoweredSelect`:
//! one type, two layouts (`mov ax, cx; test; je` against `mov ax, dx; test; je;
//! mov ax, cx`). A pointer is the integer of its width to the DAG.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::Path;
use std::process::Command;

const LAYOUT: &str = r#"target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3""#;

fn body(
    kind: &str,
    level: &str,
) -> String {
    let ir = format!(
        "{LAYOUT}\ndefine {kind} @pick(i16 %c, {kind} %a, {kind} %b) {{\n  %t = icmp eq i16 %c, 0\n  %r = select i1 %t, {kind} %a, {kind} %b\n  ret {kind} %r\n}}\n"
    );
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let dir = scratch::dir("m16ptrsel");
    let (source, asm) = (dir.join("pick.ll"), dir.join("pick.s"));
    std::fs::write(&source, ir).unwrap();
    let out = Command::new(target_dir::of(&root).join("release/llrm-llc"))
        .args(["-march=i386", level, "-S", "-o"])
        .arg(&asm)
        .arg(&source)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    text.lines()
        .skip_while(|line| !line.contains("proc near"))
        .skip(1)
        .take_while(|line| !line.contains("endp"))
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_near_pointer_select_lays_out_as_the_select_of_an_i16() {
    for level in ["-O1", "-O2", "-Os"] {
        let (pointer, integer) = (body("ptr", level), body("i16", level));
        assert_eq!(pointer, integer, "{level}: ptr and i16 select differently:\n{pointer}\n--\n{integer}");
    }
}

#[test]
fn a_far_pointer_select_lays_out_as_the_select_of_an_i32() {
    for level in ["-O1", "-O2", "-Os"] {
        let (pointer, integer) = (body("ptr addrspace(1)", level), body("i32", level));
        assert_eq!(pointer, integer, "{level}: far ptr and i32 select differently:\n{pointer}\n--\n{integer}");
    }
}
