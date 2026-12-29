//! LSR scales a compare against zero by an even factor only where the pin's
//! `getExactSDiv` proves the product does not wrap, and by an odd one always.

use llrm_z80::compile::{effective, module_prices};
use llrm_z80::driver::{Level, Request};

const IDIOMS: &str = include_str!("data/idioms_o2.ll");
const RECSUM: &str = include_str!("data/recsum_o1.ll");

/// The scaled zero compares of LG1/LG2 made idioms -O2 123 B and 35,544 T
/// larger and slower in the linked image than the pin's formulae (1698 B
/// priced).
#[test]
fn idioms_is_priced_with_the_pins_zero_compare_scales() {
    let chosen = effective(IDIOMS, &Request::new(Level::O2)).expect("chooses");
    let bytes = module_prices(IDIOMS, &chosen).unwrap().0;
    assert!(bytes <= 1698, "{bytes} B priced, the pin's formulae give 1698");
}

/// Both halves were off for the even one's sake: recsum's loop over `n * 3`
/// kept a second counter for its exit, 17 B more.
#[test]
fn a_loop_that_steps_by_three_ends_on_that_counter() {
    for level in [Level::O1, Level::O2, Level::Os] {
        let chosen = effective(RECSUM, &Request::new(level)).expect("chooses");
        let bytes = module_prices(RECSUM, &chosen).unwrap().0;
        assert!(bytes <= 177, "{level:?}: {bytes} B priced");
    }
}
