//! `float::back` found a vector or float form by spelling every candidate name
//! and comparing it: 119 `format!`s an operation, 75 Mi of a 2.9 G compile of
//! one module. Naming the instruction of a form the producer makes allocates
//! nothing.

use llrm_support::alloc_count::counted;

use super::tests::{function, instructions};
use super::*;

#[test]
fn making_the_instruction_of_a_float_form_allocates_nothing() {
    let ops: Vec<Op> = instructions().into_iter().map(Op::I).collect();
    let lowered = to_lir(&function(ops)).expect("every form maps");
    let forms: Vec<Semantics> = lowered.body.iter_insns().filter_map(|insn| insn.what.clone()).collect();
    // The first call makes the table of names; the premise counts the forms.
    let floats: Vec<&Semantics> = forms.iter().filter(|what| float::back(what).is_some()).collect();
    assert!(floats.len() > 150, "the premise: the fixture holds {} float and vector forms", floats.len());
    let (_, made) = counted(|| {
        for what in &floats {
            std::hint::black_box(float::back(what));
        }
    });
    assert_eq!(made, 0, "{made} allocations to make {} instructions", floats.len());
}
