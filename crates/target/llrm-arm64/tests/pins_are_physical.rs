//! #11058 made a pinned value a register in the coalescer's copy order for every
//! target; 6502 grew +5,030 B at -Os (tests/run/c, 197 programs) and states
//! false. arm64 keeps it.
use llrm_spike_mf::regalloc::Target;

#[test]
fn arm64_keeps_pinned_copies_as_registers_in_the_copy_order() {
    assert!(<llrm_arm64::lir_view::Arm64 as Target>::pins_are_physical());
}
