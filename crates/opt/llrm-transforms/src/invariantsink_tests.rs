//! `sunk` over nested loops the interpreter runs before and after.

use llrm_mir::memory::Callees;
use llrm_mir::module::Function;
use llrm_mir::tti::InvariantSink;

use super::sunk as sunk_with;
use crate::testing::{f, parsed, printed, results};

/// An outer loop whose counter's increment sits in the inner loop's
/// preheader, `held` beside it.
pub(crate) fn nested(held: &str) -> String {
    format!(
        "define i32 @f(i32 %n, i32 %m) {{
b0:
  br label %outer

outer:
  %i = phi i32 [ 0, %b0 ], [ %i.next, %latch ]
  %acc = phi i32 [ 0, %b0 ], [ %acc2, %latch ]
  %i.next = add i32 %i, 1
{held}  br label %inner

inner:
  %j = phi i32 [ 0, %outer ], [ %j.next, %inner ]
  %a = phi i32 [ %acc, %outer ], [ %a2, %inner ]
  %a2 = add i32 %a, %j
  %j.next = add i32 %j, 1
  %jc = icmp ult i32 %j.next, %m
  br i1 %jc, label %inner, label %latch

latch:
  %acc2 = phi i32 [ %a2, %inner ]
  %go = icmp ult i32 %i.next, %n
  br i1 %go, label %outer, label %exit

exit:
  %r = phi i32 [ %acc2, %latch ]
  ret i32 %r
}}
"
    )
}

/// `function` sunk, its loops found for it.
fn sunk(module: &mut llrm_mir::module::Module) -> bool {
    sunk_under(module, InvariantSink::Always)
}

fn sunk_under(
    module: &mut llrm_mir::module::Module,
    policy: InvariantSink,
) -> bool {
    let context = module.context.clone();
    let globals = module.globals.clone();
    let function: &mut Function = f(module);
    let loops = llrm_mir::loopinfo::LoopInfo::analyze(function, || llrm_mir::domtree::DomTree::of(function));
    sunk_with(&context, &Callees::default(), &globals, function, &loops, policy)
}

/// `text` sunk, printed, where it computes what it did.
fn run(text: &str) -> (String, bool) {
    let before = parsed(text);
    let mut after = before.clone();
    let changed = sunk(&mut after);
    let text = printed(&after);
    let inputs: &[&[i128]] = &[&[1, 1], &[3, 2], &[4, 0], &[2, 5]];
    assert_eq!(results(&after, inputs), results(&before, inputs), "{text}");
    (text, changed)
}

/// grep -Os (+2 B at wasm32): the outer counter's `add` stayed in the inner
/// loop's preheader, where the pin moves it to the latch that reads it, so
/// the value before the increment lived across the inner loop in a second
/// local.
#[test]
fn test_an_increment_only_the_latch_reads_moves_there() {
    let (after, changed) = run(&nested(""));
    assert!(changed);
    assert!(after.contains("latch:\n  %acc2 = phi i32 [ %a2, %inner ]\n  %i.next = add i32 %i, 1\n"), "{after}");
    assert!(!after.contains("outer:\n  %i = phi i32 [ 0, %b0 ], [ %i.next, %latch ]\n  %acc = phi i32 [ 0, %b0 ], [ %acc2, %latch ]\n  %i.next"), "{after}");
}

/// A value the loop reads stays: `%s` feeds the inner sum.
#[test]
fn test_a_value_the_loop_reads_stays() {
    let text =
        nested("  %s = add i32 %i, 7\n").replace("%a2 = add i32 %a, %j", "%t = add i32 %j, %s\n  %a2 = add i32 %a, %t");
    let (after, _) = run(&text);
    assert!(after.contains("outer:\n  %i = phi i32 [ 0, %b0 ], [ %i.next, %latch ]\n  %acc = phi i32 [ 0, %b0 ], [ %acc2, %latch ]\n  %s = add i32 %i, 7\n"), "{after}");
}

