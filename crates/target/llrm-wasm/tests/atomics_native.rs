//! With the `atomics` feature every atomic was still lowered as a plain
//! access: `atomicrmw` and `cmpxchg` were refused ("`rmwadd` is not lowered
//! without atomics yet"), so five QuickrBasic wasm files did not compile.
//! `atomics_native.expected` is the pin llc's -O2 assembly of
//! `atomics_native.ll`.

mod common;

#[test]
fn atomics_with_the_feature_are_the_pins_instructions() {
    let (made, expected) = common::made_and_expected("atomics_native");
    assert_eq!(made, expected);
}
