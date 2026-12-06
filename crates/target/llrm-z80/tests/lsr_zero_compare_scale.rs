//! LSR scales a compare against zero only where the pin's `getExactSDiv`
//! proves the product does not wrap.

use llrm_z80::compile::{effective, module_prices};
use llrm_z80::driver::{Level, Request};

const IDIOMS: &str = include_str!("data/idioms_o2.ll");

/// The scaled zero compares of LG1/LG2 made idioms -O2 123 B and 35,544 T
/// larger and slower in the linked image than the pin's formulae (1698 B
/// priced).
#[test]
fn idioms_is_priced_with_the_pins_zero_compare_scales() {
    let chosen = effective(IDIOMS, &Request::new(Level::O2)).expect("chooses");
    let bytes = module_prices(IDIOMS, &chosen).unwrap().0;
    assert!(bytes <= 1698, "{bytes} B priced, the pin's formulae give 1698");
}
