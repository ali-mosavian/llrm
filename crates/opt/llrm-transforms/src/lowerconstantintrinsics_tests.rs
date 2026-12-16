//! `llvm.is.constant` of an argument stayed in the function to the backend,
//! which refused it: `@_f: llvm.is.constant.i16`.

use llrm_analysis::testing::DOS;

use super::LowerConstantIntrinsics;
use crate::testing::{managed, parsed};

fn lowered(text: &str) -> String {
    let mut module = parsed(&format!("{DOS}{text}"));
    managed(&mut module, LowerConstantIntrinsics)
}

/// An argument is not a constant: the call is false and the branch on it goes
/// to the slow block, which is the only one left.
#[test]
fn is_constant_of_an_argument_is_false_and_its_branch_is_taken() {
    let after = lowered(
        "declare i1 @llvm.is.constant.i16(i16)
define i16 @f(i16 %x) {
b0:
  %c = call i1 @llvm.is.constant.i16(i16 %x)
  br i1 %c, label %fast, label %slow
fast:
  ret i16 1
slow:
  ret i16 2
}
",
    );
    assert!(!after.contains("is.constant.i16(i16 %"), "{after}");
    assert!(!after.contains("ret i16 1"), "{after}");
    assert!(after.contains("ret i16 2"), "{after}");
}

/// A manifest constant is true.
#[test]
fn is_constant_of_a_constant_is_true() {
    let after = lowered(
        "declare i1 @llvm.is.constant.i16(i16)
define i16 @f() {
b0:
  %c = call i1 @llvm.is.constant.i16(i16 7)
  %z = zext i1 %c to i16
  ret i16 %z
}
",
    );
    assert!(after.contains("ret i16 1"), "{after}");
}

/// `llvm.objectsize` stayed in the IR to the backend, which refused it (macOS's
/// `_FORTIFY_SOURCE` headers leave it): an object of unknown size is all ones,
/// or zero where the minimum is asked.
#[test]
fn objectsize_of_an_unknown_object_is_minus_one_or_zero() {
    let after = lowered(
        "declare i64 @llvm.objectsize.i64.p0(ptr, i1, i1, i1)
define i64 @f(ptr %p) {
b0:
  %a = call i64 @llvm.objectsize.i64.p0(ptr %p, i1 false, i1 true, i1 false)
  %b = call i64 @llvm.objectsize.i64.p0(ptr %p, i1 true, i1 true, i1 false)
  %s = add i64 %a, %b
  ret i64 %s
}
",
    );
    assert!(!after.contains("llvm.objectsize.i64.p0(ptr %"), "{after}");
    assert!(after.contains("ret i64 -1"), "{after}");
}

/// Asks for the dominators, as a pass before would, and changes nothing.
struct AsksDominators;

impl llrm_mir::passes::FunctionPass for AsksDominators {
    fn name(&self) -> &'static str {
        "asks-dominators"
    }

    fn run(
        &mut self,
        unit: &mut llrm_mir::passes::Unit,
        analyses: &mut llrm_mir::passes::Analyses,
    ) -> llrm_mir::passes::PreservedAnalyses {
        analyses.get::<llrm_mir::passes::Dominators>(unit.context, unit.layout, unit.function);
        llrm_mir::passes::PreservedAnalyses::all()
    }
}

/// A folded branch took the other block out of the function, so `join` is
/// dominated by `slow` and no longer by `b0`, yet the pass said it kept the
/// dominator tree: every later pass read the tree of the
/// function before (`LLRM_CHECK_PRESERVED`: "lower-constant-intrinsics left
/// dominators, shape held but stale", nhstutil.c and ad.c at -O2).
#[test]
fn a_folded_branch_does_not_keep_the_dominator_tree() {
    let mut module = parsed(&format!(
        "{DOS}declare i1 @llvm.is.constant.i16(i16)
define i16 @f(i16 %x) {{
b0:
  %c = call i1 @llvm.is.constant.i16(i16 %x)
  br i1 %c, label %fast, label %slow
fast:
  br label %join
slow:
  br label %join
join:
  ret i16 %x
}}
"
    ));
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.verify_invalidation = true;
    manager.add(AsksDominators);
    manager.add(LowerConstantIntrinsics);
    let ran = manager.run_module(&mut module, std::rc::Rc::new(crate::testing::Tuned::default()));
    assert_eq!(ran.err(), None);
}
