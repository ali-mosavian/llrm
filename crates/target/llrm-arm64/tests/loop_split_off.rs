//! The pin's AArch64 -O3 pipeline has no loop split: no `loop-split` pass in
//! `clang -O3 --target=aarch64-linux-gnu -mllvm -print-pipeline-passes` (0
//! matches of `split` but callsite-splitting and coro-split; the pin's
//! `loop-bound-split` is registered, not in any level). `loop_split` was on
//! for arm64 only: this loop ran as two (+420 B over QB at -O3, psys.o +5.5%).

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;
use llrm_mir::domtree::DomTree;
use llrm_mir::loopinfo::LoopInfo;

#[test]
fn a_loop_testing_its_counter_against_a_constant_stays_one_loop() {
    let mut program = driver::program(include_str!("data/loop_split_off.ll"), Platform::Linux).expect("parses");
    driver::optimized_at(&mut program, Level::O3).expect("optimizes");
    let (_, _, function) =
        program.modules[0].functions().find(|(_, global, _)| global.name.as_deref() == Some("f")).expect("@f");
    let tree = DomTree::of(function);
    let info = LoopInfo::analyze(function, || &tree);
    assert_eq!(info.top_level_loops().count(), 1, "{:#?}", program.modules[0]);
}
