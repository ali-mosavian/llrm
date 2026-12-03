//! A `select` of two pointers was branched in MIR before selection while the
//! same `select` of the integer of its width (`i16` for a near pointer, `i32`
//! for a far one, `ptr addrspace(1)`) went to the DAG's `EmitLoweredSelect`:
//! one type, two layouts (`mov ax, cx; test; je` against `mov ax, dx; test; je;
//! mov ax, cx`). A pointer is the integer of its width to the DAG. A far
//! pointer chosen between two constants (the QB text runtime's screen segment)
//! rebuilt the pair from its halves: ten instructions with `movzx` and `or`,
//! six now.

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
    compile(&ir, level)
}

fn compile(
    ir: &str,
    level: &str,
) -> String {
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
fn a_far_pointer_chosen_between_two_constants_is_not_rebuilt_from_its_halves() {
    let far = |value: i64| format!("ptr addrspace(1) inttoptr (i32 {value} to ptr addrspace(1))");
    let ir = format!(
        "{LAYOUT}\ndefine ptr addrspace(1) @pick(i16 %c) {{\n  %t = icmp eq i16 %c, 0\n  %r = select i1 %t, {}, {}\n  ret ptr addrspace(1) %r\n}}\n",
        far(-1342177280),
        far(-1207959552)
    );
    for level in ["-O1", "-O2", "-Os"] {
        let text = compile(&ir, level);
        let insns = text.lines().filter(|line| !line.ends_with(':')).count();
        assert!(
            insns <= 6 && !text.contains("movzx") && !text.contains("or eax"),
            "{level}: {insns} instructions:\n{text}"
        );
    }
}
