//! A computed-goto interpreter with 20 handlers on m32. At -O2 its dispatch was
//! one block with an indirect jump (2 in the object); the pin's post-allocation
//! tail duplication copies it into every handler (21). QuickrBasic's
//! `exec_loop` ran 20-24% more instructions per op on float programs (sng_math:
//! 282M against 222M) for the dispatch's copies. At -Os bytes decide: the
//! dispatch stays shared (DEVIATE TL4).
//! Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

/// Indirect jumps in the object of `m32_dispatch_unfactor.c` at `level`.
fn indirect_jumps(level: &str) -> usize {
    let llc = tools::llc();
    let dir = scratch::dir(&format!("x86-dispatch-unfactor-{}", level));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let object = dir.join("a.o");
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", llc)
        .args(["-march=i486", level, "-w", "-ffreestanding", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/m32_dispatch_unfactor.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn", "-M", "intel"]).arg(&object).output().unwrap();
    let listing = String::from_utf8_lossy(&dump.stdout);
    listing.lines().filter(|line| line.contains("jmp    DWORD PTR [")).count()
}

#[test]
fn a_computed_goto_dispatch_is_copied_into_each_handler() {
    let jumps = indirect_jumps("-O2");
    assert!(jumps >= 20, "{jumps} indirect jumps: the dispatch is still one shared block (the pin: 21)");
}

/// The dispatch fell under the pin's bound of ten instructions and was copied
/// 21 times at -Os, 458 -> 861 B (the pin: 861; shared, 416). Row
/// M32-OS-DISPATCH-FACTORED.
#[test]
fn an_os_dispatch_stays_shared_on_m32() {
    let jumps = indirect_jumps("-Os");
    assert_eq!(jumps, 1, "{jumps} indirect jumps at -Os");
}
