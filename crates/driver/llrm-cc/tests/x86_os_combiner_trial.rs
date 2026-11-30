//! At -Os the combiner takes no reassociation (a rebuild is two instructions
//! for two), and the allocator's luck with the old order cost
//! bytes: wide_shift_by_one x86-32 205 B, int64_division x86-64 267 B, where
//! the rebuilt chains give 200 and 255. The module is assembled again with the
//! rule lifted and the smaller kept (COMBINER-OS-TRIAL). Needs `LLRM_LLC`.

#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::Path;
use std::process::Command;

/// The `.text` bytes of `tests/run/c/<program>.c` at -Os for `target`, as
/// `objdump -h` lists them.
fn text_bytes(
    target: &str,
    program: &str,
) -> u64 {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("os-combiner-trial-{target}-{program}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let object = dir.join("a.o");
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", target)
        .env("LLRM_LLC", target_dir::llc(&root))
        .args(["-Os", "-w", "-c", "-o"])
        .arg(&object)
        .arg(root.join("tests/run/c").join(format!("{program}.c")))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let heads = Command::new("objdump").arg("-h").arg(&object).output().unwrap();
    let heads = String::from_utf8_lossy(&heads.stdout).into_owned();
    let line = heads.lines().find(|line| line.split_whitespace().nth(1) == Some(".text")).expect("a .text section");
    u64::from_str_radix(line.split_whitespace().nth(2).unwrap(), 16).unwrap()
}

#[test]
fn a_chain_the_size_rule_left_is_rebuilt_where_the_object_is_smaller_on_x86_32() {
    let bytes = text_bytes("x86_32-linux", "wide_shift_by_one");
    assert!(bytes <= 200, "wide_shift_by_one -Os x86-32 .text is {bytes} B: the rebuilt chain gives 200");
}

#[test]
fn a_chain_the_size_rule_left_is_rebuilt_where_the_object_is_smaller_on_x86_64() {
    let bytes = text_bytes("x86_64-linux", "int64_division");
    assert!(bytes <= 255, "int64_division -Os x86-64 .text is {bytes} B: the rebuilt chain gives 255");
}
