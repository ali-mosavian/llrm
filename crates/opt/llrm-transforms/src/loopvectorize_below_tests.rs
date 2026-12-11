//! `LoopVectorize` of a loop whose exit test is `ult` of the stepped induction
//! against a bound (LVP2): the trip count is the SCEV one.

use llrm_mir::target::Neutral;

use super::LoopVectorize;
use crate::testing::parsed;

fn run(source: &str) -> String {
    let mut module = parsed(source);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(LoopVectorize {
        always: true,
        only_when_forced: false,
        compares: false,
        interleaves: false,
        very_cheap: false,
    });
    manager
        .run_module(
            &mut module,
            std::rc::Rc::new(llrm_arm64::machine::Arm64Machine { platform: llrm_arm64::machine::Platform::Linux }),
        )
        .unwrap();
    crate::testing::printed(&module)
}

/// `for (i = 0; i < n; i += 8) to[i] = e[i]` (words), entered when `n != 0`.
fn copy(step_flags: &str) -> String {
    format!(
        "define void @cpy(ptr %to, ptr %e, i64 %n) {{\nentry:\n  %z = icmp eq i64 %n, 0\n  br i1 %z, label %end, label %loop\nloop:\n  %i = phi i64 [ 0, %entry ], [ %next, %loop ]\n  %p = getelementptr i8, ptr %e, i64 %i\n  %v = load i64, ptr %p\n  %q = getelementptr i8, ptr %to, i64 %i\n  store i64 %v, ptr %q\n  %next = add {step_flags} i64 %i, 8\n  %c = icmp ult i64 %next, %n\n  br i1 %c, label %loop, label %end\nend:\n  ret void\n}}\n"
    )
}

/// A word-copy loop stepping by 8 against an unknown bound with an `ult` exit
/// test was left scalar ("The exit test is not the stepped induction against a
/// loop-invariant bound"): the pin widens it behind a trip-count check and a
/// scalar remainder (QB nhstutil `str_compact`, +204 B at m64 -O3). Without a
/// no-wrap proof the backedge-taken count is not computable and it stays
/// scalar.
#[test]
fn a_loop_stepping_by_eight_against_an_unknown_bound_is_widened() {
    let _ = Neutral;
    let after = run(&copy("nuw"));
    assert!(after.contains("n.vec"), "{after}");
    assert!(after.contains("x i64>"), "{after}");
    let after = run(&copy(""));
    assert!(!after.contains("n.vec"), "{after}");
}
