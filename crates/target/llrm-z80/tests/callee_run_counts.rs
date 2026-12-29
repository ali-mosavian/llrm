//! A divide of a function that a loop nest calls 10,000 times took the speed
//! routines at -Os for a few hundred bytes more.

use llrm_z80::compile::text;
use llrm_z80::driver::{Level, Request};

#[test]
fn a_divide_in_a_function_a_loop_nest_calls_is_the_size_routines_at_os() {
    let ir = include_str!("data/divide_in_loop_nest.ll");
    let divide = text(ir, "divide", 1, &Request::new(Level::Os)).expect("compiles");
    assert!(divide.contains("call __s_divdi3") && divide.contains("call __s_udivdi3"), "{divide}");
    assert!(!divide.contains("call __divdi3") && !divide.contains("call __udivdi3"), "{divide}");
}
