//! The copies of a function's incoming registers were made by value id, not in
//! parameter order: an owner pointer in AX and a size in EDX were copied EDX
//! first, so `mov esi, edx; mov di, ax; add esi, 15` kept the add apart from
//! its copy and the three-address `lea esi, [edx+15]` was lost: +3 B a call of
//! the QB runtime's `fh_alloc` (+46 B over the 230 programs of the Os gate).
//! Needs the pinned clang (`LLRM_PIN_CLANG`) and the Open Watcom headers
//! (tools/ow-fetch.sh).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn a_size_added_to_in_a_later_register_is_an_lea_at_m16_os() {
    if tools::require("LLRM_PIN_CLANG").is_none() || !tools::ow() {
        return;
    }
    let dir = scratch::dir("m16paramorder");
    let run = tools::cc("x86_16-wat")
        .env("LLRM_LLC", tools::llc())
        .args(["-Os", "-w", "-mabi=regparm3", "-S", "-o"])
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
