//! Early tail duplication removed a block that another fell into without a
//! jump, and the predecessor lost its edge: a phi listed a block that was no
//! predecessor, and QB's `sugg_events` panicked in the allocator ("range ends
//! mid block with no uses"). `ir/early_td_fallthrough.ll` is that function
//! reduced to 44 lines.

use llrm_m68k::driver::{Level, assembly, cpu_of};

#[test]
fn a_block_falling_into_a_removed_one_keeps_its_edge() {
    let out = assembly(include_str!("../ir/early_td_fallthrough.ll"), cpu_of("68020").unwrap(), Level::O2);
    assert!(out.is_ok(), "{:?}", out.err());
}
