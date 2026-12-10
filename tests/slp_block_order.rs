//! SLP takes a block's phis and inserts before the next block's, in post
//! order: the latch's insert tree before the header's phi window.

mod common;

/// fpbench -O3 (x86_64): all phis of the function were tried before any
/// insert, so a 30-entry phi tree took the scalars the pin's 31-entry insert
/// tree (cost -79) takes: 308 instructions in `bench_fpbench`'s listing
/// against 303.
#[test]
fn the_latchs_insert_tree_is_made_before_the_headers_phi_window() {
    let scratch = tempfile::tempdir().unwrap();
    let directory = scratch.path();
    let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/bench/fpbench/fpbench.c")).unwrap();
    std::fs::write(directory.join("a.c"), source).unwrap();
    let output = common::cc::llrm_c()
        .current_dir(directory)
        .args(["-O3", "-w", "-m64", "-S", "-o", "a.s", "a.c"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let listing = std::fs::read_to_string(directory.join("a.s")).unwrap();
    let instructions = listing
        .lines()
        .filter(|line| {
            line.starts_with(|c: char| c == ' ' || c == '\t')
                && line.trim_start().starts_with(|c: char| c.is_ascii_lowercase())
        })
        .count();
    assert!(instructions <= 304, "{instructions} instructions");
}
