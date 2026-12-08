//! `floor`, `ceil`, `trunc`, `nearbyint`, `roundeven` and `round` were refused
//! ("a rounding intrinsic without its library call"): QuickrBasic's `pfpu.c`
//! did not compile for wasm. `rounding_native.expected` is the pin llc's -O2
//! assembly of `rounding_native.ll`: instructions, and calls for `round`.

mod common;

#[test]
fn rounding_intrinsics_are_the_pins_instructions() {
    let (made, expected) = common::made_and_expected("rounding_native");
    assert_eq!(made, expected);
}
