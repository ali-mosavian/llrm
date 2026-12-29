//! The pin's `sinkUnusedInvariants` moved the running sum of two searches past
//! the second one, whose loop then held two values where one sum was:
//! early_exit_widths -Os 1,033 -> 1,036 B.

mod common;

use common::pipeline::datalayout;
use llrm_6502::driver::{Level, Request, assembly};

/// `total += (first index a differs) != want`, then the same for `b`.
fn searches() -> String {
    format!(
        "target datalayout = \"{}\"
@a = global [1200 x i8] zeroinitializer
@b = global [1200 x i8] zeroinitializer
@at = global [14 x i16] zeroinitializer
define i16 @f(i16 %n) nounwind optsize {{
entry:
  br label %outer
outer:
  %k = phi i16 [ 0, %entry ], [ %k.next, %latch ]
  %total = phi i16 [ 0, %entry ], [ %sum2, %latch ]
  %ap = getelementptr [2 x i8], ptr @at, i16 %k
  %want = load volatile i16, ptr %ap
  br label %one
one:
  %i = phi i16 [ 0, %outer ], [ %i.next, %one.next ]
  %pi = getelementptr i8, ptr @a, i16 %i
  %vi = load i8, ptr %pi
  %ci = icmp eq i8 %vi, 0
  br i1 %ci, label %one.next, label %one.done
one.next:
  %i.next = add nuw nsw i16 %i, 1
  %ei = icmp eq i16 %i.next, 1200
  br i1 %ei, label %one.done, label %one
one.done:
  %ri = phi i16 [ %i, %one ], [ -1, %one.next ]
  %ni = icmp ne i16 %ri, %want
  %zi = zext i1 %ni to i16
  %sum1 = add i16 %total, %zi
  br label %two
two:
  %j = phi i16 [ 0, %one.done ], [ %j.next, %two.next ]
  %pj = getelementptr i8, ptr @b, i16 %j
  %vj = load i8, ptr %pj
  %cj = icmp eq i8 %vj, 0
  br i1 %cj, label %two.next, label %two.done
two.next:
  %j.next = add nuw nsw i16 %j, 1
  %ej = icmp eq i16 %j.next, 1200
  br i1 %ej, label %two.done, label %two
two.done:
  %rj = phi i16 [ %j, %two ], [ -1, %two.next ]
  %nj = icmp ne i16 %rj, %want
  %zj = zext i1 %nj to i16
  %sum2 = add i16 %sum1, %zj
  br label %latch
latch:
  %k.next = add nuw nsw i16 %k, 1
  %ek = icmp eq i16 %k.next, %n
  br i1 %ek, label %exit, label %outer
exit:
  ret i16 %sum2
}}",
        datalayout()
    )
}

#[test]
fn a_sum_of_two_searches_is_taken_before_the_second() {
    let text = assembly(&searches(), &Request::new(Level::Os)).unwrap_or_else(|e| panic!("{e}"));
    let (_, first) = text.split_once("#<(__r_a)").unwrap_or_else(|| panic!("no search of a (premise):\n{text}"));
    let (between, _) =
        first.split_once("#<(b)").unwrap_or_else(|| panic!("no search of b after a's (premise):\n{text}"));
    assert!(between.contains("  adc "), "the first sum waits for the second search:\n{text}");
}
