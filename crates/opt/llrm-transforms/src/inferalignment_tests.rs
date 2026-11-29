use llrm_mir::datalayout::DataLayout;

use super::infer_alignment;
use crate::testing::{parsed, printed};

const DATA: &str = "@a = global [100 x i8] zeroinitializer, align 4\n@b = global [100 x i8] zeroinitializer, align 4\n\
                    declare void @llvm.memcpy.p0.p0.i32(ptr, ptr, i32, i1)\n";

/// @f of `DATA` and `body` after InferAlignment, and whether anything changed.
fn inferred(body: &str) -> (String, bool) {
    let mut module = parsed(&format!("{DATA}define i32 @f(i32 %n, ptr %p) {{\nb0:\n{body}}}\n"));
    let globals = module.globals.clone();
    let metadata = module.metadata.clone();
    let layout = DataLayout::parse("e-p:32:32-i8:8-i16:16-i32:32-i64:32-f32:32-f64:32-f80:32-n8:16:32-S32").unwrap();
    let (context, function) = module.function_mut("f").expect("@f");
    let changed = infer_alignment(context, &globals, &metadata, &layout, function);
    (printed(&module), changed)
}

/// `memcpy` of two `align 4` globals kept align 1 on both arguments, so the
/// backend copied them in bytes (`opt` gives `align 4` on each).
#[test]
fn a_memcpy_of_aligned_globals_gets_their_alignment() {
    let (text, changed) =
        inferred("  call void @llvm.memcpy.p0.p0.i32(ptr @b, ptr @a, i32 100, i1 false)\n  ret i32 0\n");
    assert!(changed);
    assert!(text.contains("ptr align 4 @b, ptr align 4 @a"), "{text}");
}

/// An argument nothing is known about keeps no attribute.
#[test]
fn a_memcpy_of_unknown_pointers_is_left_alone() {
    let (text, changed) =
        inferred("  call void @llvm.memcpy.p0.p0.i32(ptr %p, ptr @a, i32 100, i1 false)\n  ret i32 0\n");
    assert!(changed);
    assert!(text.contains("ptr %p, ptr align 4 @a"), "{text}");
}

/// A load of `@a+8` through align 1 is a dword load (`opt` agrees).
#[test]
fn a_load_at_an_offset_of_an_aligned_global_gets_the_common_alignment() {
    let (text, _) = inferred(
        "  %q = getelementptr [100 x i8], ptr @a, i32 0, i32 8\n  %v = load i32, ptr %q, align 1\n  ret i32 %v\n",
    );
    assert!(text.contains("load i32, ptr %q, align 4"), "{text}");
    let (text, _) = inferred(
        "  %q = getelementptr [100 x i8], ptr @a, i32 0, i32 6\n  %v = load i32, ptr %q, align 1\n  ret i32 %v\n",
    );
    assert!(text.contains("load i32, ptr %q, align 2"), "{text}");
}

/// A pointer an access of align 8 proved aligned lends that to the second
/// access to it, and to one at a multiple-of-eight offset (`opt` agrees).
#[test]
fn an_access_lends_its_alignment_to_later_ones_on_the_same_base() {
    let (text, _) = inferred(
        "  %a = load i32, ptr %p, align 8\n  %q = getelementptr i8, ptr %p, i32 16\n  %v = load i32, ptr %q, align 1\n  \
         %w = load i32, ptr %p, align 1\n  %s = add i32 %a, %v\n  %t = add i32 %s, %w\n  ret i32 %t\n",
    );
    assert!(text.contains("%v = load i32, ptr %q, align 8"), "{text}");
    assert!(text.contains("%w = load i32, ptr %p, align 8"), "{text}");
}

/// `ptrtoint @a & 3` is 0 and `ptrtoint @a & -4` is the address (`opt`
/// agrees).
#[test]
fn a_mask_of_an_aligned_address_is_decided() {
    let (text, changed) = inferred(
        "  %i = ptrtoint ptr @a to i32\n  %m = and i32 %i, 3\n  %k = and i32 %i, -4\n  %r = add i32 %m, %k\n  ret i32 %r\n",
    );
    assert!(changed);
    assert!(text.contains("add i32 0, %i"), "{text}");
}

/// Compile time: every instruction was copied whole to be looked at for a
/// mask, a truncation or a call (56,940 copies, 48 M Ir on memexp -O2). Plain
/// arithmetic and returns are not copied.
#[test]
fn an_instruction_that_is_not_a_mask_a_trunc_or_a_call_is_not_copied() {
    super::COPIES.with(|copies| copies.set(0));
    inferred("  %a = add i32 %n, 1\n  %b = mul i32 %a, 3\n  ret i32 %b\n");
    assert_eq!(super::COPIES.with(std::cell::Cell::get), 0);
    inferred("  %a = and i32 %n, 7\n  ret i32 %a\n");
    assert_eq!(super::COPIES.with(std::cell::Cell::get), 2, "an `and` is copied once a walk");
}

