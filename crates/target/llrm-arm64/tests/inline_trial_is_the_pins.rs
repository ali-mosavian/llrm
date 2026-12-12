//! The SZ2 inline trial runs as the pin-shaped defaults say on arm64.

use llrm_arm64::tti::AArch64;
use llrm_mir::tti::Tti;

/// The generic profile raised the trial's caller limit to 20,000 and ran the
/// trial's copy through the light cleanup list. Against the shared default
/// (300, whole list) that was 52 B and 416 B apart in QB -Os bytes, and cost
/// `jpeg_fixed` -Os 126.45 G instructions to compile against 92.28 G.
#[test]
fn the_trial_uses_the_shared_caller_limit_and_the_whole_simplify_list() {
    for cpu in ["generic", "apple-m1"] {
        let tti = AArch64::of_cpu(cpu).unwrap();
        assert_eq!(tti.inline_trial_caller_limit(), 300, "{cpu}");
        assert!(!tti.inline_trial_light_simplify(), "{cpu}");
    }
}
