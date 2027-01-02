//! A price in a text table of the pin's, found where the text lies.
//!
//! # How it works
//! Each line is a key of words and its price (or `Invalid`), and the lines are
//! sorted by byte, so a lookup bisects the text. A map made on first use cost
//! every compile that asked for one price 1.06 M instructions for the
//! intrinsics (d_faces -O2) and 5 M for the vectors.
//!
//! # Example
//! `price(table, &["code-size", "sitofp 2xfloat 2xi16"])` reads the line
//! `code-size sitofp 2xfloat 2xi16 1`: `Some(Some(1))`.
//!
//! # Used by
//! `tti` (intrinsics) and `tti_vector`.

use std::cmp::Ordering;

/// The price of the line of `table` whose key is `words`: `None` where it has
/// no such line, `Some(None)` where the pin has no valid price.
pub(crate) fn price(
    table: &str,
    words: &[&str],
) -> Option<Option<i64>> {
    let key = || words.iter().flat_map(|word| word.bytes().chain([b' ']));
    let key_len = words.iter().map(|word| word.len() + 1).sum();
    let (mut low, mut high) = (0, table.len());
    while low < high {
        let middle = low + (high - low) / 2;
        let start = table[low..middle].rfind('\n').map_or(low, |at| low + at + 1);
        let end = table[start..].find('\n').map_or(table.len(), |at| start + at);
        let line = &table[start..end];
        match line.bytes().take(key_len).cmp(key()) {
            Ordering::Less => low = end + 1,
            Ordering::Greater => high = start,
            Ordering::Equal => return Some(line[key_len..].trim_end().parse().ok()),
        }
    }
    None
}
