//! `LoopTermFold`: the exit test of a loop moves to another induction variable
//! and the counter it read dies.

use llrm_analysis::testing::{DOS, layout};
use llrm_mir::passes::Outer;

use crate::testing::{parsed, printed, results};

/// `text`'s @f with its exit tests folded, printed.
fn folded(text: &str) -> (bool, String) {
    folded_for(text, false)
}

/// `text`'s @f with its exit tests folded, `optsize` compiling for size.
fn folded_for(
    text: &str,
    optsize: bool,
) -> (bool, String) {
    let mut module = parsed(&format!("{DOS}{text}"));
    let before = module.clone();
    let (layout, outer) = (layout(&module), Outer::of(&module, None));
    let mut declared = llrm_mir::passes::Declared::of(&module);
    let (context, function) = module.function_mut("f").expect("@f");
    let (changed, _) = super::folded_held(context, &layout, function, &mut declared, &outer, optsize, None);
    declared.place(&mut module).expect("placed");
    let after = printed(&module);
    let inputs: &[&[i128]] = &[&[0], &[1], &[7], &[100]];
    assert_eq!(results(&module, inputs), results(&before, inputs), "{after}");
    (changed, after)
}

/// Ten trips: `%i` only counts (its test is the exit), `%j` steps by four and
/// only addresses a store (poison in it is UB, which the pass requires of the
/// phi it tests), so the test can read `%j.next == 40`.
fn counted(exit: &str) -> String {
    format!(
        "@g = global [100 x i16] zeroinitializer
define i16 @f(i16 %n) {{
entry:
  br label %loop
loop:
  %i = phi i16 [ 0, %entry ], [ %inc, %loop ]
  %j = phi i16 [ 0, %entry ], [ %j.next, %loop ]
  %s = phi i16 [ 0, %entry ], [ %s2, %loop ]
  %s2 = add i16 %s, %n
  %a = getelementptr i8, ptr @g, i16 %j
  store i16 %s2, ptr %a
  %j.next = add nuw i16 %j, 4
  %inc = add nuw i16 %i, 1
  {exit}
exit:
  ret i16 %s2
}}
"
    )
}

const LOOP_ON_NE: &str = "%c = icmp ne i16 %inc, 10
  br i1 %c, label %loop, label %exit";

#[test]
fn test_a_counter_that_only_ends_the_loop_gives_the_test_to_the_other_induction_variable() {
    let (changed, after) = folded(&counted(LOOP_ON_NE));
    assert!(changed, "{after}");
    assert!(after.contains("%lsr_fold_term_cond.replaced_term_cond = icmp eq i16 %j.next, 40"), "{after}");
    assert!(!after.contains("%i = phi"), "the dead counter stays:\n{after}");
}

/// The branch left the loop on false; it now leaves on true.
#[test]
fn test_the_successors_swap_so_equality_exits_the_loop() {
    let (changed, after) = folded(&counted(LOOP_ON_NE));
    assert!(changed, "{after}");
    assert!(after.contains("br i1 %lsr_fold_term_cond.replaced_term_cond, label %exit, label %loop"), "{after}");
}

/// An exit that already leaves on true (`icmp eq`) keeps its arms.
#[test]
fn test_an_exit_on_true_keeps_its_successors() {
    let (changed, after) = folded(&counted(
        "%c = icmp eq i16 %inc, 10
  br i1 %c, label %exit, label %loop",
    ));
    assert!(changed, "{after}");
    assert!(after.contains("br i1 %lsr_fold_term_cond.replaced_term_cond, label %exit, label %loop"), "{after}");
}

/// The counter is read by the sum as well: it stays alive, so replacing the
/// test saves nothing.
#[test]
fn test_a_counter_that_is_read_elsewhere_is_left() {
    let (changed, after) =
        folded(&counted(LOOP_ON_NE).replace("%s2 = add i16 %s, %n", "%t = add i16 %s, %n\n  %s2 = add i16 %t, %i"));
    assert!(!changed, "{after}");
}

/// `max(n, 1)` trips over `@g` through a pointer stepped by 4 with a plain
/// `gep i8` (no wrap flags, as LSR makes it; 32767 trips of 4 bytes would
/// wrap), `%p` loaded each trip when `load` says so; the counter `%i` only
/// ends the loop.
fn walked(
    load: bool,
    exit: &str,
) -> String {
    let read = if load { "%v = load i16, ptr %p" } else { "%v = ptrtoint ptr %p to i16" };
    format!(
        "@g = global [200 x i16] zeroinitializer
define i16 @f(i16 %n) {{
entry:
  br label %loop
loop:
  %i = phi i16 [ 0, %entry ], [ %inc, %loop ]
  %p = phi ptr [ @g, %entry ], [ %p.next, %loop ]
  %s = phi i16 [ 0, %entry ], [ %s2, %loop ]
  {read}
  %s2 = add i16 %s, %v
  %p.next = getelementptr i8, ptr %p, i16 4
  {exit}
exit:
  ret i16 %s2
}}
"
    )
}

