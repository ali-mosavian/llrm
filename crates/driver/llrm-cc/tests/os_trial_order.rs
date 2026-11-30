//! -Os trials added in a fixed order: a small saving kept first took the loops
//! a larger one needed, and the object grew over the compile that kept only
//! the larger one. split_loops, arm64: unrotated (-12 B) kept first left the
//! refused calls nothing to inline (-68 B alone): 312 B, not 256.
//! backward_move_after_far_access, x86-32: unrotated (-2 B) kept first left
//! the copy loop's -29 B nothing to save: 182 B, not 155. Needs `LLRM_LLC`.

#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

/// The code bytes of `source` at -Os: `.text*` of the ELF, `*_TEXT` of the
/// OMF.
fn code_bytes_at_os(
    target: &str,
    source: &str,
) -> i64 {
    let llc = tools::llc();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("os-trial-order-{}-{target}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let object = dir.join("a.o");
    let run = tools::cc(target)
        .env("LLRM_LLC", llc)
        .env("LLRM_ARM64_SYSROOT", "/")
        .args(["-Os", "-w", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/run/c").join(source))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    if !std::fs::read(&object).unwrap().starts_with(b"\x7fELF") {
        let records = llrm_omf::omf::read(&object).expect("an OMF object");
        return llrm_omf::omf::segments(&records)
            .into_iter()
            .flatten()
            .filter(|(name, _)| name.ends_with("_TEXT"))
            .map(|(_, length)| length)
            .sum();
    }
    let sizes = Command::new("size").arg("-A").arg(&object).output().unwrap();
    String::from_utf8_lossy(&sizes.stdout)
        .lines()
        .filter(|line| line.starts_with(".text"))
        .filter_map(|line| line.split_whitespace().nth(1)?.parse::<i64>().ok())
        .sum()
}

#[test]
fn at_os_the_unrotated_loop_does_not_displace_the_larger_inline_saving_on_arm64() {
    if !tools::needs("arm64-linux") {
        return;
    }
    let bytes = code_bytes_at_os("arm64-linux", "split_loops.c");
    assert!((100..=256).contains(&bytes), "{bytes} B: a smaller trial kept first displaced a larger one");
}

#[test]
fn at_os_the_unrotated_loop_does_not_displace_the_copy_loop_saving_on_x86_32() {
    if !tools::needs("x86_32-wat") {
        return;
    }
    let bytes = code_bytes_at_os("x86_32-wat", "backward_move_after_far_access.c");
    assert!((60..=155).contains(&bytes), "{bytes} B: a smaller trial kept first displaced a larger one");
}
