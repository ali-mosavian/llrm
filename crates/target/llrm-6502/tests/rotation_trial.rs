//! -Os rotated the loop a recursion becomes, and the exit then copied five
//! longs on two edges: recursive_stack_args read 638 B at -Os against 533 at
//! -O1, which does not rotate (2026-12-08).

mod common;

use common::pipeline::datalayout;
use llrm_6502::dagisel::hooks::Cpu;
use llrm_6502::driver::{Level, Request, assembly};

const DEEP: &str = "define i32 @deep(i32 %n, i32 %a, i32 %b, i32 %c, i32 %d) {
entry:
  %done = icmp eq i32 %n, 0
  br i1 %done, label %base, label %step
base:
  %ab = add nsw i32 %b, %a
  %abc = add nsw i32 %ab, %c
  br label %out
step:
  %less = add nsw i32 %n, -1
  %more = add nsw i32 %a, %n
  %call = tail call i32 @deep(i32 %less, i32 %b, i32 %c, i32 %d, i32 %more)
  br label %out
out:
  %t = phi i32 [ %abc, %base ], [ %call, %step ]
  %s = phi i32 [ %d, %base ], [ %n, %step ]
  %sum = add nsw i32 %s, %t
  ret i32 %sum
}
";

fn bytes(level: Level) -> u32 {
    let ir = format!("target datalayout = \"{}\"\n{DEEP}", datalayout());
    let text = assembly(&ir, &Request::new(level)).unwrap_or_else(|e| panic!("{e}"));
    llrm_6502::timing::estimate(Cpu::Mos6502, &text).unwrap_or_else(|e| panic!("{e}")).bytes
}

#[test]
fn a_counted_loop_is_not_rotated_at_os_where_that_is_larger() {
    let (size, o1) = (bytes(Level::Os), bytes(Level::O1));
    assert!(size <= o1, "-Os {size} B against -O1 {o1} B");
}

const WALK: &str = "declare i16 @get()
declare void @put(i16)
define void @walk() {
entry:
  br label %head
head:
  %v = call i16 @get()
  %done = icmp eq i16 %v, 0
  br i1 %done, label %out, label %body
body:
  call void @put(i16 %v)
  br label %head
out:
  ret void
}
";

#[test]
fn an_uncounted_loop_keeps_one_copy_of_its_test_at_os() {
    let ir = format!("target datalayout = \"{}\"\n{WALK}", datalayout());
    let text = assembly(&ir, &Request::new(Level::Os)).unwrap_or_else(|e| panic!("{e}"));
    let calls = text.lines().filter(|line| line.trim() == "jsr get").count();
    assert_eq!(calls, 1, "{text}");
}
