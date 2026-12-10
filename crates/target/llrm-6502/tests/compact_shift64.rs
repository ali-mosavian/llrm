//! A 64-bit shift by a variable linked the members that move whole bytes first
//! at every level, 271 B for the three against llvm-mos's bit loops:
//! shift64_variable read 908 B against 809 at -Os and 825 at -O1 (2026-12-07).
//! Where bytes are counted the calls are the bit loops (`[compact_bytes]`); -O2
//! and -O3 keep the faster members.

mod common;

use common::pipeline::datalayout;
use llrm_6502::driver::{Level, Request, assembly};

fn text(level: Level) -> String {
    let body: String = [("l", "shl"), ("r", "lshr"), ("s", "ashr")]
        .iter()
        .map(|(name, op)| format!("define i64 @{name}(i64 %x, i64 %n) {{\n  %v = {op} i64 %x, %n\n  ret i64 %v\n}}\n"))
        .collect();
    let ir = format!("target datalayout = \"{}\"\n{body}", datalayout());
    assembly(&ir, &Request::new(level)).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_variable_wide_shift_calls_the_bit_loop_where_bytes_are_counted() {
    for level in [Level::O1, Level::Os] {
        let text = text(level);
        for name in ["__ashldi3c", "__lshrdi3c", "__ashrdi3c"] {
            assert!(text.contains(name), "{name} at {level:?}:\n{text}");
        }
    }
    let speed = text(Level::O2);
    assert!(speed.contains("__ashldi3") && !speed.contains("di3c"), "the faster members at -O2:\n{speed}");
}
