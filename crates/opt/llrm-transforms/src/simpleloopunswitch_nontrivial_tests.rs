//! Each body is MIR text in loop-simplify and LCSSA form, run by llrm-mir's
//! interpreter before and after, so a wrong copy shows as a wrong answer; what
//! is asserted of the text is how many loops there are and where the test is.

use crate::simpleloopunswitch::SimpleLoopUnswitch;
use crate::testing::{Tuned, managed, managed_on, parsed, results};

/// `text` through the pass, `non_trivial` or not: its printed form, run as
/// before on `inputs`.
fn unswitched(
    text: &str,
    inputs: &[&[i128]],
    non_trivial: bool,
) -> String {
    let before = parsed(text);
    let mut module = before.clone();
    let after = managed(&mut module, SimpleLoopUnswitch { non_trivial });
    assert_eq!(results(&module, inputs), results(&before, inputs), "{after}");
    after
}

/// How many loops `text` has: each has one test of `%m`.
fn loops(text: &str) -> usize {
    text.lines().filter(|line| line.contains("icmp eq i16") && line.ends_with(", %m")).count()
}

const INPUTS: &[&[i128]] = &[&[0, 1], &[0, 5], &[1, 1], &[1, 6], &[7, 3]];

/// The loop `branch` is in: `%z` decides which of two blocks each trip runs.
fn branch(cond: &str) -> String {
    format!(
        "define i16 @f(i16 %n, i16 %m) {{
b0:
  %z = icmp eq i16 %n, 0
  br label %head

head:
  %i = phi i16 [ 0, %b0 ], [ %next, %latch ]
  %acc = phi i16 [ 0, %b0 ], [ %sum, %latch ]
  {cond}
  br i1 %c, label %then, label %else

then:
  %a = add i16 %acc, %i
  br label %latch

else:
  %b = mul i16 %acc, 3
  br label %latch

latch:
  %sum = phi i16 [ %a, %then ], [ %b, %else ]
  %next = add i16 %i, 1
  %done = icmp eq i16 %next, %m
  br i1 %done, label %out, label %head

out:
  %r = phi i16 [ %sum, %latch ]
  ret i16 %r
}}
"
    )
}

/// `if (n == 0)` in the body ran on every trip: the loop was one loop that
/// asked again, where LLVM's makes a loop for each way and asks once.
#[test]
fn an_invariant_branch_in_the_body_makes_a_loop_for_each_way() {
    let text = branch("%c = and i1 %z, true");
    let after = unswitched(&text, INPUTS, true);
    assert_eq!(loops(&after), 2, "{after}");
    assert_eq!(loops(&unswitched(&text, INPUTS, false)), 1, "the trivial pass copied the loop");
}

/// The test is made once before the loops, on the invariant itself.
#[test]
fn the_unswitched_test_is_made_before_the_loops() {
    let text = branch("%c = and i1 %z, true").replace("br i1 %c, label %then", "br i1 %z, label %then");
    let after = unswitched(&text, INPUTS, true);
    assert_eq!(loops(&after), 2, "{after}");
    let entry = &after[after.find("b0:").expect("b0")..];
    let entry = entry.split("\n\n").next().expect("a block");
    assert!(entry.contains("br i1 %z"), "{after}");
}

/// Only the `and` side that is invariant is moved out; the loop that keeps
/// the branch still has the variant half.
#[test]
fn an_invariant_input_of_an_and_is_unswitched_in_the_one_direction_that_collapses_it() {
    let text = branch("%v = icmp slt i16 %i, 3\n  %c = and i1 %z, %v");
    let after = unswitched(&text, &[&[0, 5], &[1, 5], &[0, 1], &[4, 9]], true);
    assert_eq!(loops(&after), 2, "{after}");
    assert!(after.contains("and i1"), "the retained loop keeps the variant half: {after}");
}

#[test]
fn an_invariant_input_of_an_or_is_unswitched_in_the_one_direction_that_collapses_it() {
    let text = branch("%v = icmp slt i16 %i, 3\n  %c = or i1 %z, %v");
    let after = unswitched(&text, &[&[0, 5], &[1, 5], &[0, 1], &[4, 9]], true);
    assert_eq!(loops(&after), 2, "{after}");
}

/// A `select` on an invariant is made a branch first, then unswitched.
#[test]
fn a_select_on_an_invariant_is_unswitched() {
    let text = "define i16 @f(i16 %n, i16 %m) {
b0:
  %z = icmp eq i16 %n, 0
  br label %head

head:
  %i = phi i16 [ 0, %b0 ], [ %next, %head ]
  %acc = phi i16 [ 0, %b0 ], [ %sum, %head ]
  %a = add i16 %acc, %i
  %b = mul i16 %acc, 3
  %sum = select i1 %z, i16 %a, i16 %b
  %next = add i16 %i, 1
  %done = icmp eq i16 %next, %m
  br i1 %done, label %out, label %head

out:
  %r = phi i16 [ %sum, %head ]
  ret i16 %r
}
";
    let after = unswitched(text, INPUTS, true);
    assert_eq!(loops(&after), 2, "{after}");
}

