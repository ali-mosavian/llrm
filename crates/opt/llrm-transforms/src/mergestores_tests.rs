//! `Merge` on straight-line stores: memsets and wider stores.

use llrm_analysis::testing::{DOS, layout};
use llrm_mir::passes::Outer;

use super::Merge;
use crate::testing::{managed, parsed, printed, results};

const MEMSET: &str = "declare void @llvm.memset.p0.i16(ptr, i8, i16, i1)\n\n";

/// @f storing `stores` into an 8-byte local, then returning the byte at `%q`.
fn local(stores: &str) -> String {
    format!(
        "{MEMSET}define i16 @f(i16 %n, i16 %q) {{
b0:
  %a = alloca [8 x i8]
  %p1 = getelementptr i8, ptr %a, i16 1
  %p2 = getelementptr i8, ptr %a, i16 2
  %p4 = getelementptr i8, ptr %a, i16 4
  %p6 = getelementptr i8, ptr %a, i16 6
  %p7 = getelementptr i8, ptr %a, i16 7
{stores}  %r = getelementptr i8, ptr %a, i16 %q
  %v = load i8, ptr %r
  %w = zext i8 %v to i16
  ret i16 %w
}}"
    )
}

const BYTES: &[&[i128]] = &[&[0, 0], &[0, 3], &[0, 6], &[0, 7]];

/// Every dialect's zeroed locals
/// were zeroed a word store at a time: qbdemo's PLASMA grew 38 of them where
/// B$ENRA had cleared the frame, 10% more code over the program.
#[test]
fn adjacent_stores_of_one_byte_are_one_memset() {
    let stores = "  store i16 0, ptr %a\n  store i16 0, ptr %p2\n  store i16 0, ptr %p4\n  store i8 0, ptr %p6\n  store i8 0, ptr %p7\n";
    let before = parsed(&format!("{DOS}{}", local(stores)));
    let mut module = before.clone();
    let text = managed(&mut module, Merge { size: false, widen: true });
    assert!(
        text.contains("call void @llvm.memset.p0.i16(ptr align 2 %a, i8 0, i16 8, i1 false)")
            && !text.contains("store"),
        "{text}"
    );
    assert_eq!(results(&module, BYTES), results(&before, BYTES));
}

/// Three words are a dword and a word as a memset, no fewer stores: kept,
/// as LLVM keeps them. Merged, deedlines' `1, 0, 0, 0` words lost the two
/// dword stores the backend had paired them into, for three.
#[test]
fn stores_a_memset_would_not_reduce_are_kept() {
    let stores = "  store i16 0, ptr %p2\n  store i16 0, ptr %p4\n  store i16 0, ptr %p6\n";
    let before = parsed(&format!("{DOS}{}", local(stores)));
    let mut module = before.clone();
    let text = managed(&mut module, Merge { size: false, widen: true });
    assert!(!text.contains("call void @llvm.memset"), "{text}");
}

/// A gap, another byte, a read between, or a store that overlaps keeps them.
#[test]
fn stores_that_are_not_one_fill_are_kept() {
    let unchanged = |stores: &str| {
        let before = parsed(&format!("{DOS}{}", local(stores)));
        let mut module = before.clone();
        let text = managed(&mut module, Merge { size: false, widen: true });
        assert!(!text.contains("call void @llvm.memset"), "{text}");
        assert_eq!(results(&module, BYTES), results(&before, BYTES));
    };
    unchanged("  store i16 0, ptr %a\n  store i16 0, ptr %p4\n");
    unchanged("  store i16 0, ptr %a\n  store i16 257, ptr %p2\n");
    unchanged("  store i16 0, ptr %a\n  %x = load i8, ptr %p2\n  store i16 0, ptr %p2\n");
    unchanged("  store i16 0, ptr %a\n  store i16 0, ptr %p2\n  store i8 9, ptr %p2\n");
}

