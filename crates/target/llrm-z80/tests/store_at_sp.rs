//! A spilled word whose slot is the one SP points at is stored by the stack:
//! `ex (sp), hl`, or the old word dropped and the new one pushed.

use llrm_z80::compile::{prepare, text_in};
use llrm_z80::driver::{Level, Request};

const SUMS: &str = include_str!("data/loop_epilogue_sum_o2.ll");

/// The reload of that slot was `pop` and `push`, its store two loads through
/// IX: 6 B where 1 to 3 do (105 stores in 48 programs of `tests/run/c` at -O2).
#[test]
fn the_word_at_sp_is_replaced_on_the_stack() {
    let request = Request::new(Level::O2);
    let prepared = prepare(SUMS, &request).expect("prepares");
    let names: Vec<String> = prepared.names().map(str::to_owned).collect();
    let text: String = names
        .iter()
        .enumerate()
        .map(|(number, name)| text_in(&prepared, name, number, &request).expect("compiles"))
        .collect();
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let pushed_after = |drops: &dyn Fn(&str, &str) -> bool| {
        lines.windows(3).any(|three| {
            three[2].strip_prefix("push ").is_some_and(|stored| drops(three[0], three[1]) && stored != &three[1][4..])
        })
    };
    assert!(lines.contains(&"ex (sp), hl"), "a word nothing reads after:\n{text}");
    assert!(pushed_after(&|_, drop| drop.starts_with("pop ")), "a free pair takes the old word:\n{text}");
    assert!(pushed_after(&|one, two| (one, two) == ("inc sp", "inc sp")), "no pair is free:\n{text}");
}
