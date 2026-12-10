//! `<2 x i32> % 11` was scalarized (`imul` and shifts a lane): `BuildSDIV` ran
//! only on legal types, so the divide was never made a multiply-high before
//! the type widened, and the legalizer had no `MULHS` to widen. The pin's
//! `QueryVT` is the widened type; the ladder is `pmuludq`. Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_remainder_of_two_lanes_by_a_constant_is_pmuludq_not_a_scalar_multiply() {
    let llc = tools::llc();
    let dir = scratch::dir("narrow-vector-divide");
    let object = dir.join("a.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O2", "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/narrow_vector_divide.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn", "-M", "intel"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&dump.stdout);
    assert!(text.matches("pmuludq").count() >= 4, "{text}");
    assert!(!text.contains("imul"), "{text}");
}

/// recsum -O2 ran 190,364 instructions against the pin's 187,375 once the
/// divide was vectorized: the odd lanes of a widened constant were shuffled
/// every trip, its pool loads were not hoisted (a bitcast of the load lost its
/// invariance) and the shuffles under the high-half sum read lanes nothing
/// uses.
#[test]
fn a_vectorized_remainder_loop_has_the_pins_shuffles_and_no_constant_load() {
    let llc = tools::llc();
    let dir = scratch::dir("narrow-vector-loop");
    let object = dir.join("a.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O2", "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/narrow_vector_loop.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn", "-M", "intel"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&dump.stdout);
    let lines: Vec<&str> = text.lines().collect();
    // The innermost backward branch of the vector loop: `jne` up to its target.
    let (at, target) = lines
        .iter()
        .enumerate()
        .find_map(|(at, line)| {
            let jump = line.split('\t').nth(1)?.trim().strip_prefix("jne")?.trim().to_string();
            let address = jump.split_whitespace().next()?.to_string();
            let top = lines[..at].iter().position(|l| l.trim_start().starts_with(&format!("{address}:")))?;
            (lines[top..at].iter().any(|l| l.contains("pmuludq"))).then_some((at, top))
        })
        .expect("a vector loop");
    let body = &lines[target..at];
    assert_eq!(body.iter().filter(|l| l.contains("pshufd")).count(), 8, "{}", body.join("\n"));
    assert!(!body.iter().any(|l| l.contains("movaps") && l.contains("[rip")), "{}", body.join("\n"));
}
