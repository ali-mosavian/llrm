//! The memo's contract, which every target's trial layer relies on: a result
//! is taken only under the key and reads that made it.

use std::cell::Cell;

use crate::memo::{Key, Keyed, Memo, without};

fn key(text: &str) -> Key {
    Key { text: text.into(), surroundings: "m".into(), settings: "s".into() }
}

/// `name` under `key` with the read `read`, counting how often `make` ran.
fn lower(
    memo: &Memo<u32, u32>,
    name: &str,
    key: Key,
    now: u32,
    made: &Cell<u32>,
) -> bool {
    memo.lowered(
        name,
        key,
        |read| *read == now,
        |a, b| a == b,
        || {
            made.set(made.get() + 1);
            Ok((7, vec![now]))
        },
    )
    .expect("lowers")
    .taken
}

/// Taken where key and read stand; lowered again where the text, the
/// surroundings or a read changed (a stale take is a silent miscompile).
#[test]
fn a_result_is_taken_only_under_its_key_and_reads() {
    let memo = Memo::default();
    let made = Cell::new(0);
    assert!(!lower(&memo, "f", key("a"), 1, &made));
    assert!(lower(&memo, "f", key("a"), 1, &made));
    assert!(!lower(&memo, "f", key("b"), 1, &made), "another text");
    assert!(!lower(&memo, "f", key("a"), 2, &made), "a read no longer stands");
    assert!(!lower(&memo, "g", key("a"), 1, &made), "another name");
    let mut other = key("a");
    other.surroundings = "n".into();
    assert!(!lower(&memo, "f", other, 1, &made), "another module around it");
    assert_eq!(made.get(), 5);
}

/// Inside `without` nothing is taken and nothing is kept for later.
#[test]
fn nothing_is_taken_inside_without() {
    let memo = Memo::default();
    let made = Cell::new(0);
    assert!(!without(|| lower(&memo, "f", key("a"), 1, &made)));
    assert!(!without(|| lower(&memo, "f", key("a"), 1, &made)));
    assert!(!lower(&memo, "f", key("a"), 1, &made), "kept nothing");
    assert_eq!(made.get(), 3);
}

/// `Keyed` makes a result once per key and not at all inside `without`.
#[test]
fn a_keyed_result_is_made_once_per_key() {
    let keyed: Keyed<u32, u32> = Keyed::default();
    let made = Cell::new(0);
    let get = |key| {
        keyed
            .get_or(key, || {
                made.set(made.get() + 1);
                Ok(key)
            })
            .expect("made")
    };
    assert_eq!((get(1), get(1), get(2)), (1, 1, 2));
    assert_eq!(made.get(), 2);
    without(|| get(1));
    assert_eq!(made.get(), 3);
}