const UP_TO_END: &str = "%inc = add nuw nsw i16 %i, 1
  %c = icmp slt i16 %inc, %n
  br i1 %c, label %loop, label %exit";

/// LTF2: LSR's pointer has no wrap flags, so the pin refused it and kept the
/// counter (m16 v2.c kept `inc` and `cmp` a trip); loaded every trip, it lies
/// in `@g` and cannot wrap.
#[test]
fn test_a_pointer_loaded_every_trip_takes_the_test_without_wrap_flags() {
    let (changed, after) = folded(&walked(true, UP_TO_END));
    assert!(changed, "{after}");
    assert!(!after.contains("%i = phi"), "the counter stays:\n{after}");
}

/// A pointer that is never accessed may wrap: the test stays with the counter.
#[test]
fn test_a_pointer_never_accessed_does_not_take_the_test() {
    let (changed, after) = folded(&walked(false, UP_TO_END));
    assert!(!changed, "{after}");
}

/// LTF3: a counter tested against a constant holds no register for its bound,
/// which the pointer's end value would (m16 corpus module lost `dec cx; jnz`
/// for a compare with a spilled bound, +2.3M clocks).
#[test]
fn test_a_counter_ending_at_a_constant_keeps_its_test() {
    let (changed, after) = folded(
        &walked(
            true,
            "%inc = add nsw i16 %i, -1
  %c = icmp ne i16 %inc, 0
  br i1 %c, label %loop, label %exit",
        )
        .replace("entry:\n", "entry:\n  %m = and i16 %n, 63\n  %k = add nuw nsw i16 %m, 1\n")
        .replace("%i = phi i16 [ 0, %entry ]", "%i = phi i16 [ %k, %entry ]"),
    );
    assert!(!changed, "{after}");
}

/// LTF3: a counter tested against zero needs no compare, which another
/// constant would where `ivzero` cannot move it to zero (`%x` is read after
/// the loop; QB SHIFT got `cmp bx, -1534` each trip for `add; jnz`).
#[test]
fn test_a_counter_ending_at_zero_keeps_its_test_against_another_constant() {
    let (changed, after) = folded(
        "@g = global [64 x i16] zeroinitializer
define i16 @f(i16 %n) {
entry:
  br label %loop
loop:
  %i = phi i16 [ 64, %entry ], [ %inc, %loop ]
  %x = phi i16 [ 0, %entry ], [ %x.next, %loop ]
  %a = getelementptr inbounds i8, ptr @g, i16 %x
  store i16 %n, ptr %a
  %x.next = add nuw nsw i16 %x, 2
  %inc = add nsw i16 %i, -1
  %c = icmp ne i16 %inc, 0
  br i1 %c, label %loop, label %exit
exit:
  %r = add i16 %x.next, %n
  ret i16 %r
}
",
    );
    assert!(!changed, "{after}");
}

/// LTF3: a constant end that `ivzero` moves to zero tests as cheaply as the
/// counter's zero: `%x` starts at a constant and only addresses `@g` (m16
/// Corpus module kept `dec eax` beside the offset, 7 B more).
#[test]
fn test_a_constant_end_moved_to_zero_takes_the_test_from_a_counter_ending_at_zero() {
    let (changed, after) = folded(
        "@g = global [64 x i16] zeroinitializer
define i16 @f(i16 %n) {
entry:
  br label %loop
loop:
  %i = phi i32 [ 10, %entry ], [ %inc, %loop ]
  %x = phi i16 [ 0, %entry ], [ %x.next, %loop ]
  %a = getelementptr inbounds i8, ptr @g, i16 %x
  store i16 %n, ptr %a
  %x.next = add nuw nsw i16 %x, 2
  %inc = add nsw i32 %i, -1
  %c = icmp ne i32 %inc, 0
  br i1 %c, label %loop, label %exit
exit:
  %p = getelementptr inbounds i8, ptr @g, i16 6
  %r = load i16, ptr %p
  ret i16 %r
}
",
    );
    assert!(changed, "{after}");
    assert!(after.contains("icmp eq i16 %x.next, 20"), "{after}");
}

/// LTF3: for size, an end value dearer than the counter it kills (here
/// `@g + 4 * smax(n, 1)`) is not made; for speed the trips repay it.
#[test]
fn test_a_dear_end_value_is_made_for_speed_only() {
    let text = walked(true, UP_TO_END);
    let (speed, after) = folded_for(&text, false);
    assert!(speed, "{after}");
    let (size, after) = folded_for(&text, true);
    assert!(!size, "{after}");
}