/// The walk is backwards, so a value only a moved value reads goes with it.
#[test]
fn test_a_chain_moves_together() {
    let text = nested("  %u = add i32 %i, 3\n  %v = mul i32 %u, 5\n")
        .replace("%go = icmp ult i32 %i.next, %n", "%w = add i32 %v, %i.next\n  %go = icmp ult i32 %w, %n");
    let (after, changed) = run(&text);
    assert!(changed);
    let (outer, _) = after.split_once("inner:").expect("inner");
    assert!(!outer.contains("%u = ") && !outer.contains("%v = "), "{after}");
}

/// `nested` with a sum of two loads in the inner loop's preheader that only the
/// latch reads. Sinking it keeps both loads live across the inner loop where
/// the sum was: at x86-m16 -Os two registers to save, +30 B in one program.
/// Trading one value for one grew three more, by up to 6 B.
fn summed() -> String {
    let body = nested("  %x = load i32, ptr @g\n  %y = load i32, ptr @h\n  %s = add i32 %x, %y\n")
        .replace("%go = icmp ult i32 %i.next, %n", "%w = add i32 %s, %i.next\n  %go = icmp ult i32 %w, %n");
    format!("@g = global i32 2\n@h = global i32 3\n\n{body}")
}

#[test]
fn test_guarded_a_chain_that_adds_live_values_stays() {
    let mut pin = parsed(&summed());
    sunk(&mut pin);
    assert!(!printed(&pin).split_once("inner:").expect("inner").0.contains("%s = "), "the pin moves it");
    let mut guarded = parsed(&summed());
    sunk_under(&mut guarded, InvariantSink::Guarded { ties: false });
    let text = printed(&guarded);
    assert!(text.split_once("inner:").expect("inner").0.contains("%s = "), "{text}");
    // One value for one stays too: it only moves the pressure.
    assert!(text.split_once("inner:").expect("inner").0.contains("%i.next = "), "{text}");
}

/// With ties the counter's increment moves, one value for one as the pin does,
/// and the sum of two loads still stays.
#[test]
fn test_guarded_with_ties_moves_one_value_for_one() {
    let mut guarded = parsed(&summed());
    sunk_under(&mut guarded, InvariantSink::Guarded { ties: true });
    let text = printed(&guarded);
    let (outer, _) = text.split_once("inner:").expect("inner");
    assert!(outer.contains("%s = ") && !outer.contains("%i.next = "), "{text}");
}

/// Operands whose only other uses ran before the loops are not live across
/// them: counted as live, the sum moved and cost two registers.
#[test]
fn test_guarded_a_use_before_the_loop_keeps_nothing_alive() {
    let before =
        "b0:\n  %x = load i32, ptr @g\n  %y = load i32, ptr @h\n  store i32 %x, ptr @h\n  store i32 %y, ptr @g\n";
    let text = summed().replace("  %x = load i32, ptr @g\n  %y = load i32, ptr @h\n", "").replace("b0:\n", before);
    let mut guarded = parsed(&text);
    sunk_under(&mut guarded, InvariantSink::Guarded { ties: false });
    let text = printed(&guarded);
    assert!(text.split_once("inner:").expect("inner").0.contains("%s = "), "{text}");
}

/// A run for one loop of a loop pass manager sinks from that loop alone, as the
/// pin's `sinkUnusedInvariants(L)`: it walked every loop on each run.
#[test]
fn test_a_run_for_one_loop_leaves_the_others() {
    let mut module = parsed(&nested(""));
    let headers: Vec<_> =
        llrm_analysis::cfg::loops_of(f(&mut module)).iter().map(|one| llrm_analysis::cfg::block(one.header)).collect();
    let moved: Vec<bool> = headers
        .iter()
        .map(|&header| {
            let _scope = crate::loopfilter::only(&[header]);
            sunk(&mut module.clone())
        })
        .collect();
    assert_eq!(moved.iter().filter(|&&one| one).count(), 1, "only the inner loop's preheader holds a value: {moved:?}");
}
