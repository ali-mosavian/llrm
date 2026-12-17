//! `LLRM_CHECK_STALE` compares a held `GlobalsModRef` with the `Settled` fresh
//! result. The pin never recomputes between its recompute points, so a pass
//! that adds `llvm.assume` or `llvm.experimental.noalias.scope.decl` leaves
//! the held result as it was; the pin's own recompute would call them
//! `ModRef` + `mayReadAnyGlobal` and the oracle refused 7 QB units for it.
//! What a real new memory operation does must still be refused.

use super::*;
use crate::testing::parsed;

const ASSUME: &str =
    "declare void @llvm.assume(i1) nocallback nosync nofree willreturn memory(inaccessiblemem: write)\n";
const SCOPE: &str = "declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nosync nofree willreturn memory(inaccessiblemem: readwrite)\n";

/// Whether the result held before `before` still covers `after`, as the pin
/// would work it out and as the oracle settles it.
fn covered(
    before: &str,
    after: &str,
) -> (bool, bool) {
    let held = compute(&parsed(before));
    let after = parsed(after);
    let pin = compute_as(&after, BTreeSet::new(), Fresh::Pin);
    let settled = compute_as(&after, BTreeSet::new(), Fresh::Settled);
    (held.covers(&pin), held.covers(&settled))
}

fn with_call(
    declaration: &str,
    call: &str,
) -> (String, String) {
    let body = |call: &str| {
        format!(
            "@g = internal global i32 0\n\n{declaration}\ndefine i32 @f(i32 %x) {{\nb0:\n  {call}\n  ret i32 %x\n}}\n\n\
             define i32 @user(i32 %x) {{\nb0:\n  %r = call i32 @f(i32 %x)\n  %v = load i32, ptr @g\n  %s = add i32 %v, %r\n  ret i32 %s\n}}\n"
        )
    };
    (body(""), body(call))
}

/// A held result calls a function that touches nothing a pure one; a pass adds
/// `llvm.assume` to it. Pin-fresh says ModRef + mayReadAny (what refused
/// ad.c, chain.c and five more units); the settled result says as held.
#[test]
fn an_assume_added_since_leaves_a_held_result_covering() {
    let (before, after) = with_call(ASSUME, "call void @llvm.assume(i1 true)");
    assert_eq!(covered(&before, &after), (false, true));
}

/// The inliner's `llvm.experimental.noalias.scope.decl` (string.c).
#[test]
fn a_noalias_scope_decl_added_since_leaves_a_held_result_covering() {
    let nodes = "!0 = distinct !{!0, !\"d\"}\n!1 = distinct !{!1, !0, !\"s\"}\n!2 = !{!1}\n";
    let (before, after) = with_call(SCOPE, "call void @llvm.experimental.noalias.scope.decl(metadata !2)");
    assert_eq!(covered(&format!("{before}{nodes}"), &format!("{after}{nodes}")), (false, true));
}

/// A call that touches argument memory is no relief: a new bcmp without the
/// attributes the library states (stale-repro-bcmp.c before the fix) is a
/// new memory operation of any global.
#[test]
fn a_call_to_a_declaration_without_attributes_still_trips() {
    let (before, after) = with_call("declare void @opaque(i32)\n", "call void @opaque(i32 %x)");
    assert_eq!(covered(&before, &after), (false, false));
}

/// A call whose declaration says it may call back into the module.
#[test]
fn an_inaccessible_only_call_that_may_call_back_still_trips() {
    let (before, after) =
        with_call("declare void @callback(i1) memory(inaccessiblemem: write)\n", "call void @callback(i1 true)");
    assert_eq!(covered(&before, &after), (false, false));
}

/// A tracked global read where the held result said it was not.
#[test]
fn a_load_of_a_tracked_global_added_since_still_trips() {
    let before = "@g = internal global i32 0\n\ndefine i32 @f(i32 %x) {\nb0:\n  ret i32 %x\n}\n";
    let after =
        "@g = internal global i32 0\n\ndefine i32 @f(i32 %x) {\nb0:\n  %v = load i32, ptr @g\n  ret i32 %v\n}\n";
    assert_eq!(covered(before, after), (false, false));
}

/// A tracked global whose address a pass has since stored away.
#[test]
fn a_tracked_global_whose_address_escapes_since_still_trips() {
    let before = "@g = internal global i32 0\n@keep = internal global ptr null\n\ndefine i32 @f() {\nb0:\n  %v = load i32, ptr @g\n  ret i32 %v\n}\n";
    let after = "@g = internal global i32 0\n@keep = internal global ptr null\n\ndefine i32 @f() {\nb0:\n  store ptr @g, ptr @keep\n  %v = load i32, ptr @g\n  ret i32 %v\n}\n";
    assert_eq!(covered(before, after), (false, false));
}

/// A function that has come to write through a pointer.
#[test]
fn a_function_that_writes_since_is_still_wider_than_held() {
    let before = "define void @f(ptr %p) {\nb0:\n  ret void\n}\n";
    let after = "define void @f(ptr %p) {\nb0:\n  store i32 1, ptr %p\n  ret void\n}\n";
    assert_eq!(covered(before, after), (false, false));
}

/// InstCombine replaces an alloca copied from a constant global by the global
/// (ptick.c): the constant's address is now passed on. Nothing writes a
/// constant, so a held claim about it stands; `f` already wrote through its
/// argument, and the callee only reads its argument.
#[test]
fn a_constant_global_whose_address_is_taken_since_still_covers() {
    let decl = "declare void @use(ptr) nocallback nosync nofree willreturn memory(argmem: read)\n";
    let body = |call: &str| {
        format!(
            "@k = internal constant i32 7\n\n{decl}\ndefine i32 @f(ptr %p) {{\nb0:\n  store i32 1, ptr %p\n  %v = load i32, ptr @k\n  {call}\n  ret i32 %v\n}}\n"
        )
    };
    assert_eq!(covered(&body(""), &body("call void @use(ptr @k)")), (false, true));
}

/// The same for a global that is not constant: the write the callee may make
/// is the new fact, and it trips.
#[test]
fn a_writable_global_whose_address_is_taken_since_still_trips() {
    let decl = "declare void @use(ptr) nocallback nosync nofree willreturn memory(argmem: read)\n";
    let body = |call: &str| {
        format!(
            "@k = internal global i32 7\n\n{decl}\ndefine i32 @f(ptr %p) {{\nb0:\n  store i32 1, ptr %p\n  %v = load i32, ptr @k\n  {call}\n  ret i32 %v\n}}\n"
        )
    };
    assert_eq!(covered(&body(""), &body("call void @use(ptr @k)")), (false, false));
}
