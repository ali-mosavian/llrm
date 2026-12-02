//! A function emitted more than once (a layout, a sink, a callee-save choice)
//! ran the register allocator again on the very function it had just
//! allocated: 9 emissions of `bench_recmany`'s file allocated 9 times. The
//! file's emissions are now 16 (see `emit_variants`): four more
//! emissions: the functions that now save through `__csave_ax` are each
//! written once more inline to price the helpers. That writes the text again,
//! not the allocation: `allocations` below is unchanged. The module is also
//! compiled again with the carry chain for its two long steps
//! (`long_step_trial`), which it keeps: 16 more, 32 in all, and as many
//! allocations again. Its dead carry saves (dropped before allocation) make a
//! third pass, with them dropped after (`save_drop_trial`): 64 in all.
//!
//! #11058's copy order moved one emission of `bench_recmany` to a text the
//! cache had not seen: 14 allocations of it, not 13, so 26 in all, not 25
//! (`LLRM_6502_GREEDY_ONLY='?' cargo test -p llrm-6502 --test alloc_cache --
//! --nocapture` names each; no other function moved). The property is that an
//! emission allocates only when its text changed: 26 of 64.

use llrm_6502::alloc::{allocations, emit_runs};
use llrm_6502::driver::{Level, Request, assembly};

#[test]
fn a_function_emitted_again_is_allocated_again_only_when_it_changed() {
    let (runs, made) = (emit_runs(), allocations());
    let text = assembly(include_str!("data/recmany_o1.ll"), &Request::new(Level::O2)).unwrap_or_else(|e| panic!("{e}"));
    assert!(text.contains("bench_recmany:"), "{text}");
    let (runs, made) = (emit_runs() - runs, allocations() - made);
    assert_eq!(runs, 64, "emissions of the functions of the file");
    // the 4 inputs of the plain and layout emissions, and one each for
    // `bench_recmany` and `main` without the wide commute
    // doubled by the second compile (`long_step_trial`), whose selections are
    // new ones, and by the third (`save_drop_trial`), whose carry saves are not
    // the same text: 12 more
    assert!(made < runs / 2, "{made} allocations for {runs} emissions: the cache is not reused");
    // The exact count pins today's output (`bench_recmany` 14 of them); the
    // property is the bound above.
    assert_eq!(made, 26, "allocations of them");
}