/// One loop for each target of the switch, the default included.
#[test]
fn a_switch_on_an_invariant_in_the_body_makes_a_loop_for_each_target() {
    let text = "define i16 @f(i16 %n, i16 %m) {
b0:
  br label %head

head:
  %i = phi i16 [ 0, %b0 ], [ %next, %latch ]
  %acc = phi i16 [ 0, %b0 ], [ %sum, %latch ]
  switch i16 %n, label %d [
    i16 1, label %one
    i16 2, label %two
  ]

one:
  %a = add i16 %acc, %i
  br label %latch

two:
  %b = mul i16 %acc, 3
  br label %latch

d:
  %c = sub i16 %acc, %i
  br label %latch

latch:
  %sum = phi i16 [ %a, %one ], [ %b, %two ], [ %c, %d ]
  %next = add i16 %i, 1
  %done = icmp eq i16 %next, %m
  br i1 %done, label %out, label %head

out:
  %r = phi i16 [ %sum, %latch ]
  ret i16 %r
}
";
    let after = unswitched(text, &[&[1, 4], &[2, 4], &[3, 4], &[0, 1]], true);
    assert_eq!(loops(&after), 3, "{after}");
}

/// queens -O3 (m32) died in the unswitch: the original loop's dead blocks end
/// in switches that name an exit three times, the exit's phi has an input for
/// each edge, and one removal for each block left two inputs, so the exit
/// that other blocks still reach was named by blocks erased ("block 115
/// still has 2 users"). One removal for each edge, as LLVM's `successors(BB)`
/// iterates them.
#[test]
fn a_dead_blocks_switch_naming_a_live_exit_twice_leaves_no_input_in_its_phi() {
    let text = "define i16 @f(i16 %n, i16 %m) {
b0:
  %z = icmp eq i16 %n, 0
  br label %head

head:
  %i = phi i16 [ 0, %b0 ], [ %next, %latch ]
  %acc = phi i16 [ 0, %b0 ], [ %sum, %latch ]
  br i1 %z, label %then, label %else

then:
  %k = and i16 %i, 3
  %a = add i16 %acc, %i
  switch i16 %k, label %gone [
    i16 1, label %gone
    i16 2, label %then2
  ]

then2:
  %c = add i16 %a, 1
  switch i16 %k, label %gone [
    i16 1, label %gone
    i16 3, label %latch
  ]

else:
  %b = mul i16 %acc, 3
  %w = icmp eq i16 %i, 7
  br i1 %w, label %gone, label %latch

latch:
  %sum = phi i16 [ %c, %then2 ], [ %b, %else ]
  %next = add i16 %i, 1
  %done = icmp eq i16 %next, %m
  br i1 %done, label %out, label %head

gone:
  %g = phi i16 [ %acc, %then ], [ %acc, %then ], [ %a, %then2 ], [ %a, %then2 ], [ %b, %else ]
  ret i16 %g

out:
  %r = phi i16 [ %sum, %latch ]
  ret i16 %r
}
";
    let after = unswitched(text, &[&[0, 3], &[1, 3], &[0, 9], &[5, 9]], true);
    assert_eq!(loops(&after), 2, "{after}");
}

/// A value the loop makes and the code after reads is one phi after both
/// copies, whichever ran.
#[test]
fn a_value_read_after_the_loops_comes_from_whichever_copy_ran() {
    let text = branch("%c = and i1 %z, true");
    let after = unswitched(&text, INPUTS, true);
    assert!(after.contains("phi i16 [ %"), "{after}");
}

/// A loop too big to copy is left alone: LLVM's `unswitch-threshold` is 50.
#[test]
fn a_loop_whose_unswitched_cost_passes_the_threshold_is_left() {
    let filler: String = (0..60).map(|k| format!("%f{k} = add i16 %i, {k}\n  ")).collect();
    let text =
        branch("%c = and i1 %z, true").replace("%next = add i16 %i, 1", &format!("{filler}%next = add i16 %i, 1"));
    let after = unswitched(&text, INPUTS, true);
    assert_eq!(loops(&after), 1, "{after}");
}

/// The test on the inner loop's invariant is made once for the inner loop, in
/// the outer loop's body.
#[test]
fn an_inner_loop_is_unswitched_inside_the_outer_loop() {
    let text = "define i16 @f(i16 %n, i16 %m, i16 %k) {
b0:
  %z = icmp eq i16 %n, 0
  br label %outer

outer:
  %j = phi i16 [ 0, %b0 ], [ %jn, %olatch ]
  %acc = phi i16 [ 0, %b0 ], [ %r, %olatch ]
  br label %head

head:
  %i = phi i16 [ 0, %outer ], [ %next, %latch ]
  %x = phi i16 [ %acc, %outer ], [ %sum, %latch ]
  br i1 %z, label %then, label %else

then:
  %a = add i16 %x, %i
  br label %latch

else:
  %b = mul i16 %x, 3
  br label %latch

latch:
  %sum = phi i16 [ %a, %then ], [ %b, %else ]
  %next = add i16 %i, 1
  %done = icmp eq i16 %next, %m
  br i1 %done, label %olatch, label %head

olatch:
  %r = phi i16 [ %sum, %latch ]
  %jn = add i16 %j, 1
  %odone = icmp eq i16 %jn, %k
  br i1 %odone, label %out, label %outer

out:
  ret i16 %r
}
";
    let before = parsed(text);
    let mut module = before.clone();
    let after = managed(&mut module, SimpleLoopUnswitch { non_trivial: true });
    let inputs: &[&[i128]] = &[&[0, 3, 2], &[1, 3, 2], &[1, 1, 4]];
    assert_eq!(results(&module, inputs), results(&before, inputs), "{after}");
    assert_eq!(loops(&after), 2, "{after}");
}

