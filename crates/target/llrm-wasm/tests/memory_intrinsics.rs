//! `llvm.wasm.memory.grow`, `size`, `atomic.wait32`, `wait64` and `notify`
//! were refused ("intrinsic call ..."), so five QuickrBasic wasm files did not
//! compile. `memory_intrinsics.expected` is the pin llc's -O2 assembly of
//! `memory_intrinsics.ll`.

mod common;

#[test]
fn memory_intrinsics_are_the_pins_instructions() {
    let (made, expected) = common::made_and_expected("memory_intrinsics");
    assert_eq!(made, expected);
}
