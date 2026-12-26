//! LSR ranked a solution with fewer base adds before one with fewer registers
//! (Z80L3). histo's counting loop kept three induction variables, two of them
//! in the frame: the module priced 349 B / 4.20M clocks (ucsim 348 B / 3.54M T
//! against SDCC's 332 B / 3.89M T); the pin's order, registers first, 294 B /
//! 3.78M. The same order takes `sum4`'s `djnz` loop apart (11 B / 135 clocks
//! against 20 B / 291) and lz4's second `ldir`, with the same cost deltas, so
//! the driver prices both.

use llrm_z80::compile::{effective, module_priced, text};
use llrm_z80::driver::{Level, Request};

#[test]
fn histo_at_o1_takes_the_alternate_order_that_leaves_one_induction_variable() {
    let ir = include_str!("data/histo_o1.ll");
    let request = effective(ir, &Request::new(Level::O1)).expect("chooses");
    let (bytes, clocks) = module_priced(ir, &request).expect("prices");
    assert!(request.lsr_alternate, "-O1 {bytes} B / {clocks} clocks: the loop keeps three induction variables");
    assert!(bytes <= 310 && clocks <= 4_000_000, "-O1 {bytes} B / {clocks} clocks");
}

#[test]
fn sum4_at_o2_keeps_the_order_that_leaves_its_djnz() {
    let ir = include_str!("kernels/ir/sum4.ll");
    let request = effective(ir, &Request::new(Level::O2)).expect("chooses");
    let asm = text(ir, "sum4", 0, &request).expect("compiles");
    assert!(!request.lsr_alternate && asm.contains("djnz"), "{asm}");
}

/// The trial refused an order that was smaller and any slower: memmove_overlap
/// -O1 stayed at 386 B against 369 for 54 clocks in 32301.
#[test]
fn the_smaller_order_is_taken_where_it_is_slower() {
    let ir = include_str!("data/memmove_overlap_o2.ll");
    let held = Request::new(Level::O1);
    let alternate = Request { lsr_alternate: true, ..held.clone() };
    let [larger, smaller] = [&held, &alternate].map(|one| module_priced(ir, one).expect("prices"));
    assert!(smaller.0 < larger.0, "premise: {smaller:?} against {larger:?}");
    let request = effective(ir, &held).expect("chooses");
    assert!(request.lsr_alternate, "{larger:?} kept, {smaller:?} refused");
}

/// The unroll variant 16 B smaller than the next was the only one LSR's other
/// order was tried on, and came out 32 B larger with it.
#[test]
fn a_close_second_variant_is_tried_with_the_other_lsr_order() {
    let ir = include_str!("data/idioms_o2.ll");
    let chosen = effective(ir, &Request::new(Level::O3)).expect("chooses");
    let (bytes, _) = module_priced(ir, &chosen).expect("prices");
    assert!(bytes <= 1817, "{bytes} B priced");
}
