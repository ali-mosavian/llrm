//! `zero_above` kept the instructions it was asking about in a bitset over
//! every instruction of the function, zeroed afresh per question: 3.2 Gi, 5.9%
//! of QB `synth.c`'s 68000 -O2 compile, in `memset`. It keeps a small set of
//! them.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use llrm_mir::module::Operand;
use llrm_transforms::narrowcycle::zero_above;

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

/// Bytes allocated by 200 questions about the last value of a function of
/// `filler` other instructions.
fn bytes(filler: usize) -> usize {
    let mut text = String::from("define i32 @f(i32 %x) {\nb0:\n");
    for k in 0..filler {
        text += &format!("  %t{k} = add i32 %x, {k}\n");
    }
    text += "  %r = and i32 %x, 255\n  ret i32 %r\n}\n";
    let module = llrm_mir::parse::module(&text).unwrap_or_else(|why| panic!("{why:?}"));
    let (_, _, function) = module.functions().next().expect("@f");
    let (_, last) = function
        .walk()
        .filter(|(_, inst)| function.instruction(*inst).result.is_some())
        .last()
        .expect("an instruction");
    let result = function.instruction(last).result.expect("a result");
    let before = BYTES.with(Cell::get);
    for _ in 0..200 {
        assert!(zero_above(
            &module.context,
            function,
            Operand::Value(result),
            8,
            &mut llrm_support::hash::HashSet::default()
        ));
    }
    BYTES.with(Cell::get) - before
}

#[test]
fn a_question_about_one_value_allocates_nothing_of_the_functions_size() {
    let (small, large) = (bytes(50), bytes(20_000));
    assert!(
        large <= small * 2 && large < 200 * 64,
        "{small} B at 50 instructions, {large} B at 20,000 (200 questions)"
    );
}
