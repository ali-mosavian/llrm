//! X87-FIMUL: on a 486 `(i + j) * 0.5` is `fld [K]; fimul [i]`, where the pin
//! has `fild [i]; fmul [K]` (x_matmul_f -576 clocks of 66,532, same bytes).
//! Where the integer form is no cheaper (pentium) the pair stays. Needs
//! `LLRM_LLC`.

#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

fn assembly(cpu: &str) -> String {
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-w", "-S", "-o", "-", "-fno-unwind-tables"])
        .arg(format!("-march={cpu}"))
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/fimul_pool_cell.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    String::from_utf8_lossy(&run.stdout).into_owned()
}

#[test]
fn a_486_multiplies_an_integer_cell_by_a_pooled_float_with_fimul() {
    let text = assembly("i486");
    assert!(text.contains("fimul dword ptr [") && !text.contains("fild"), "{text}");
}

#[test]
fn a_pentium_keeps_fild_and_fmul() {
    let text = assembly("pentium");
    assert!(text.contains("fild dword ptr [") && !text.contains("fimul"), "{text}");
}
