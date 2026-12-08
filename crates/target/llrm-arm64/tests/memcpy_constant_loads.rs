//! `AArch64TargetLowering::shouldConvertConstantLoadToIntImm`: a constant of a
//! copy from a global is an immediate only where it is cheap to build. Each row
//! is the pin's llc (d1106deb71cc, aarch64-unknown-linux-gnu -O2, 2026-12-07)
//! on `memcpy` of that constant.

use llrm_arm64::tti::AArch64;
use llrm_mir::tti::Tti;

#[test]
fn a_constant_is_an_immediate_only_where_the_pin_finds_it_cheap() {
    let tti = AArch64::of_cpu("generic").unwrap();
    let immediate = [
        (0x1234_0000u64, 64),
        (0x1234_0000_0000, 64),
        (0x0f0f_1234, 64),
        (0xffff_ffff_ffff_edcb, 64),
        (0xffff_edcb_ffff_ffff, 64),
        (0x1_0000_0001, 64),
        (0x9abc_0f0f, 32),
        (0xedcb_ffff, 32),
        (0xffff_edcb, 32),
    ];
    let load = [
        (0x0f0f_0000_0000_0000u64, 64),
        (0x1234_0f0f_0000_0000, 64),
        (0x9abc_1234_0000_1234, 64),
        (u64::MAX, 64),
        (0xffff_ffff, 32),
    ];
    for (value, bits) in immediate {
        assert!(tti.converts_constant_load_to_int_imm(value.into(), bits), "{value:#x} i{bits} is loaded");
    }
    for (value, bits) in load {
        assert!(!tti.converts_constant_load_to_int_imm(value.into(), bits), "{value:#x} i{bits} is an immediate");
    }
}
