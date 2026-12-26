//! A function's other forms (the page walk, the copy as a loop, the split range
//! test) were taken by bytes at every level. At -O2 and -O3 `memchr` kept its
//! two 16-bit steps a byte, 442 estimated clocks against 280, to save 14 B: 42
//! clocks at the judge's three a byte (user ruling 2026-11-25).

mod common;

use common::pipeline::datalayout;
use llrm_6502::driver::{Level, Request, alternative_pays, assembly};

const MEMCHR: &str = "define ptr @f(ptr %p, i8 %c, i16 %n) {
entry:
  %e = icmp eq i16 %n, 0
  br i1 %e, label %done, label %loop
loop:
  %k = phi i16 [ %n, %entry ], [ %k2, %next ]
  %q = phi ptr [ %p, %entry ], [ %q2, %next ]
  %x = load i8, ptr %q
  %m = icmp eq i8 %x, %c
  br i1 %m, label %done, label %next
next:
  %k2 = add i16 %k, -1
  %q2 = getelementptr inbounds nuw i8, ptr %q, i16 1
  %z = icmp eq i16 %k2, 0
  br i1 %z, label %done, label %loop
done:
  %r = phi ptr [ null, %entry ], [ %q, %loop ], [ null, %next ]
  ret ptr %r
}
";

#[test]
fn a_walk_that_repays_its_bytes_is_taken_at_the_speed_levels_only() {
    let ir = format!("target datalayout = \"{}\"\n{MEMCHR}", datalayout());
    let walks_by_page = |level| {
        let text = assembly(&ir, &Request::new(level)).unwrap_or_else(|e| panic!("{e}"));
        text.lines().any(|line| line.trim() == "iny")
    };
    assert!(walks_by_page(Level::O2), "-O2 steps the pointer");
    assert!(walks_by_page(Level::O3), "-O3 steps the pointer");
    assert!(!walks_by_page(Level::O1), "-O1 takes no more bytes");
    assert!(!walks_by_page(Level::Os), "-Os takes the fewest bytes");
}

/// (clocks, bytes) of `memchr`, of `memset`'s fill as a loop against the call,
/// and a tie.
#[test]
fn a_form_is_judged_by_clocks_and_three_a_byte_at_the_speed_levels() {
    let (paged, pointer) = ((280, 62), (442, 48));
    let (looped, call) = ((414, 45), (27, 53));
    for level in [Level::O2, Level::O3] {
        assert!(alternative_pays(level, paged, pointer, true));
        assert!(!alternative_pays(level, looped, call, false));
        assert!(alternative_pays(level, (100, 24), (130, 14), true), "clocks break a tie");
        assert!(!alternative_pays(level, (130, 14), (100, 24), true), "clocks break a tie");
        assert!(!alternative_pays(level, call, call, false), "the same price changes nothing");
    }
    for level in [Level::O1, Level::Os] {
        assert!(!alternative_pays(level, paged, pointer, true));
        assert!(alternative_pays(level, looped, call, false), "bytes first");
    }
}
