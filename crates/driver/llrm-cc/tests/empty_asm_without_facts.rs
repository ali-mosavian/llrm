//! A compiler barrier, `asm volatile("" ::: "memory")`, on a target without
//! inline-assembly facts reached its backend, which stopped on it ("expected a
//! constant, found `asm`"): it holds no instruction and is dropped, as on x86.

#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn an_empty_asm_on_a_target_without_inline_asm_facts_is_dropped() {
    if !tools::needs("m68k-68000") {
        return;
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("empty-asm-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("b.c"),
        "int g;\nint f(int x) { g = x; __asm__ volatile(\"\" ::: \"memory\"); return g; }\n",
    )
    .unwrap();
    let run = tools::cc("m68k-68000")
        .args(["-O2", "-w", "-S", "-o"])
        .arg(dir.join("b.s"))
        .arg(dir.join("b.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
}

/// QuickrBasic's exec.c keeps a SINGLE apart with `__asm__("" : "+r"(p))`, an
/// asm that is not volatile: llrm-cc looked only for `asm sideeffect`, so it
/// reached the m68k llc ("expected a constant, found `asm`"). Its output is
/// its tied input.
#[test]
fn an_empty_asm_whose_output_is_its_input_compiles_without_facts() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("tied-asm-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("t.c"),
        "float f(float a, float b) { float p = a * b; __asm__(\"\" : \"+r\"(p)); return p; }\n",
    )
    .unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "m68k-68000")
        .args(["-O2", "-w", "-S", "-o"])
        .arg(dir.join("t.s"))
        .arg(dir.join("t.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
}

/// The tied asm makes its value opaque: a bitcast in its place let the
/// optimizer fold through it, and `p = 12; asm("" : "+r"(p)); return p + 1`
/// came out `moveq #13`. The block keeps 12 apart from the add.
#[test]
fn an_empty_asm_whose_output_is_its_input_is_not_folded_through() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("opaque-asm-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("o.c"), "int f(void) { int p = 12; __asm__(\"\" : \"+r\"(p)); return p + 1; }\n").unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "m68k-68000")
        .args(["-O2", "-w", "-S", "-o"])
        .arg(dir.join("o.s"))
        .arg(dir.join("o.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(dir.join("o.s")).unwrap();
    assert!(text.contains("#12") && !text.contains("#13"), "folded through the asm:\n{text}");
}
