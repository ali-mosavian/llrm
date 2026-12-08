//! A function returning `{ ptr, i32 }` was refused ("a wasm signature with
//! Struct"), so QuickrBasic's `table.c` did not compile at -O1.
//! `aggregate_return.expected` is the pin llc's -O2 assembly of
//! `aggregate_return.ll`.

mod common;

#[test]
fn an_aggregate_is_passed_by_its_parts() {
    let (made, expected) = common::made_and_expected("aggregate_return");
    assert_eq!(made, expected);
}
