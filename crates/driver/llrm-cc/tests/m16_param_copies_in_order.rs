//! The copies of a function's incoming registers were made by value id, not in
//! parameter order: an owner pointer in AX and a size in EDX were copied EDX
//! first, so `mov esi, edx; mov di, ax; add esi, 15` kept the add apart from
//! its copy and the three-address `lea esi, [edx+15]` was lost: +3 B a call of
//! the QB runtime's `fh_alloc` (+46 B over the 230 programs of the Os gate).
//! Needs the pinned clang (`LLRM_PIN_CLANG`) and the Open Watcom headers
//! (tools/ow-fetch.sh).

#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::Path;
use std::process::Command;

#[test]
fn a_size_added_to_in_a_later_register_is_an_lea_at_m16_os() {
    if std::env::var_os("LLRM_PIN_CLANG").is_none() || !llrm_cc::ow_present() {
        eprintln!("skipped: LLRM_PIN_CLANG is not set or the Open Watcom tree is missing (tools/ow-fetch.sh)");
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("m16paramorder-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "x86_16-wat")
        .env(
            "LLRM_LLC",
            std::env::var_os("LLRM_LLC").unwrap_or_else(|| target_dir::of(&root).join("release/llrm-llc").into()),
        )
        .args(["-Os", "-w", "-S", "-o"])
        .arg(dir.join("d.s"))
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/m16_param_copies_in_order.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let asm = std::fs::read_to_string(dir.join("d.s")).unwrap();
    assert!(
        asm.lines().any(|line| line.trim().starts_with("lea e") && line.contains("[edx+15]")),
        "the size is copied, then added to:\n{asm}"
    );
}
