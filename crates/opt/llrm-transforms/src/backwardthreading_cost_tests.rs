//! The size of a copy of a block counts a call as the pin does (4, not 1):
//! a join whose copy was five instructions of which three calls was threaded
//! (arm64 -O2 suggest.c +240 B, synth.c +124 B, pixmem.c +176 B, control.c
//! +52 B; m64 synth.c +288 B).

use llrm_mir::passes::PassManager;
use llrm_mir::target::Neutral;

use crate::backwardthreading::{BackwardThreading, MAX_CHAIN, MAX_THREADS};
use crate::testing::{parsed, printed};

/// `COLUMNS` of the pass's tests with `BODY` in the guard block `head`.
const COLUMNS: &str = "declare void @g()

define i16 @f(i16 %row, i16 %n) {
entry:
  br label %head

head:
  %col = phi i16 [ 0, %entry ], [ %next, %latch ]
  %found = phi i16 [ 0, %entry ], [ %found2, %latch ]
BODY
  %g = icmp sgt i16 %row, 0
  br i1 %g, label %enter, label %hit

enter:
  br label %loop

loop:
  %u = icmp eq i16 %col, 3
  br i1 %u, label %latch, label %hit

hit:
  %bumped = add i16 %found, 1
  br label %latch

latch:
  %found2 = phi i16 [ %found, %loop ], [ %bumped, %hit ]
  %next = add i16 %col, 1
  %done = icmp eq i16 %next, %n
  br i1 %done, label %exit, label %head

exit:
  ret i16 %found2
}
";

const THREE_CALLS: &str = "  call void @g()\n  call void @g()\n  call void @g()";
const THREE_ADDS: &str = "  %a1 = add i16 %row, 1\n  %a2 = add i16 %row, 2\n  %a3 = add i16 %row, 3";

fn threaded(body: &str) -> bool {
    let before = parsed(&COLUMNS.replace("BODY", body));
    let mut module = before.clone();
    let mut manager = PassManager::default();
    manager.add(BackwardThreading {
        enabled: true,
        max_threads: MAX_THREADS,
        relations: false,
        early: false,
        chain: Some(MAX_CHAIN),
    });
    manager.run_module(&mut module, std::rc::Rc::new(Neutral)).unwrap();
    printed(&module) != printed(&before)
}

/// Three calls and the guard make a copy of 3 * 4 + 2 = 14, and the block that
/// the copy continues into 3 more: past the 15 of the cap. At 1 a call the
/// copy was 8 and the path was threaded, a copy of three calls on each path.
#[test]
fn a_join_whose_copy_holds_three_calls_is_not_threaded() {
    assert!(!threaded(THREE_CALLS));
}

/// The control: three plain instructions in the same place cost 3, as they did.
#[test]
fn a_join_whose_copy_holds_three_adds_is_threaded() {
    assert!(threaded(THREE_ADDS));
}
