//! `LLRM_CHECK_MODULES` panicked ("declarations: the result kept is not what
//! working it out again gives") where a pass raised a global's alignment and
//! the analyses that list declarations were not told the global changed
//! (`tests/run/c/rep_count.c` and `idioms.c`, -O2 x86_32-dos). Needs
//! `LLRM_PIN_CLANG` and `LLRM_CLANG_M16`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = include_str!("../../../../tests/run/c/rep_count.c");

#[test]
fn a_global_whose_alignment_a_pass_raises_is_told_changed() {
    if !tools::needs("x86_32-dos") {
        return;
    }
    let dir = scratch::dir("checkmodules-alignment");
    std::fs::write(dir.join("f.c"), SOURCE).unwrap();
    let run = tools::cc("x86_32-dos")
        .env("LLRM_CHECK_MODULES", "1")
        .args(["-O2", "-w", "-c", "-o"])
        .arg(dir.join("f.o"))
        .arg(dir.join("f.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
}
