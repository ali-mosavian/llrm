//! x86-64 -O2: `uitofp <2 x i32>` to `<2 x double>` was scalarized (two
//! `movd`/`cvtsi2sd rax` and a stack round trip, 11 instructions;
//! window_recompute in QB, 208 B against the pin's 195). The pin zero-extends
//! the lanes, ORs in the mantissa of 2^52 and subtracts it
//! (`lowerUINT_TO_FP_v2i32`). Needs `LLRM_LLC`.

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
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/uitofp_v2i32.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let exe = dir.join(format!("a{level}.out"));
    let link = Command::new("cc").args(["-no-pie", "-o"]).arg(&exe).arg(&object).output().unwrap();
    assert!(link.status.success(), "{}", String::from_utf8_lossy(&link.stderr));
    (object, exe)
}

#[test]
fn a_converted_pair_of_unsigned_lanes_is_the_magic_constant_sequence_and_right() {
    let dir = scratch::dir("uitofp-v2i32");
    let (object, vector) = build(&dir, "-O2");
    let (_, scalar) = build(&dir, "-O0");
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn", "-M", "intel"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&dump.stdout);
    let conv: String = text
        .lines()
        .skip_while(|l| !l.contains("<conv>:"))
        .skip(1)
        .take_while(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(!conv.contains("cvtsi2sd"), "{conv}");
    assert!(!conv.contains("[rsp"), "{conv}");
    assert!(conv.contains("subpd"), "{conv}");
    let a = Command::new(&vector).output().unwrap();
    let b = Command::new(&scalar).output().unwrap();
    assert_eq!(a.stdout, b.stdout);
}
