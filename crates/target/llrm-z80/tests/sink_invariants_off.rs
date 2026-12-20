//! z80 is the one target that opts out of the pin's `sinkUnusedInvariants`
//! (DEVIATE SINKINV-Z80): with it on the public corpus was 1,183 B larger.

use llrm_mir::tti::Tti;

#[test]
fn z80_does_not_sink_unused_invariants_and_still_folds_select_to_cmp() {
    let tti = llrm_z80::tti::Z80Tti::new();
    assert!(!tti.sinks_unused_invariants());
    assert!(tti.folds_select_to_cmp());
}
