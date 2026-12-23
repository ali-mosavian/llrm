//! AArch64 prefers selects to boolean arithmetic for a scalar, so the price of
//! `scmp`/`ucmp` there is two selects (`preferSelectsOverBooleanArithmetic`).

use llrm_arm64::tti::AArch64;
use llrm_mir::tti::Tti;

#[test]
fn arm64_prefers_selects_for_a_three_way_compare() {
    assert!(AArch64::of_cpu("generic").unwrap().prefers_selects_over_boolean_arithmetic());
}
