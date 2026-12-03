//! The pin's branch folder merges a two-instruction tail at `optsize`
//! (`ProfitableToMerge`, BranchFolding.cpp#L737: `hasOptSize`). The 6502 never
//! set the flag its folder reads, so at -Os block `a` kept its own copy of the
//! `jsr e; jmp` that block `b` ends with.

mod common;

use common::pipeline::datalayout;
use llrm_6502::driver::{Level, Request, assembly};

/// How often the shared call of `@e` is written.
fn calls(
    attributes: &str,
    level: Level,
) -> usize {
    let ir = format!(
        "target datalayout = \"{}\"
@h = global i8 0
@p = global i8 0
declare void @e()
define void @f(i8 %c) nounwind {attributes} {{
entry:
  switch i8 %c, label %x [
    i8 0, label %a
    i8 1, label %b
  ]
a:
  call void @e()
  br label %join
b:
  store volatile i8 11, ptr @p
  call void @e()
  br label %join
x:
  store volatile i8 77, ptr @p
  br label %join
join:
  store volatile i8 100, ptr @h
  ret void
}}",
        datalayout()
    );
    let text = assembly(&ir, &Request::new(level)).unwrap_or_else(|e| panic!("{e}"));
    let found = text.lines().filter(|line| line.trim() == "jsr e").count();
    assert!(found > 0, "no call of e:\n{text}");
    found
}

#[test]
fn a_two_instruction_tail_is_merged_at_os() {
    assert_eq!(calls("", Level::Os), 1, "the tail stayed twice");
}

#[test]
fn a_function_with_optsize_merges_it_at_o2() {
    assert_eq!(calls("optsize", Level::O2), 1);
}

#[test]
fn the_tail_is_kept_without_size() {
    assert_eq!(calls("", Level::O2), 2);
}
