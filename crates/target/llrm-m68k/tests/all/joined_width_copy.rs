//! A copy between widths joins as in the pin's coalescer: the shift's long
//! register is the xor's word, with no move between them. With m68k's switch
//! (C13) the copy stayed, `move.l %d1,%d0` after the shift (bit_test.c +2 B).

use llrm_m68k::driver::{Level, assembly, cpu_of};

const IR: &str = include_str!("../fixtures/joined_width_copy.ll");

#[test]
fn a_copy_between_widths_joins_with_no_move() {
    for cpu in ["68000", "68020"] {
        for level in [Level::Os, Level::O2] {
            let text = assembly(IR, cpu_of(cpu).unwrap(), level).unwrap();
            let moves: Vec<&str> = text
                .lines()
                .map(str::trim)
                .filter(|line| {
                    line.split_once(char::is_whitespace).is_some_and(|(op, operands)| {
                        op.starts_with("move") && operands.split(',').all(|one| one.trim().starts_with("%d"))
                    })
                })
                .collect();
            assert!(moves.is_empty(), "{cpu} {level:?}: {moves:?}\n{text}");
        }
    }
}
