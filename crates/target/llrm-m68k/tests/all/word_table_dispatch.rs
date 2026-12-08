//! A 68000 word jump table is laid right after its `jmp`. Tail duplication
//! copied the dispatch block of a switch with an unreachable default into each
//! predecessor, so the table's label was defined once per copy and the object
//! writer refused the module: `.LJTI_f_0 is defined twice` (QuickrBasic
//! console.c and link.c under `-fno-thread-jumps`; this fixture with the
//! default flags).

use llrm_m68k::driver::{Level, assembly, cpu_of};

const DISPATCH: &str = include_str!("../fixtures/word_table_dispatch_copied.ll");

#[test]
fn a_word_tables_dispatch_is_not_copied() {
    for level in [Level::O0, Level::O1] {
        let out = assembly(DISPATCH, cpu_of("68000").unwrap(), level).expect("compiles");
        assert!(out.contains("jmp\t(.LJTI_f_0,"), "premise: a word table at {level:?}:\n{out}");
        let defined = out.lines().filter(|line| line.trim() == ".LJTI_f_0:").count();
        assert_eq!(defined, 1, "the table's label at {level:?}:\n{out}");
    }
}
