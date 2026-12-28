//! The first `intrinsic_cost` call parsed the 1057-line price text into a
//! hash map: 1.06 M Ir on d_faces -O2, once per process. A lookup allocates
//! nothing. The first vector price parsed 7,384 lines, 5 M instructions, for
//! every small file whose vectors were priced. Alone in its binary: a table was
//! built once per process, by whichever test came first.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use llrm_mir::tti::{CastKind, Cost, CostKind, Tti, Ty, VectorTy};
use llrm_x86::tti::X86;

struct Counting;

thread_local! {
    static ALLOCATED: Cell<usize> = const { Cell::new(0) };
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(
        &self,
        layout: Layout,
    ) -> *mut u8 {
        ALLOCATED.with(|count| count.set(count.get() + 1));
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(
        &self,
        pointer: *mut u8,
        layout: Layout,
    ) {
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

#[test]
fn test_the_first_intrinsic_price_builds_no_table() {
    let x86 = X86::of_cpu("i486").unwrap();
    let before = ALLOCATED.with(Cell::get);
    let cost = x86.intrinsic_cost("llvm.abs.i32", None, &[], CostKind::CodeSize);
    let after = ALLOCATED.with(Cell::get);
    assert_eq!(cost, Cost::of(3));
    assert_eq!(after - before, 0, "a lookup allocated");
}

/// The words of the key are strings; the 7,384 rows are not.
#[test]
fn test_the_first_vector_price_builds_no_table() {
    let mut x86 = X86::of_cpu("x86-64").unwrap();
    x86.tuning.vector_float_costs = true;
    let (floats, shorts) = (VectorTy { lane: Ty::Float, count: 2 }, VectorTy { lane: Ty::Int(16), count: 2 });
    let before = ALLOCATED.with(Cell::get);
    let cost = x86.vector_cast_cost(CastKind::SIToFP, floats, shorts, CostKind::CodeSize);
    let after = ALLOCATED.with(Cell::get);
    assert_eq!(cost, Some(Cost::of(1)));
    assert!(after - before < 16, "a lookup allocated {} times", after - before);
}
