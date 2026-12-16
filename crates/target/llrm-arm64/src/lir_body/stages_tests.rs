//! The register classes of the target were built again for each of the phase
//! runs of a function (`run_early`, `eliminate_phis`: four a function with the
//! two before and after the arm64 passes): 47 Mi of a 2.9 G compile of one
//! module. They are made once per thread.

use super::stages::{classes_built, eliminate_phis, run_early};
use super::tests::{function, instructions};
use super::*;

#[test]
fn the_register_classes_are_made_once_for_all_the_phase_runs() {
    let ops: Vec<Op> = instructions().into_iter().take(8).map(Op::I).collect();
    for _ in 0..3 {
        let mut body = function(ops.clone());
        run_early(&mut body, false).expect("the early phases run on the fixture");
        eliminate_phis(&mut body, false).expect("the phi phases run on the fixture");
    }
    assert_eq!(classes_built(), 1, "the classes made for 6 phase runs");
}
