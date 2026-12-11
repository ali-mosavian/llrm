//! CS2 sank a select's arm whatever it read. An arm that does not read the
//! other operand saves no copy: `mode == 4 ? 2 : 1` chained into a shift count
//! was `and edx, 255; mov ecx, edx` on its own path instead of one `movzx`
//! (m32 -O3 spill_store_order +0.2% instructions, from one such site).
//! The arm on the other operand stays sunk (x_adler -6.7%). Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

/// The listing of `function` alone, built at -O2.
fn listing(function: &str) -> String {
    let llc = tools::llc();
    let dir = scratch::dir("x86-cs2-other-operand");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let object = dir.join("a.o");
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", llc)
        .args(["-march=i486", "-O2", "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/m32_cs2_other_operand.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn", "-M", "intel"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&dump.stdout).into_owned();
    let from = text.find(&format!("<{function}>:")).expect("the function is in the object");
    text[from..].split("\n\n").next().unwrap().to_owned()
}

#[test]
fn a_flag_arm_that_does_not_read_the_other_operand_is_not_sunk() {
    let text = listing("bits_of");
    assert!(text.contains("movzx"), "the flag is extended by one movzx:\n{text}");
    assert!(!text.contains("and "), "no `and edx, 255` on a path of its own:\n{text}");
}

#[test]
fn an_arm_on_the_other_operand_is_done_in_place_under_the_branch() {
    let text = listing("reduce");
    let lines: Vec<&str> = text.lines().collect();
    let branch = lines.iter().position(|line| line.contains("\tj")).expect("a branch");
    let add = lines.iter().position(|line| line.contains("add ")).expect("the subtraction");
    assert!(add > branch, "the operation follows the branch, no copy of x before it:\n{text}");
    assert!(!lines[..branch].iter().any(|line| line.contains("mov    eax,ecx")), "{text}");
}
