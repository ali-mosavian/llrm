//! fcmp_all's grids kept two counters in each outer loop, the byte offset of
//! `v[i]` and `i`, which only the exit test read: a cell saved across the
//! calls, a step and a compare each trip (27 programs of tests/run/c at -O1,
//! 463 B).

mod common;

use common::pipeline::datalayout;
use llrm_6502::driver::{Level, Request, assembly};

/// `for (i = 0; i < 4; i++) for (j = 0; j < 4; j++) use(v[i], v[j])`, in a
/// function of `attributes`.
fn grid(attributes: &str) -> String {
    format!(
        "target datalayout = \"{}\"
@v = global [4 x i32] zeroinitializer
declare void @use(i32, i32)
define void @f() nounwind {attributes} {{
entry:
  br label %outer
outer:
  %i = phi i16 [ 0, %entry ], [ %i.next, %latch ]
  %pi = getelementptr inbounds [4 x i32], ptr @v, i16 0, i16 %i
  br label %inner
inner:
  %j = phi i16 [ 0, %outer ], [ %j.next, %inner ]
  %a = load volatile i32, ptr %pi
  %pj = getelementptr inbounds [4 x i32], ptr @v, i16 0, i16 %j
  %b = load volatile i32, ptr %pj
  call void @use(i32 %a, i32 %b)
  %j.next = add nuw nsw i16 %j, 1
  %cj = icmp eq i16 %j.next, 4
  br i1 %cj, label %latch, label %inner, !llvm.loop !0
latch:
  %i.next = add nuw nsw i16 %i, 1
  %ci = icmp eq i16 %i.next, 4
  br i1 %ci, label %done, label %outer, !llvm.loop !2
done:
  ret void
}}
!0 = distinct !{{!0, !1}}
!1 = !{{!\"llvm.loop.unroll.disable\"}}
!2 = distinct !{{!2, !1}}
",
        datalayout()
    )
}

#[test]
fn an_outer_loop_ends_on_the_offset_it_keeps_anyway_but_not_at_size() {
    for (level, attributes, ends) in [(Level::O1, "", (2, 0)), (Level::Os, "optsize", (1, 1))] {
        let text = assembly(&grid(attributes), &Request::new(level)).unwrap_or_else(|e| panic!("{e}"));
        let ends_at = |limit: &str| {
            let compares = ["cmp", "cpx", "cpy"].map(|op| format!("{op} {limit}"));
            text.lines().filter(|line| compares.iter().any(|compare| line.trim() == compare)).count()
        };
        assert_eq!((ends_at("#16"), ends_at("#4")), ends, "{level:?}\n{text}");
    }
}
