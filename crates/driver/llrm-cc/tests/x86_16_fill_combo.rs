//! m16: a constant fill at byte alignment was `rep stosb`. At -O2 a 1003-byte
//! fill ran 1003 trips where 501 `stosw` and a `stosb` store the same bytes;
//! at -Os a 16 KB clear ran 16384 trips where 8192 `stosw` take the same code
//! bytes.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::Path;
use std::process::Command;

const LAYOUT: &str = r#"target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3""#;

const FILLS: &str = "declare void @llvm.memset.p1.i16(ptr addrspace(1), i8, i16, i1)
declare void @llvm.memset.p0.i16(ptr, i8, i16, i1)

define void @even(ptr addrspace(1) %p) {
  call void @llvm.memset.p1.i16(ptr addrspace(1) align 1 %p, i8 0, i16 16384, i1 false)
  ret void
}

define void @odd(ptr %p) {
  call void @llvm.memset.p0.i16(ptr align 1 %p, i8 0, i16 1003, i1 false)
  ret void
}
";

/// The string stores of each function in the listing at `level`, with the
/// count they were given.
fn stores(level: &str) -> Vec<(String, Vec<String>)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let dir = scratch::dir("m16fillcombo");
    let (source, asm) = (dir.join("fills.ll"), dir.join("fills.s"));
    std::fs::write(&source, format!("{LAYOUT}\n{FILLS}")).unwrap();
    let out = Command::new(target_dir::llc(&root))
        .args(["-march=i386", level, "-S", "-o"])
        .arg(&asm)
        .arg(&source)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    let mut functions: Vec<(String, Vec<String>)> = Vec::new();
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_suffix(" proc near").or_else(|| line.strip_suffix(" proc far")) {
            functions.push((name.to_owned(), Vec::new()));
        } else if let Some((_, lines)) = functions.last_mut()
            && (line.contains("stos") || line.starts_with("mov cx,"))
        {
            lines.push(line.to_owned());
        }
    }
    functions
}

fn of<'a>(
    functions: &'a [(String, Vec<String>)],
    name: &str,
) -> &'a [String] {
    &functions.iter().find(|(one, _)| one.starts_with(&format!("_{name}"))).expect(name).1
}

#[test]
fn at_speed_a_byte_aligned_fill_is_words_then_a_byte() {
    let functions = stores("-O2");
    assert_eq!(of(&functions, "odd"), ["mov cx, 501", "rep stosw", "stosb"]);
}

#[test]
fn for_size_a_zero_fill_of_whole_words_is_words() {
    let functions = stores("-Os");
    assert_eq!(of(&functions, "even"), ["mov cx, 8192", "rep stosw"]);
    // a word unit would take a `stosb` more than bytes alone
    assert_eq!(of(&functions, "odd"), ["mov cx, 1003", "rep stosb"]);
}
