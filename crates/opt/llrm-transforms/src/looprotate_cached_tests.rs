//! `LoopRotate` takes the pass manager's dominator tree and loops for the
//! function (`LoopSimplifyPass::run` reads them cached: LoopSimplify.cpp:817).

use super::LoopRotate;
use crate::testing::{managed, parsed};

fn rotate() -> LoopRotate {
    LoopRotate { duplicate_headers: true, size: false, check_exit_count: false }
}

/// A function already simplified and in LCSSA form made `LoopRotate` build a
/// dominator tree of its own for the closed-form check, on every run: 4.4 M
/// instructions a run on synth.c -O1 against the pin's 0.17 M.
#[test]
fn a_canonical_loop_makes_no_dominator_tree_of_its_own() {
    let mut module = parsed(
        "define i16 @f(i16 %n) {
b0:
  br label %pre

pre:
  br label %head

head:
  %i = phi i16 [ 0, %pre ], [ %next, %head ]
  %next = add i16 %i, 1
  %more = icmp ult i16 %next, %n
  br i1 %more, label %head, label %out

out:
  ret i16 %next
}
",
    );
    crate::lcssa::TREES_MADE.with(|count| count.set(0));
    managed(&mut module, rotate());
    assert_eq!(crate::lcssa::TREES_MADE.with(std::cell::Cell::get), 0, "a tree was made again");
}

/// What the cached shape saw is what the pass repairs: a header entered from
/// two blocks gets its preheader, as before.
#[test]
fn a_loop_without_a_preheader_still_gets_one() {
    let mut module = parsed(
        "define i16 @f(i16 %n, i1 %c) {
b0:
  br i1 %c, label %head, label %alt

alt:
  br label %head

head:
  %i = phi i16 [ 0, %b0 ], [ 1, %alt ], [ %next, %head ]
  %next = add i16 %i, 1
  %more = icmp ult i16 %next, %n
  br i1 %more, label %head, label %out

out:
  ret i16 %next
}
",
    );
    let out = managed(&mut module, rotate());
    // The entry block no longer branches to the header: a block made for the
    // edges from outside does.
    assert!(!out.contains("%c, label %head,"), "{out}");
}
