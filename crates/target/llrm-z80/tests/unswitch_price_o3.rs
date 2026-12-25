//! DEVIATE Z80-UNROLL-SPEED-TRIAL: at -O3 the driver prices a non-trivial
//! unswitch against the module without it. queens -O3 copied the loop of
//! `place` for one invariant branch: 432 B / 4357696 T against -O2's 339 B /
//! 4248951 T, 90 B over SDCC's 342 B. The module without it is kept where it
//! prices lower, bytes first.

use llrm_transforms::trial::SpeedUnroll;
use llrm_z80::compile::{effective, module_priced};
use llrm_z80::driver::{Level, Request};

const QUEENS: &str = include_str!("data/queens_o3.ll");
const BUYS_CLOCKS: &str = include_str!("data/unswitch_buys_clocks_o3.ll");

#[test]
fn an_unswitch_that_only_grows_the_module_is_refused() {
    let request = Request::new(Level::O3);
    let chosen = effective(QUEENS, &request).expect("chooses");
    assert_eq!(chosen.unroll_variant, Some(SpeedUnroll::NoUnswitch));
    let (bytes, clocks) = module_priced(QUEENS, &chosen).unwrap();
    let (grown_bytes, grown_clocks) = module_priced(QUEENS, &request).unwrap();
    assert!(
        bytes + 40 <= grown_bytes && clocks <= grown_clocks,
        "{grown_bytes} B / {grown_clocks} T kept as {bytes} B / {clocks} T"
    );
}

/// -O3 kept an unswitch that bought clocks: loop_versioning was 308 B larger
/// for it.
#[test]
fn an_unswitch_that_buys_clocks_with_bytes_is_refused() {
    let request = Request::new(Level::O3);
    let chosen = effective(BUYS_CLOCKS, &request).expect("chooses");
    let without = Request { unroll_variant: Some(SpeedUnroll::NoUnswitch), ..request.clone() };
    let (bytes, _) = module_priced(BUYS_CLOCKS, &chosen).unwrap();
    let (grown_bytes, grown_clocks) = module_priced(BUYS_CLOCKS, &request).unwrap();
    let (other_bytes, other_clocks) = module_priced(BUYS_CLOCKS, &without).unwrap();
    assert!(
        other_bytes < grown_bytes && other_clocks > grown_clocks,
        "premise: {grown_bytes} B / {grown_clocks} T against {other_bytes} B / {other_clocks} T"
    );
    assert!(bytes <= other_bytes, "{bytes} B kept, {other_bytes} B without the unswitch");
}
