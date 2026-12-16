//! `fits` asked `zero_above` with a set made for the question, a bitset over
//! every instruction of the function zeroed afresh each time: 3.2 Gi, 5.9% of
//! QB `synth.c`'s 68000 -O2 compile, in `memset`. One set serves the pass.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use llrm_analysis::demandedbits::{DemandedBits, Environment};
use llrm_transforms::narrowcycle::members;

struct Counting;

thread_local! {
    static BYTES: Cell<usize> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(
        &self,
        layout: Layout,
    ) -> *mut u8 {
        let _ = BYTES.try_with(|bytes| bytes.set(bytes.get() + layout.size()));
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(
        &self,
        pointer: *mut u8,
        layout: Layout,
    ) {
        unsafe { System.dealloc(pointer, layout) }
    }

    unsafe fn realloc(
        &self,
        pointer: *mut u8,
        layout: Layout,
        new_size: usize,
    ) -> *mut u8 {
        let _ = BYTES.try_with(|bytes| bytes.set(bytes.get() + new_size));
        unsafe { System.realloc(pointer, layout, new_size) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// Bytes allocated finding the members of a function of `n` sums, each read
/// in full by a store: every one is a question `zero_above` answers.
fn bytes(n: usize) -> usize {
    let mut text = String::from("define void @f(ptr %p, i32 %x) {\nb0:\n");
    for k in 0..n {
        text += &format!("  %t{k} = add i32 %x, {k}\n  store i32 %t{k}, ptr %p\n");
    }
    text += "  ret void\n}\n";
    let module = llrm_mir::parse::module(&text).unwrap_or_else(|why| panic!("{why:?}"));
    let callees = llrm_mir::memory::callees(&module);
    let layout = llrm_mir::datalayout::DataLayout::default();
    let environment = Environment {
        context: &module.context,
        layout: &layout,
        callees: &callees,
        globals: &module.globals,
        metadata: &module.metadata,
    };
    let (_, _, function) = module.functions().next().expect("@f");
    let demanded = DemandedBits::of(&environment, function);
    let before = BYTES.with(Cell::get);
    let found = members(&environment, &demanded, function, 8);
    assert!(found.iter().next().is_none(), "a sum read in full is no member at 8 bits");
    BYTES.with(Cell::get) - before
}

#[test]
fn the_members_of_a_function_cost_no_set_per_question() {
    let total = bytes(3000);
    assert!(total < 64 * 1024, "{total} B for 3,000 questions");
}

/// A true, a false and a cycle answer in one pass, in this order and the
/// reverse: the shared set must come out of each empty, so each answer is
/// what a fresh set gives (`fits` asserts it empty in debug builds).
#[test]
fn true_false_and_cycle_answers_interleave_on_one_set() {
    let text = "define void @f(ptr %p, i8 %b, i32 %x, i1 %c) {
b0:
  %z = zext i8 %b to i32
  store i32 %z, ptr %p
  %w = add i32 %x, 1
  store i32 %w, ptr %p
  br label %l
l:
  %i = phi i32 [ %z, %b0 ], [ %o, %l ]
  %o = or i32 %i, %z
  store i32 %o, ptr %p
  br i1 %c, label %l, label %e
e:
  ret void
}
";
    let module = llrm_mir::parse::module(text).unwrap_or_else(|why| panic!("{why:?}"));
    let callees = llrm_mir::memory::callees(&module);
    let layout = llrm_mir::datalayout::DataLayout::default();
    let environment = Environment {
        context: &module.context,
        layout: &layout,
        callees: &callees,
        globals: &module.globals,
        metadata: &module.metadata,
    };
    let (_, _, function) = module.functions().next().expect("@f");
    let demanded = DemandedBits::of(&environment, function);
    let found = members(&environment, &demanded, function, 8);
    let names: Vec<_> = found.iter().map(|inst| function.instruction(inst).opcode.clone()).collect();
    // %i and %o (a cycle over a zext of i8: true) are members; %w (false) is
    // not.
    assert_eq!(found.iter().count(), 2, "{names:?}");
}
