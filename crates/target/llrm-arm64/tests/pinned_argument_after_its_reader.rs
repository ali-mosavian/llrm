//! Sink-and-fold took a register `add` or `eor` (`ADDXrr`, `EORXrr`) as dearer
//! than a move, so it did not make the argument in `x0` at its copy: `add x9, x19, x9;
//! neg w1, w0; mov x0, x9` (QB funcs.o `func_right`, +4 B a call). The pin
//! makes `add x0, x19, x8` after the `neg`.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

#[test]
fn an_argument_is_made_in_its_register_after_the_last_read_of_it() {
    let asm = driver::assembly(include_str!("data/pinned_argument_after_its_reader.ll"), Platform::Linux, Level::Os)
        .expect("lowers");
    assert!(asm.contains("add x0, x19"), "the address is made in x0:\n{asm}");
    assert!(asm.contains("eor x0, x"), "the mask is made in x0:\n{asm}");
}
