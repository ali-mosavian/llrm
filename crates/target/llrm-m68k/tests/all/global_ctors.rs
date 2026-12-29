//! `llvm.global_ctors` is an `.init_array` of the functions for each priority,
//! lowest first (`emitXXStructorList`): two QB modules were
//! refused "constructors and destructors are not supported".

use llrm_m68k::driver::{Level, assembly, cpu_of};

#[test]
fn constructors_are_an_init_array_in_priority_order() {
    let source = include_str!("../data/global_ctors.ll");
    let text = assembly(source, cpu_of("68000").unwrap(), Level::O2).unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(tables(&text), [(".init_array.101", "early"), (".init_array", "late")], "{text}");
}

/// The section and first function of each table of loader calls.
fn tables(text: &str) -> Vec<(&str, &str)> {
    text.split("\t.section\t")
        .filter(|one| one.starts_with(".init_array") || one.starts_with(".fini_array"))
        .map(|one| (one.split(',').next().unwrap(), one.split(".long\t").nth(1).unwrap().lines().next().unwrap()))
        .collect()
}

/// They were refused: "destructors are not supported".
#[test]
fn destructors_are_a_fini_array_for_each_priority() {
    let source = include_str!("../data/global_ctors.ll").replace("global_ctors", "global_dtors");
    let text = assembly(&source, cpu_of("68000").unwrap(), Level::O2).unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(tables(&text), [(".fini_array.101", "early"), (".fini_array", "late")], "{text}");
}
