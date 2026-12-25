//! `MachineBlockPlacement` runs after the last branch fold, and its order stays
//! where the function is not dearer for it.

use llrm_z80::compile::{effective, module_priced, text};
use llrm_z80::driver::{Level, Request};

/// `fcmp_all` -O2 `main` held 36 more unconditional `jp` than it needed (+108
/// B): blocks stayed in selection order, one jump per edge that did not follow
/// it. Placed, this reduction of its chains of loops has one (O1 -O3 were 3, 5
/// and 5).
#[test]
fn blocks_are_placed_so_edges_fall_through() {
    for level in [Level::O1, Level::O2, Level::O3] {
        let asm = text(include_str!("kernels/ir/block_placement.ll"), "f", 0, &Request::new(level)).unwrap();
        let jumps = asm.lines().filter(|line| line.trim().starts_with("jp ") && !line.contains(',')).count();
        assert!(jumps <= 2, "{level:?}: {jumps} unconditional jumps\n{asm}");
    }
}

fn bytes(
    ir: &str,
    level: Level,
) -> u32 {
    let request = effective(ir, &Request::new(level)).expect("chooses");
    module_priced(ir, &request).expect("prices").0
}

/// -Os and -Oz left the blocks in selection order, because placing every
/// function cost 175 B over the corpus: the two `jp` too many stayed here.
#[test]
fn a_size_build_places_the_blocks_that_get_smaller() {
    let ir = include_str!("kernels/ir/switch_dense_bit_tests.ll");
    for level in [Level::Os, Level::Oz] {
        let bytes = bytes(ir, level);
        assert!(bytes <= 42, "{level:?}: {bytes} B, 44 in selection order");
    }
}

/// -O1 to -O3 placed every function: a rotated loop put a `jr` out of range and
/// lz4 was 2 B larger than in selection order.
#[test]
fn a_placed_order_that_is_larger_is_not_kept() {
    let bytes = bytes(include_str!("kernels/ir/lz4.ll"), Level::O1);
    assert!(bytes <= 251, "{bytes} B, 253 placed");
}

/// The allocations competed in selection order and the winner was placed: one
/// that places worse won, and dot was 1 B larger than with every one placed.
#[test]
fn the_allocations_compete_in_the_order_the_level_keeps() {
    let bytes = bytes(include_str!("data/dot_signed_product_o1.ll"), Level::O1);
    assert!(bytes <= 358, "{bytes} B");
}

/// A copied or a kept return block was chosen with every jump priced at three
/// bytes: `place` of queens took 291 B over 290.
#[test]
fn a_return_block_is_copied_by_the_price_of_the_jumps_emitted() {
    for level in [Level::O1, Level::O2, Level::O3] {
        let bytes = bytes(include_str!("data/queens_o3.ll"), level);
        assert!(bytes <= 338, "{level:?}: {bytes} B");
    }
}
