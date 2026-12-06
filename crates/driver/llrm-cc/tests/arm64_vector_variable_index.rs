//! arm64: a lane written (`insertelement`) or read (`extractelement`) at a
//! variable index was refused: the builder took no variable index, and then
//! the target's custom lowering declined it as one nobody ported, where the
//! pin's `SDValue()` has the legalizer go through the stack.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

#[test]
fn a_vector_lane_written_or_read_at_a_runtime_index_compiles() {
    let dir = scratch::dir("a64-vector-variable-index");
    for level in ["-O0", "-O1", "-O2"] {
        let object = dir.join("a.o");
        let run = tools::cc("arm64-linux")
            .args([level, "-w", "-c", "-o"])
            .arg(&object)
            .arg(tools::root().join("crates/driver/llrm-cc/tests/c/vector_variable_index.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
    }
}
