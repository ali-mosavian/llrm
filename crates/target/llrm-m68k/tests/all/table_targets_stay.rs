//! Early tail duplication took a word-table jump (`JMP32kw`) for a jump to
//! one block, rewired it past a case block that only jumped on and dropped
//! that block, while the jump still named it. Branch folding, reading a table
//! jump's blocks as its successors, panicked ("no entry found for key").

use llrm_m68k::driver::{Level, assembly, cpu_of};

#[test]
fn every_label_a_switch_names_is_defined() {
    for (cpu, level) in [("68020", Level::Os), ("68020", Level::O2), ("68000", Level::O2)] {
        let out = assembly(include_str!("../ir/switch_case_blocks.ll"), cpu_of(cpu).unwrap(), level).expect("compiles");
        let defined: Vec<&str> = out.lines().filter_map(|line| line.strip_suffix(':')).collect();
        for line in out.lines() {
            for word in line.split(|c: char| !(c.is_alphanumeric() || c == '.' || c == '_')) {
                if word.starts_with(".L") && !defined.contains(&word) {
                    panic!("{cpu} {level:?}: `{word}` is named and never defined:\n{out}");
                }
            }
        }
    }
}
