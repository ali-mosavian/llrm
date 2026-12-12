//! -O1 unrolls as the pin's thresholds say; m64 states no rule of its own.

use llrm_mir::target::OperationCosts;
use llrm_target::Target;

use crate::M64;

/// Both m64 -O1 unroll rules (a full unroll only where the code does not
/// grow, and a trial of one that does) held QB m64 -O1 at 0.9317 of the
/// instructions it runs without them (478 of 505 programs more than 1%
/// slower, song.bas +15.9%) and the C corpus at 0.953, for 23,422 B of text.
/// -O1 is judged by instructions; m32 dropped its trial for the same reason.
#[test]
fn test_m64_states_no_o1_unroll_rule() {
    let layout = M64.layout();
    let prices = llrm_target::CpuPrices {
        costs: Vec::new(),
        prefix: 1,
        address_stall: 0,
        registers: 6,
        call_registers: 3,
        float_registers: 0,
        address_forms: Vec::new(),
        operations: OperationCosts::default(),
        spaces: layout.spaces.roles,
        private: None,
        calling: None,
        foreign: llrm_target::Foreign::none(),
        ports: M64.flat_ports(),
    };
    let tti = (M64.cost_model())(&prices).tti().expect("m64 states its cost model");
    assert!(!tti.unroll_never_grows_at_o1(), "a full unroll at -O1 waits for the code not to grow");
    assert_eq!(tti.unroll_trial_threshold(), None, "a growing unroll is tried at -O1");
}
