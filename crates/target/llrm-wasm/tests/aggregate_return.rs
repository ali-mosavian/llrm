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

/// A phi of `{ i32, i64 }` was refused the same way, the case `table.c` had:
/// each of its registers has its own type.
#[test]
fn a_phi_of_an_aggregate_keeps_each_parts_type() {
    let (made, expected) = common::made_and_expected("aggregate_phi");
    assert_eq!(made, expected);
}
