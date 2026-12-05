//! The pin's branch folder merges a two-instruction tail at `optsize`
//! (`ProfitableToMerge`, BranchFolding.cpp#L737: `hasOptSize`). Ours never set
//! the flag its folder reads, so at -Os block `a` kept its own copy of the
//! `move.l (%a1), (%a0); bra` that block `b` ends with: two `bra` where the
//! pin has one.
//!
//! Pin (llvm d1106deb71cc), this IR with the triple line prepended:
//! `llc -mtriple=m68k-unknown-linux-gnu -mcpu=M68000 -O2 FILE.ll`: one `bra`
//! with `optsize` (18 instructions), two without it (20).

use llrm_m68k::driver::{Level, assembly, cpu_of};

fn fixture(attributes: &str) -> String {
    format!(
        "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"
define void @h(ptr %p, ptr %q, ptr %r, i32 %c) nounwind {attributes} {{
entry:
  switch i32 %c, label %x [
    i32 0, label %a
    i32 1, label %b
  ]
a:
  %t0 = load volatile i32, ptr %q
  store volatile i32 %t0, ptr %r
  br label %join
b:
  store volatile i32 11, ptr %p
  %t1 = load volatile i32, ptr %q
  store volatile i32 %t1, ptr %r
  br label %join
x:
  store volatile i32 77, ptr %p
  br label %join
join:
  store volatile i32 100, ptr %r
  ret void
}}"
    )
}

fn branches(
    ir: &str,
    cpu: &str,
    level: Level,
) -> usize {
    let asm = assembly(ir, cpu_of(cpu).unwrap(), level).expect("compiles");
    asm.lines().filter(|line| line.trim_start().starts_with("bra\t")).count()
}

#[test]
fn a_two_instruction_tail_is_merged_at_os() {
    for cpu in ["68000", "68020"] {
        assert_eq!(branches(&fixture(""), cpu, Level::Os), 1, "{cpu}: the tail stayed twice (one more `bra`)");
    }
}

#[test]
fn a_function_with_optsize_merges_it_at_o2() {
    assert_eq!(branches(&fixture("optsize"), "68000", Level::O2), 1);
}

#[test]
fn the_tail_is_kept_without_size() {
    assert_eq!(branches(&fixture(""), "68000", Level::O2), 2);
}
