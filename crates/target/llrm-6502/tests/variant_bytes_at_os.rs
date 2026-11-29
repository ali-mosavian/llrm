//! At -Os a module links the runtime variant (compact or speed multiply,
//! compact or speed division) with the fewer bytes, routines counted, and
//! clocks only break a tie. The speed variants were taken where their share of
//! the module's clocks repaid their share of its bytes, and the compact
//! multiply was kept though the speed one links fewer bytes: it returns
//! itself, the compact one jumps to the `out32_st` tail. Bytes below are of
//! the linked program (ld65 over the runtime archive, `ours_cr.py`), before ->
//! after. Needs `llrm-cc` built (`LLRM_CC`).

use std::process::Command;

mod common;
use common::pipeline::llrm_cc;

fn assembly(file: &str) -> String {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/run/c").join(file);
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("variant-bytes-{file}"));
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("out.s");
    let made = Command::new(llrm_cc())
        .current_dir(&dir)
        .args(["--target=6502-sim65", "-Os", "-S", "-w", "-o"])
        .arg(&out)
        .arg(&src)
        .output()
        .unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    std::fs::read_to_string(out).unwrap()
}

/// uint64_to_float: 202 -> 200 B (2,647 -> 2,244 clocks).
#[test]
fn the_speed_multiply_is_linked_where_it_is_the_fewer_bytes() {
    let text = assembly("uint64_to_float.c");
    assert!(text.contains("jsr __mulsi3_fast\n") && !text.contains("jsr __mulsi3\n"), "{text}");
}

/// idiv_loop_os: the speed remainder for its loop, 537 -> 403 B
/// (998,087 -> 2,305,310 clocks).
#[test]
fn the_compact_word_remainder_is_linked_where_it_is_the_fewer_bytes() {
    let text = assembly("idiv_loop_os.c");
    assert!(text.contains("jsr __modhi3c\n") && !text.contains("jsr __modhi3\n"), "{text}");
}

/// loop_interchange: the speed long remainder for its loop, 1,073 -> 947 B
/// (3.41M -> 11.27M clocks).
#[test]
fn the_compact_long_remainder_is_linked_where_it_is_the_fewer_bytes() {
    let text = assembly("loop_interchange.c");
    assert!(text.contains("jsr __modsi3\n") && !text.contains("__modsi3_fast"), "{text}");
}