/// A header branch on a load that no path back to the header may write: the
/// pin copies the load and the compare before the loop and unswitches on them
/// (`hasPartialIVCondition`). `store` is what both paths write.
fn partially_invariant(store: &str) -> String {
    format!(
        "@g = global i16 5
@h = global i16 0

define i16 @f(i16 %n, i16 %m) {{
b0:
  br label %head

head:
  %i = phi i16 [ 0, %b0 ], [ %next, %latch ]
  %acc = phi i16 [ 0, %b0 ], [ %sum, %latch ]
  %v = load i16, ptr @g
  %c = icmp eq i16 %v, %n
  br i1 %c, label %then, label %else

then:
  {store}
  %a = add i16 %acc, %i
  br label %latch

else:
  {store}
  %b = mul i16 %acc, 3
  br label %latch

latch:
  %sum = phi i16 [ %a, %then ], [ %b, %else ]
  %next = add i16 %i, 1
  %done = icmp eq i16 %next, %m
  br i1 %done, label %out, label %head

out:
  %r = phi i16 [ %sum, %latch ]
  ret i16 %r
}}
"
    )
}

/// A condition of loads the loop does not write was left in the loop and
/// tested on every trip (partially invariant conditions were not translated:
/// 2 of the 21 corpus functions the pin unswitches at -O3). A store to
/// another global leaves two loops; a store to the loaded one on both paths
/// leaves one.
#[test]
fn test_a_header_test_of_loads_nothing_writes_is_unswitched() {
    let inputs: &[&[i128]] = &[&[5, 1], &[5, 6], &[3, 4], &[0, 2]];
    let other = unswitched(&partially_invariant("store i16 1, ptr @h"), inputs, true);
    assert_eq!(loops(&other), 2, "{other}");
    let same = unswitched(&partially_invariant("store i16 1, ptr @g"), inputs, true);
    assert_eq!(loops(&same), 1, "{same}");
}

/// x86-m16 sets `unswitch_threshold: Some(0)` (no loop is copied for size), but
/// nothing read it: a -O3 m16 loop with an invariant branch was unswitched like
/// any other. A target's bar is the pin's option, so 0 leaves every loop.
#[test]
fn the_targets_unswitch_threshold_is_the_bar_a_candidate_stays_under() {
    let text = branch("%c = and i1 %z, true");
    let run = |unswitch_threshold| {
        let mut module = parsed(&text);
        let machine = Tuned { unswitch_threshold, ..Default::default() };
        loops(&managed_on(&mut module, SimpleLoopUnswitch { non_trivial: true }, machine))
    };
    assert_eq!(run(None), 2, "the pin's 50 unswitches it");
    assert_eq!(run(Some(0)), 1, "a bar of 0 leaves the loop");
}

/// Where one way of the condition leaves, its block is in that way's loop no
/// more but still goes to the loop's exit: the loop was given an exit of its
/// own with no phi in it, and a value was read past the loop
/// (`formDedicatedExitBlocks` keeps LCSSA form).
#[test]
fn a_loop_an_unswitch_gives_an_exit_of_its_own_is_in_closed_form() {
    let text = "define i16 @f(i16 %n, i16 %m) {
b0:
  %z = icmp eq i16 %n, 0
  br label %head

head:
  %i = phi i16 [ 0, %b0 ], [ %next, %latch ]
  %acc = mul i16 %i, 3
  %odd = and i16 %i, 1
  %c = icmp eq i16 %odd, 1
  br i1 %c, label %asked, label %other

asked:
  br i1 %z, label %out, label %latch

other:
  %done = icmp eq i16 %i, %m
  br i1 %done, label %out, label %latch

latch:
  %next = add i16 %i, 1
  %last = icmp ult i16 %next, 40
  br i1 %last, label %head, label %out

out:
  %r = phi i16 [ %acc, %asked ], [ %acc, %other ], [ %acc, %latch ]
  ret i16 %r
}
";
    let after = unswitched(text, &[&[0, 4], &[1, 4], &[3, 0], &[2, 7]], true);
    assert_eq!(loops(&after), 2, "{after}");
    let mut module = parsed(&after);
    let (context, function) = module.function_mut("f").expect("@f");
    let layout = llrm_mir::datalayout::DataLayout::default();
    assert_eq!(crate::lcssa::closed(context, &layout, function), Ok(false), "a value was read past its loop: {after}");
}
