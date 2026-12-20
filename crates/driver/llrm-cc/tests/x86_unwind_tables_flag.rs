//! `-fno-asynchronous-unwind-tables` leaves `.eh_frame` out. The backend
//! declared call frame information for every function whatever the IR said, so
//! every m32/m64 object carried it (a QB module m32: 2,292 of 5,088 B, which
//! read as ours 425 KB against gcc 364 KB). Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn has_eh_frame(
    target: &str,
    flags: &[&str],
) -> bool {
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    let dir = scratch::dir(&format!("unwind-flag-{}", CALLS.fetch_add(1, Ordering::Relaxed)));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let object = dir.join("a.o");
    let run = tools::cc(target)
        .env("LLRM_LLC", tools::llc())
        .args(["-Os", "-w", "-c", "-o"])
        .arg(&object)
        .args(flags)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/unwind_tables_flag.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let sections = Command::new("readelf").args(["-S", "-W"]).arg(&object).output().unwrap();
    String::from_utf8_lossy(&sections.stdout).contains(".eh_frame")
}

#[test]
fn no_asynchronous_unwind_tables_leaves_eh_frame_out_on_m64() {
    assert!(!has_eh_frame("x86_64-linux", &["-fno-asynchronous-unwind-tables"]));
}

#[test]
fn m32_rows_pass_no_asynchronous_unwind_tables_and_get_no_eh_frame() {
    assert!(!has_eh_frame("x86_32-linux", &["-march=i486"]));
}

/// The fix must not drop the frames a function asks for.
#[test]
fn unwind_tables_stay_where_asked_for() {
    assert!(has_eh_frame("x86_64-linux", &[]), "m64 default is -fasynchronous-unwind-tables");
    assert!(has_eh_frame("x86_32-linux", &["-march=i486", "-fasynchronous-unwind-tables"]));
}
