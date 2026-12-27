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

/// With `relaxed-atomics` every order was `seq_cst` and none was written: an
/// `acquire` load and an `acq_rel` add asked the engine for more than the
/// source did. A compare-exchange takes the merged order of its success and
/// failure.
#[test]
fn a_relaxed_atomic_keeps_the_order_it_was_written_with() {
    let (made, expected) = common::made_and_expected("atomics_relaxed");
    assert_eq!(made, expected);
}
