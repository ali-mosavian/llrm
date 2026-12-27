mod common;

use llrm_wasm::Width;
use llrm_wasm::dag::Options;
use llrm_wasm::driver::{Level, assembly};

/// The tail merge dropped a block's branch back to itself from its successor
/// list when it replaced the unconditional `br` at the end with a jump to the
/// shared tail: the block looked like it had one successor, the block
/// removal left a `br_if` to a block that was gone and `fold_branches`
/// indexed out of bounds (sieve -O1 failed to compile). With the edges right
/// the tail is shared (595 B before the pass, 562 after).
#[test]
fn a_loop_block_keeps_its_back_edge_when_its_tail_is_shared() {
    let ir = include_str!("ir/sieve_tail_merge.ll");
    let text = assembly(ir, Width::W32, Options { level: Level::O1, ..Options::default() }).unwrap();
    assert!(text.contains("bench_sieve:"), "{text}");
}

/// Two tails that differ only in which store is `volatile` stayed apart (the
/// memory operand was compared, which `isIdenticalTo` does not do): 7 more
/// instructions than the pin (whose block labels and comments the file leaves
/// out).
#[test]
fn tails_that_differ_in_a_volatile_flag_are_shared() {
    let (made, expected) = common::made_and_expected("tail_merge_memory_operands");
    assert_eq!(made, expected);
}

/// A function marked `optsize` was laid out for speed at -O2 (only the level
/// was asked): the shared exit was copied into `%base`. The pin's
/// `shouldOptimizeForSize` asks the function.
#[test]
fn an_optsize_function_is_laid_out_for_size_at_any_level() {
    let ir = include_str!("ir/recursive_join.ll");
    let exits = |ir: &str| {
        let text = assembly(ir, Width::W32, Options { level: Level::O2, ..Options::default() }).unwrap();
        text.lines().filter(|line| line.trim() == "return").count()
    };
    assert_eq!((exits(ir), exits(&ir.replace(") {", ") optsize {"))), (1, 0));
}
