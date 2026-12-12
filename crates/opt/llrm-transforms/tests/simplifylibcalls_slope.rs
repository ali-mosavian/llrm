//! The pass is linear in the functions of a module: `strcmp(p, "x")` asks the
//! sizes of the module's globals, which are measured once for the module, not
//! once for each function. Doubling the functions (and the globals) must not
//! quadruple the work.
//!
//! The work is the bytes the pass allocates: a per-function walk or copy of the
//! module's globals shows as quadratic growth, and the count is the same on
//! every run. This test used to compare seconds; under load 37 the ratio read
//! 1.99-3.37 on a head whose instruction count equalled its base, and it
//! refused a merge batch (#11641).

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering};

use llrm_mir::libfunc::Routine;
use llrm_mir::passes::PassManager;
use llrm_mir::target::Neutral;
use llrm_transforms::simplifylibcalls::SimplifyLibCalls;

fn module(functions: usize) -> String {
    let mut text = String::from("@a = private constant [4 x i8] c\"abc\\00\"\ndeclare i32 @strcmp(ptr, ptr)\n");
    for at in 0..functions {
        text += &format!("@g{at} = global [4 x i8] zeroinitializer\n");
        text += &format!(
            "define i32 @f{at}(ptr dereferenceable(4) %p) {{\nb0:\n  %r = call i32 @strcmp(ptr %p, ptr @a)\n  %c = icmp eq i32 %r, 0\n  %z = zext i1 %c to i32\n  ret i32 %z\n}}\n"
        );
    }
    text
}

/// Counts the bytes requested from the allocator. The test binary holds one
/// test, so nothing else allocates while the pass runs.
struct Counting;

static REQUESTED: AtomicU64 = AtomicU64::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(
        &self,
        layout: Layout,
    ) -> *mut u8 {
        REQUESTED.fetch_add(layout.size() as u64, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(
        &self,
        ptr: *mut u8,
        layout: Layout,
    ) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(
        &self,
        ptr: *mut u8,
        layout: Layout,
        new_size: usize,
    ) -> *mut u8 {
        REQUESTED.fetch_add(new_size as u64, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Bytes the pass requests on a module of `functions` functions.
fn requested(functions: usize) -> u64 {
    let mut module = llrm_mir::parse::module(&module(functions)).expect("parses");
    let mut manager = PassManager::default();
    let memcmp = Routine { standard: "memcmp", symbol: "memcmp".into(), calling_convention: 0 };
    manager.add(SimplifyLibCalls::with_routines(vec![memcmp]));
    let before = REQUESTED.load(Ordering::Relaxed);
    manager.run_module(&mut module, std::rc::Rc::new(Neutral)).expect("runs");
    let work = REQUESTED.load(Ordering::Relaxed) - before;
    assert!(llrm_mir::print::module(&module).contains("@memcmp(ptr %p, ptr @a, i64 4)"));
    work
}

#[test]
fn test_doubling_the_functions_does_not_quadruple_the_work() {
    let (small, large) = (requested(600), requested(1200));
    eprintln!("600: {small} B, 1200: {large} B, ratio {:.2}", large as f64 / small as f64);
    assert!(large * 10 < 25 * small, "600 functions {small} B, 1200 functions {large} B");
}
