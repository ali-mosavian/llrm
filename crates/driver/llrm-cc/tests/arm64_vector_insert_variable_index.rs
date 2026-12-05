//! arm64: a vector filled lane by lane in a loop (`insertelement` at a variable
//! index) was refused: the builder took no variable index, and then the
//! target's `LowerINSERT_VECTOR_ELT` declined it as a custom lowering nobody
//! ported where the pin's `SDValue()` has the legalizer spill, store and
//! reload.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

#[test]
fn a_vector_filled_lane_by_lane_in_a_loop_compiles() {
    let dir = scratch::dir("a64-vector-insert-variable-index");
    for level in ["-O0", "-O1", "-O2"] {
        let object = dir.join("a.o");
        let run = tools::cc("arm64-linux")
            .args([level, "-w", "-c", "-o"])
            .arg(&object)
            .arg(tools::root().join("crates/driver/llrm-cc/tests/c/vector_insert_variable_index.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
    }
}
