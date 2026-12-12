//! `AssumptionCache::of_declared` built a default `DataLayout` for every
//! function, even where the module declares no `llvm.assume` and nothing is
//! asked of it (0.16% of a QB suggest.c m32 -Os compile): a function with no
//! assume makes no allocation.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use llrm_mir::parse;
use llrm_mir::valuetracking::AssumptionCache;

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
fn a_function_of_a_module_with_no_assume_makes_its_cache_without_allocating() {
    let module =
        parse::module("define i32 @f(i32 %a) {\nentry:\n  ret i32 %a\n}\n").unwrap_or_else(|error| panic!("{error}"));
    let (_, global, function) = module.functions().find(|(_, g, _)| g.name.as_deref() == Some("f")).expect("@f");
    let _ = global;
    // The first ask reads the environment once.
    let _ = AssumptionCache::of_declared(&module.context, &module.globals, &module.metadata, function, false);
    let before = ALLOCATED.with(Cell::get);
    for _ in 0..100 {
        let cache = AssumptionCache::of_declared(&module.context, &module.globals, &module.metadata, function, false);
        assert!(cache.assumptions_for(llrm_mir::module::Operand::Value(llrm_mir::module::ValueId(0))).is_empty());
    }
    let made = ALLOCATED.with(Cell::get) - before;
    assert_eq!(made, 0, "{made} allocations for 100 caches of a function with no assume");
}
