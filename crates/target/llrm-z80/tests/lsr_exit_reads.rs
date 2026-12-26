//! LSR's end-biased solution gives way to the pin's where reads after the loop
//! would rebuild its base (DEVIATE LG3).

use llrm_z80::compile::{effective, module_prices};
use llrm_z80::driver::{Level, Request};

const HUFFMAN: &str = include_str!("data/huffman_decode_o3.ll");

/// A base a constant away from the pin's was counted as one to rebuild
/// (`maxcode + 2 * i + 34` for `+ 2`): huffman_decode's search counted up to a
/// limit it had to compare with, 2 B more than down to zero.
#[test]
fn a_base_a_constant_away_from_the_pins_is_not_rebuilt() {
    let chosen = effective(HUFFMAN, &Request::new(Level::O3)).expect("chooses");
    let bytes = module_prices(HUFFMAN, &chosen).unwrap().0;
    assert!(bytes <= 707, "{bytes} B priced, 709 counting up");
}
