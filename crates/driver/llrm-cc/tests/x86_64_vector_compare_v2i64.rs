//! x86-64 -O1 and up: a compare of `<2 x i64>` lanes (`==`, `<`, `>=`, unsigned
//! orders, sign tests) stopped the compile with `CannotSelect("SetCC")`: SSE2
//! has no `pcmpgtq` or `pcmpeqq`. `LowerVSETCC` makes them from `pcmpgtd` and
//! `pcmpeqd` on the halves. The program prints what the pin's clang prints.
//! Needs a host `cc` for the link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

fn compile(
    level: &str,
    extra: &[&str],
    out: &Path,
) {
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-m64", "-fno-pic", level, "-w"])
        .args(extra)
        .arg("-o")
        .arg(out)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/vector_compare_v2i64.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
}

#[test]
fn quad_lane_compares_compile_and_agree_with_the_pin() {
    let dir = scratch::dir("vector-compare-v2i64");
    let expected =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/vector_compare_v2i64.out"))
            .unwrap();
    for level in ["-O1", "-O2", "-O3"] {
        let object = dir.join("a.o");
        compile(level, &["-c"], &object);
        let exe = dir.join("a.out");
        let link = Command::new("cc").args(["-static", "-no-pie", "-o"]).arg(&exe).arg(&object).output().unwrap();
        assert!(link.status.success(), "{}", String::from_utf8_lossy(&link.stderr));
        let out = Command::new(&exe).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected, "{level}");
    }
}

fn body<'a>(
    text: &'a str,
    name: &str,
) -> &'a str {
    let start = format!("{name} proc near");
    let end = format!("{name} endp");
    text.split(start.as_str()).nth(1).and_then(|rest| rest.split(end.as_str()).next()).expect("a body")
}

/// The pin's sequences: `pcmpeqd` and `pshufd` and `pand` for equality; the
/// compare of the high halves, or of equal high halves the compare of the low
/// ones (`pcmpgtd`, `pcmpeqd`, three `pshufd`, `pand`, `por`).
#[test]
fn quad_lane_compares_are_the_pins_instructions() {
    let dir = scratch::dir("vector-compare-v2i64-asm");
    let asm = dir.join("a.s");
    compile("-O2", &["-S"], &asm);
    let text = std::fs::read_to_string(&asm).unwrap();
    let expected: [(&str, &[&str]); 4] = [
        ("eq", &["pcmpeqd", "pshufd", "pand"]),
        ("gt", &["pxor", "pcmpgtd", "pcmpeqd", "pshufd", "pand", "por"]),
        ("ugt", &["pxor", "pcmpgtd", "pcmpeqd", "pshufd", "pand", "por"]),
        ("above_minus_one", &["pcmpgtd", "pshufd"]),
    ];
    for (name, instructions) in expected {
        let text = body(&text, name);
        for instruction in instructions {
            assert!(text.contains(&format!("{instruction} ")), "{name}: no {instruction}\n{text}");
        }
        assert!(!text.contains("[rsp") && !text.contains("pextr"), "{name}:\n{text}");
    }
}
