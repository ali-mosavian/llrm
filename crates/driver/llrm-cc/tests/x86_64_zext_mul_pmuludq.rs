//! x86-64 -O2: `(unsigned long)a[i] * a[i]` over a vector of zero-extended
//! 32-bit lanes was three `pmuludq`, two shifts and two adds a pair of lanes
//! (synth_init in QB: 2,467 B against the pin's 1,698): the unpack with zero
//! (`punpckldq x, 0`) had no known bits, so the high halves of the operands
//! were not known zero. The pin multiplies the low halves alone, one `pmuludq`
//! a pair. Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

fn build(
    dir: &Path,
    level: &str,
) -> (std::path::PathBuf, std::path::PathBuf) {
    let object = dir.join(format!("a{level}.o"));
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", tools::llc())
        .args([level, "-w", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/zext_mul_pmuludq.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let exe = dir.join(format!("a{level}.out"));
    let link = Command::new("cc").args(["-no-pie", "-o"]).arg(&exe).arg(&object).output().unwrap();
    assert!(link.status.success(), "{}", String::from_utf8_lossy(&link.stderr));
    (object, exe)
}

#[test]
fn a_product_of_zero_extended_lanes_is_one_pmuludq_a_pair_and_right() {
    let dir = scratch::dir("zext-mul-pmuludq");
    let (object, vector) = build(&dir, "-O2");
    let (_, scalar) = build(&dir, "-O0");
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&dump.stdout);
    let start = text.find("<f>:").unwrap();
    let end = text[start..].find("\n\n").map_or(text.len(), |at| start + at);
    let body = &text[start..end];
    assert_eq!(body.matches("pmuludq").count(), 2, "one pmuludq a pair of lanes, no partial products:\n{body}");
    assert!(!body.contains("psllq"), "the high partial products are shifted back in:\n{body}");
    let out = |exe: &Path| String::from_utf8(Command::new(exe).output().unwrap().stdout).unwrap();
    assert_eq!(out(&vector), out(&scalar), "the vector product differs from -O0");
}

/// The first form of the known-bits walk of a `BITCAST` it had no rule for (a
/// narrowing one) called itself forever: `tests/run/c/loop_interchange.c` at
/// -O2 never finished compiling (10 minutes against 0.1 s).
#[test]
fn a_bitcast_the_known_bits_walk_has_no_rule_for_does_not_hang_the_compile() {
    let dir = scratch::dir("known-bits-bitcast-terminates");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/run/c/loop_interchange.c");
    let mut child = tools::cc("x86_64-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-w", "-c", "-o"])
        .arg(dir.join("a.o"))
        .arg(source)
        .spawn()
        .unwrap();
    let start = std::time::Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > std::time::Duration::from_secs(120) {
            child.kill().unwrap();
            panic!("loop_interchange.c did not finish compiling in 120 s");
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    assert!(child.wait().unwrap().success());
}

/// With the known bits of `MUL_IMM` ported, `x * 11` of a zero-extended byte
/// gained a `movzx rcx, ecx` the pin does not emit (accumulator_forms +2
/// instructions, gapped_insertion_sort_words O3 +17).
#[test]
fn a_zero_extended_byte_times_eleven_has_no_movzx_of_the_product() {
    let llc = tools::llc();
    let dir = scratch::dir("mul-imm-zext");
    let asm = dir.join("a.s");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O2", "-w", "-S", "-o"])
        .arg(&asm)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/mul_imm_zext.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(asm).unwrap();
    assert!(!text.contains("movzx rcx, ecx"), "{text}");
}
