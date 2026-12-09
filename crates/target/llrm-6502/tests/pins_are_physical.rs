//! #11058 made a pinned value a register in the coalescer's copy order for every
//! target; 6502 grew +5,030 B at -Os (tests/run/c, 197 programs) and states
//! false. Only 6502 does.
use llrm_spike_mf::regalloc::Target;

#[test]
fn only_6502_leaves_pinned_copies_in_the_ordinary_order() {
    assert!(!llrm_6502::alloc::Mos::<false>::pins_are_physical());
    assert!(!llrm_6502::alloc::Mos::<true>::pins_are_physical());
}
