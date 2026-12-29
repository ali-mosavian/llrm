//! data_int64 -Os: `main` holds a 64-bit divide and constant 64-bit shifts, so
//! its alternative is the inline shifts and the speed divide together. That
//! alternative was taken for its clocks, `__divdi3` for `__s_divdi3`, in the
//! larger module.

use llrm_z80::compile::text;
use llrm_z80::driver::{Level, Request};

#[test]
fn a_long_long_divide_beside_constant_shifts_is_the_size_routine_at_os() {
    let ir = include_str!("data/data_int64_os.ll");
    let asm = text(ir, "main", 0, &Request::new(Level::Os)).expect("compiles");
    assert!(asm.contains("call __s_divdi3") && !asm.contains("call __divdi3"), "{asm}");
}
