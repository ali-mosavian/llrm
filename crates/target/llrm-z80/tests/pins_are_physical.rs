//! #11058 made a pinned value a register in the coalescer's copy order for every
//! target; 6502 grew +5,030 B at -Os (tests/run/c, 197 programs) and states
//! false. z80 keeps it (its -Os corpus is 1,123 B smaller).
use llrm_spike_mf::regalloc::Target;

#[test]
fn z80_keeps_pinned_copies_as_registers_in_the_copy_order() {
    assert!(llrm_z80::regalloc::Z80Registers::pins_are_physical());
}
