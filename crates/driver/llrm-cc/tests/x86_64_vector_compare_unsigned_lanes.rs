//! x86-64 -O2 and up: an unsigned compare of 8, 16 or 32-bit lanes always
//! flipped the sign bits (`pxor` and `pcmpgt`, a second constant per use). The
//! pin's `LowerVSETCC` takes `pminub`/`pmaxub` and `pcmpeqb` for bytes,
//! `psubus` and `pcmpeq` for words, and flips only when no operand is known
//! non-negative. QB's diag.c, suggest.c and symbols.c carried the flip.
//! Needs a host `cc` for the link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

const SOURCE: &str = "tests/c/vector_compare_unsigned_lanes.c";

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
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join(SOURCE))
        .output()
        .unwrap();
    assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
}

#[test]
fn unsigned_lane_compares_agree_with_the_pin() {
    let dir = scratch::dir("vector-compare-unsigned-lanes");
    let expected =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(SOURCE).with_extension("out")).unwrap();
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

/// Fails before the fix: `b_ult_c` was `pxor` and `pcmpgtb` (the sign flip),
/// 31 B of code and a second vector constant, where the pin has `pminub` and
/// `pcmpeqb`.
#[test]
fn unsigned_lane_compares_are_the_pins_instructions() {
    let dir = scratch::dir("vector-compare-unsigned-lanes-asm");
    let asm = dir.join("a.s");
    compile("-O2", &["-S"], &asm);
    let text = std::fs::read_to_string(&asm).unwrap();
    let cases: [(&str, &[&str], &[&str]); 8] = [
        ("b_ult_c", &["pminub", "pcmpeqb"], &["pxor", "pcmpgtb"]),
        ("b_ugt_c", &["pmaxub", "pcmpeqb"], &["pxor", "pcmpgtb"]),
        ("b_ule", &["pminub", "pcmpeqb"], &["pxor", "pcmpgtb"]),
        ("w_ult_c", &["psubusw", "pcmpeqw"], &["pxor", "pcmpgtw"]),
        ("w_ugt_c", &["psubusw", "pcmpeqw"], &["pxor", "pcmpgtw"]),
        ("b_ult_low", &["pcmpgtb"], &["pxor", "pminub", "pmaxub"]),
        ("b_ne_min", &["pcmpgtb"], &["pcmpeqb", "pxor"]),
        ("d_ne_max", &["pcmpgtd"], &["pcmpeqd", "pxor"]),
    ];
    for (name, wanted, unwanted) in cases {
        let text = body(&text, name);
        for instruction in wanted {
            assert!(text.contains(&format!("{instruction} ")), "{name}: no {instruction}\n{text}");
        }
        for instruction in unwanted {
            assert!(!text.contains(&format!("{instruction} ")), "{name}: has {instruction}\n{text}");
        }
    }
}