/// `body` of @f under the datalayout `layout`, after InferAlignment.
fn inferred_under(
    layout: &str,
    body: &str,
) -> String {
    let mut module = parsed(&format!("define i32 @f(i32 %n) {{\nb0:\n{body}}}\n"));
    let globals = module.globals.clone();
    let metadata = module.metadata.clone();
    let layout = DataLayout::parse(layout).unwrap();
    let (context, function) = module.function_mut("f").expect("@f");
    infer_alignment(context, &globals, &metadata, &layout, function);
    printed(&module)
}

const WIDE_LOAD: &str = "  %a = alloca [16 x i8]\n  %v = load i64, ptr %a\n  %t = trunc i64 %v to i32\n  ret i32 %t\n";

/// matmul's `short a[8][8]` came out of the m16 pipeline `alloca ..., align 32`
/// at -O2: the layout named no stack alignment (no `S`), so the raise to the
/// preferred alignment of the type accessed had no bound, and a frame that
/// keeps 2 bytes carried a 32-aligned local.
#[test]
fn an_alloca_is_not_raised_past_the_stack_alignment_the_layout_names() {
    let text = inferred_under("e-p:16:16-i32:16-i64:64:128-n8:16:32-S16", WIDE_LOAD);
    assert!(!text.contains("align 16"), "raised past a 2-byte stack: {text}");
}

/// The control: with a stack that keeps 16 bytes the same alloca is raised, so
/// the test above is the bound and not a pass that never raises.
#[test]
fn an_alloca_is_raised_up_to_the_stack_alignment() {
    let text = inferred_under("e-p:16:16-i32:16-i64:64:128-n8:16:32-S128", WIDE_LOAD);
    assert!(text.contains("align 16"), "{text}");
}

/// With no `S` at all the pin raises without a bound
/// (`exceedsNaturalStackAlignment` is false): the reason a target must name its
/// own.
#[test]
fn a_layout_without_a_stack_alignment_raises_without_a_bound() {
    let text = inferred_under("e-p:16:16-i32:16-i64:64:128-n8:16:32", WIDE_LOAD);
    assert!(text.contains("align 16"), "{text}");
}

/// A global was kept at the alignment clang states before optimizing (an m16
/// float array at 2) where `opt` raises it to the preferred alignment of what
/// is loaded through it (Local.cpp#L1532, at every level): nbody_single's
/// arrays went word aligned, 180050 misaligned operands on the 486 at 3 clocks
/// each. Not a declaration or a weak definition.
#[test]
fn a_global_loaded_as_a_float_is_raised_to_its_preferred_alignment() {
    const MODULE: &str = "target datalayout = \"e-p:16:16-i32:16-f32:16:32-f64:16:64-S16\"\n\
        @a = internal global [6 x float] zeroinitializer, align 2\n\
        @e = external global float, align 2\n\
        @w = weak global float 0.0, align 2\n\
        define float @f() {\nb0:\n  %x = load float, ptr @a, align 2\n  %y = load float, ptr @e, align 2\n  \
        %z = load float, ptr @w, align 2\n  %s = fadd float %x, %y\n  %t = fadd float %s, %z\n  ret float %t\n}\n";
    let mut module = parsed(MODULE);
    crate::testing::managed(&mut module, super::InferAlignment::default());
    let aligned = ["a", "e", "w"].map(|name| {
        let global = module.globals.iter().find(|one| one.name.as_deref() == Some(name)).expect("the global");
        let llrm_mir::module::GlobalKind::Variable(variable) = &global.kind else { unreachable!("a variable") };
        variable.align
    });
    assert_eq!(aligned, [Some(4), Some(2), Some(2)]);
}

/// At -Os the raise padded stored data: a zero SINGLE of a BASIC module, in
/// the BC_DATA the image stores, went from 2 to 4 (+2 B, +16 B linked where it
/// moved a paragraph-aligned segment). Where size is preferred the raise is
/// left for the emitter to give only where the padding is free.
#[test]
fn at_size_a_globals_raise_is_kept_only_where_free() {
    const MODULE: &str = "target datalayout = \"e-p:16:16-i32:16-f32:16:32-f64:16:64-S16\"\n\
        @a = internal global [4 x i8] zeroinitializer\n\
        define float @f() {\nb0:\n  %x = load float, ptr @a, align 1\n  ret float %x\n}\n";
    let alignments = |size| {
        let mut module = parsed(MODULE);
        crate::testing::managed(&mut module, super::InferAlignment { size });
        let global = module.globals.iter().find(|one| one.name.as_deref() == Some("a")).expect("the global");
        let llrm_mir::module::GlobalKind::Variable(variable) = &global.kind else { unreachable!("a variable") };
        (variable.align, variable.align_if_free)
    };
    assert_eq!(alignments(false), (Some(4), None));
    assert_eq!(alignments(true), (None, Some(4)));
}
