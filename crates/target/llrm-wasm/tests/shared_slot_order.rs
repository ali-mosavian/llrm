use std::path::Path;
use std::process::Command;

/// `%b` shares `%a`'s slot from its first use. StackColoring groups before
/// selection here, so the DAG still saw two objects and put the store to `%b`
/// before the load of `%a`: `f(0, v)` returned `v`.
#[test]
fn a_shared_slot_is_read_before_its_next_holder_writes_it() {
    let ir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ir/shared_slot_order.ll");
    let out = Command::new(env!("CARGO_BIN_EXE_llrm-wasm-llc"))
        .args(["-O2", "-S", "-o", "-"])
        .arg(ir)
        .output()
        .expect("llrm-wasm-llc");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8_lossy(&out.stdout);
    // One 64-byte slot for both, or the order proves nothing.
    assert!(text.contains("i32.const\t64\n\ti32.sub"), "{text}");
    assert!(text.find("i32.load").unwrap() < text.find("i32.store").unwrap(), "{text}");
}