/// Constants that are not a memset, being less than the stores they would make,
/// are stores of the widest integer: three words of -1 are a dword and a word,
/// as gcc's `store-merging` and LLVM's `MergeConsecutiveStores` make them
/// (lru's `bprev` and `bnext`: six word stores each at -O2, 20 bytes of its
/// code more than clang's). Two bytes of different values are one word of both,
/// little-endian.
#[test]
fn adjacent_constants_are_stores_of_the_widest_integer() {
    let stores = |text: &str| {
        let before = parsed(&format!("{DOS}{}", local(text)));
        let mut module = before.clone();
        let after = managed(&mut module, Merge { size: false, widen: true });
        assert_eq!(results(&module, BYTES), results(&before, BYTES), "{after}");
        after
    };
    let words = stores("  store i16 -1, ptr %a\n  store i16 -1, ptr %p2\n  store i16 -1, ptr %p4\n");
    assert!(words.contains("store i32 -1, ptr %a") && words.matches("store").count() == 2, "{words}");
    assert!(!words.contains("call void @llvm.memset"), "{words}");
    let bytes = stores("  store i8 18, ptr %a\n  store i8 52, ptr %p1\n");
    assert!(bytes.contains("store i16 13330, ptr %a") && bytes.matches("store").count() == 1, "{bytes}");
}

/// A read between, a store that overlaps, a volatile store, and a dword that
/// would start off its alignment keep their stores.
#[test]
fn constants_that_cannot_be_one_wider_store_are_kept() {
    let kept = |text: &str, count: usize| {
        let before = parsed(&format!("{DOS}{}", local(text)));
        let mut module = before.clone();
        let after = managed(&mut module, Merge { size: false, widen: true });
        assert_eq!(after.matches("store").count(), count, "{after}");
        assert_eq!(results(&module, BYTES), results(&before, BYTES));
    };
    kept("  store i8 18, ptr %a\n  %x = load i8, ptr %a\n  store i8 52, ptr %p1\n", 2);
    kept("  store i16 7, ptr %a\n  store i16 9, ptr %p2\n  store i8 1, ptr %p2\n", 3);
    kept("  store volatile i8 18, ptr %a\n  store i8 52, ptr %p1\n", 2);
    kept("  store i8 18, ptr %p1\n  store i8 52, ptr %p2\n", 2);
}

/// Tuned for size, a pair of constants is one store only where that is fewer
/// code bytes on the target: in 16-bit code two word stores of a value held in
/// a register are six bytes a pair, the dword immediate with its operand-size
/// prefix nine (sum_three -Os +3 bytes); two values that are not held are
/// twelve against nine.
#[test]
fn a_pair_of_constants_is_one_store_tuned_for_size_where_the_bytes_are_fewer() {
    let stores = |text: &str, size: bool| {
        let before = parsed(&format!("{DOS}{}", local(text)));
        let mut module = before.clone();
        let (layout, outer) =
            (layout(&module), Outer::of(&module, Some(std::rc::Rc::new(llrm_x86_m16::Dos::default()))));
        let callees = llrm_mir::memory::callees(&module);
        let (context, function) = module.function_mut("f").expect("@f");
        crate::mergestores::merged_constants(context, &layout, &callees, function, &outer, size);
        let after = printed(&module);
        assert_eq!(results(&module, BYTES), results(&before, BYTES), "{after}");
        after.matches("store").count()
    };
    let held = "  store i16 4, ptr %a\n  store i16 4, ptr %p2\n  store i16 4, ptr %p4\n  store i16 4, ptr %p6\n";
    let unique = "  store i16 7, ptr %a\n  store i16 9, ptr %p2\n";
    assert_eq!(stores(held, false), 2, "speed: two dwords");
    assert_eq!(stores(held, true), 4, "size: a register already holds the 4");
    assert_eq!(stores(unique, true), 1, "size: nine bytes against twelve");
}

/// A target whose backend merges stores (`widen: false`) keeps the stores the
/// pin's IR has: wasm `scroll` -O3 inlined `bench_scroll` into `main` because
/// 80 word stores had become 20 qword stores by the time the inliner priced
/// them (cost under 250 where the pin's is 525), 2150 B for the pin's 1152.
#[test]
fn a_target_that_merges_stores_in_the_backend_keeps_adjacent_constants_apart() {
    let text = "  store i8 18, ptr %a\n  store i8 52, ptr %p1\n";
    let mut module = parsed(&format!("{DOS}{}", local(text)));
    let kept = managed(&mut module, Merge { size: false, widen: false });
    assert_eq!(kept.matches("store i8").count(), 2, "{kept}");
    let mut module = parsed(&format!("{DOS}{}", local(text)));
    let merged = managed(&mut module, Merge { size: false, widen: true });
    assert_eq!(merged.matches("store i8").count(), 0, "{merged}");
}
