//! m32: tails on a cycle that end in a branch are merged as the pin does
//! (`tail_merge_pin_faithful`); with the guard on, `run` kept a sixth `cmp`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

fn compiled(level: &str) -> String {
    let dir = scratch::dir(&format!("m32tm-{level}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let done = tools::cc("x86_32-linux")
        .env("LLRM_LLC", tools::llc())
        .args([level, "-w", "-S", "-march=i486", "-mabi=sysv", "-o"])
        .arg(dir.join("d.s"))
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/m32_tail_merge_on_cycle.c"))
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    std::fs::read_to_string(dir.join("d.s")).unwrap()
}

#[test]
fn test_handlers_ending_in_one_range_check_share_it_on_a_cycle() {
    for level in ["-O1", "-O2"] {
        let asm = compiled(level);
        let compares = asm.lines().filter(|line| line.trim().starts_with("cmp ")).count();
        assert_eq!(compares, 5, "{level}: the pin has 5 compares, an unshared tail has 6:\n{asm}");
    }
}
