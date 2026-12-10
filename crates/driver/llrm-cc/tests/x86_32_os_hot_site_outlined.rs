//! A `static inline` helper the loop of `collect` calls was copied into the
//! loop at -Os, where its operands stay live across the loop's other call and
//! spill: 167 B, against gcc's 151 B (it keeps the call). The finished object
//! decides, a site in a loop included (OS-OUTLINE-HOT). Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

/// The listing of `collect` alone, built at `level`.
fn collect(level: &str) -> String {
    let llc = tools::llc();
    let dir = scratch::dir(&format!("x86-hot-site-outlined{level}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let object = dir.join("a.o");
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", llc)
        .args(["-march=i486", level, "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/m32_os_hot_site_outlined.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn", "-M", "intel"]).arg(&object).output().unwrap();
    let text = String::from_utf8_lossy(&dump.stdout).into_owned();
    let from = text.find("<collect>:").expect("collect is in the object");
    text[from..].split("\n\n").next().unwrap().to_owned()
}

#[test]
fn a_helper_called_in_a_loop_stays_a_call_at_os_where_the_copy_grows_the_object() {
    let text = collect("-Os");
    let calls = text.lines().filter(|line| line.contains("call") && line.contains("slot")).count();
    assert_eq!(
        calls, 2,
        "the loop's copy of `slot` was made, one call is left (167 B, gcc 151 B, both kept 120 B):\n{text}"
    );
}

/// The trial is a size one: at -O2 the copy in the loop stays.
#[test]
fn the_same_helper_stays_inlined_in_the_loop_at_o2() {
    let text = collect("-O2");
    let calls = text.lines().filter(|line| line.contains("call") && line.contains("slot")).count();
    assert_eq!(calls, 0, "-O2 keeps the copy in the loop:\n{text}");
}
