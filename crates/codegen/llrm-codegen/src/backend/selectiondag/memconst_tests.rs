//! `memcpy` from a constant array of integers, floats or bytes stores
//! immediates on the root (`getMemsetStringVal`); from a struct or a
//! variable it loads. Before, any constant source stopped the builder at
//! "memcpy from constant data".

use super::bundle_tests::{ours_with, pins};

#[test]
fn memcpy_from_constant_data_matches_the_pins_initial_dags() {
    let x86 = std::rc::Rc::new(llrm_x86::tti::X86::of_cpu("i486").expect("a cpu"));
    let (ours, pins) =
        (ours_with(include_str!("golden/memconst.ll"), Some(x86)), pins(include_str!("golden/memconst.pin.txt")));
    assert_eq!(ours.keys().collect::<Vec<_>>(), pins.keys().collect::<Vec<_>>());
    for (name, dumps) in &ours {
        assert_eq!(dumps, &pins[name], "function {name}");
    }
}
