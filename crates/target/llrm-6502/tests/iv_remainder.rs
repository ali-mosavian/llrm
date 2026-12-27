//! os_locals_between_pushes -Os went from 753 to 781 B: the exit test of its
//! 16-bit counter became `!=`, which bounds nothing, before `(k + i) % 10` with
//! `k + i` under 10 was folded, and the loop called `__umodhi3c`.

mod common;

use common::pipeline::datalayout;
use llrm_6502::driver::{Level, Request, assembly};

/// `for (i = 0; i < 8; i++) use((k + i) % modulus)`, `k` 1 or 2.
fn remainders(modulus: u32) -> String {
    format!(
        "target datalayout = \"{}\"
declare void @use(i32)
define void @f(i32 noundef range(i32 1, 3) %k) nounwind optsize {{
entry:
  br label %cond
cond:
  %i = phi i16 [ 0, %entry ], [ %inc, %body ]
  %more = icmp samesign ult i16 %i, 8
  br i1 %more, label %body, label %done
body:
  %wide = zext nneg i16 %i to i32
  %sum = add nuw nsw i32 %k, %wide
  %rem = urem i32 %sum, {modulus}
  call void @use(i32 %rem)
  %inc = add nuw nsw i16 %i, 1
  br label %cond, !llvm.loop !0
done:
  ret void
}}
!0 = distinct !{{!0, !1}}
!1 = !{{!\"llvm.loop.unroll.disable\"}}
",
        datalayout()
    )
}

#[test]
fn a_remainder_of_a_widened_counter_under_its_divisor_is_no_division() {
    // the sum is 1 to 9: under 10, at most 9 (`== 9 ? 0 : sum`), past 7 by two
    for (modulus, divides) in [(10, false), (9, false), (7, true)] {
        let text = assembly(&remainders(modulus), &Request::new(Level::Os)).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(text.contains("jsr __umod"), divides, "% {modulus}\n{text}");
    }
}
