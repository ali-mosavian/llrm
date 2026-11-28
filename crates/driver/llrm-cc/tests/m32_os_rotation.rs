//! m32 (i486) -Os: the rotation trials (ROTATION-HOT) keep the smaller module,
//! a tie broken by the clocks, priced with its `fxch`es. One module per case:
//! the trial keeps or puts back a module's rotations together.

#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::Path;
use std::process::Command;

fn compiled(file: &str) -> String {
    static CALLS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("m32osrot-{}-{call}", std::process::id()));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let done = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "x86_32-linux")
        .env(
            "LLRM_LLC",
            std::env::var_os("LLRM_LLC").unwrap_or_else(|| target_dir::of(&root).join("release/llrm-llc").into()),
        )
        .args(["-Os", "-w", "-S", "-march=i486", "-mabi=sysv", "-o"])
        .arg(dir.join("d.s"))
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c").join(file))
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    std::fs::read_to_string(dir.join("d.s")).unwrap()
}

fn function(
    asm: &str,
    name: &str,
) -> Vec<String> {
    let start = asm.lines().position(|line| line.trim() == format!("{name} proc near")).expect("the function");
    asm.lines()
        .skip(start)
        .take_while(|line| line.trim() != format!("{name} endp"))
        .map(|line| line.trim().to_owned())
        .collect()
}

/// A counted loop rotated is 5 bytes larger for fewer clocks (floats -Os:
/// 112,090 clk against clang's rotated 111,087); 8 B a loop kept it. At -Os
/// bytes decide (ruling of 2026-11-28): the exit test stays at the top.
#[test]
fn test_a_counted_loop_that_grows_rotated_stays_unrotated() {
    let body = function(&compiled("m32_os_rotation_count.c"), "bench_floats");
    assert!(body.iter().any(|line| line.starts_with("jmp ")), "the larger rotated loop was kept:\n{}", body.join("\n"));
}

/// The rotated loop of a tail recursion holds two `fxch` a trip, 4 clocks each
/// on the 486, which the work model counted as one unit (recfloat -Os: 39,091
/// clk rotated to 46,090).
#[test]
fn test_a_rotation_that_adds_fxch_is_not_kept() {
    let body = function(&compiled("m32_os_rotation_fxch.c"), "decay_all");
    let exchanges = body.iter().filter(|line| line.starts_with("fxch")).count();
    assert!(exchanges <= 1, "{exchanges} `fxch` in the loop:\n{}", body.join("\n"));
}
