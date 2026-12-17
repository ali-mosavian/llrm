//! A table index `t[x >> 10]` of a loaded `i32` was `lsr #7; and #0x1fffff8;
//! ldr [t, off]`: the shift pair became a mask before the load's scaled
//! register offset could take the `shl`. The pin keeps the pair there
//! (`shouldFoldConstantShiftPairToMask`): `lsr #10; ldr [t, x, lsl #3]`.

use std::process::Command;

const HEAD: &str = "target triple = \"aarch64-unknown-linux-gnu\"\n\
target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n";

fn assembly(ir: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.s"));
    std::fs::write(&input, format!("{HEAD}{ir}")).unwrap();
    let said = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", "-O2", "-o"])
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    std::fs::read_to_string(&output).unwrap()
}

#[test]
fn a_pointer_table_index_keeps_its_shift_for_the_scaled_load() {
    let text = assembly(
        "define i64 @f(ptr %c, ptr %t, ptr %u) optsize {\n  %x = load i32, ptr %c, align 8\n  \
         %z0 = icmp eq i32 %x, 0\n  br i1 %z0, label %out, label %a\na:\n  %lim = load i32, ptr %u\n  \
         %lt = icmp ult i32 %x, %lim\n  br i1 %lt, label %b, label %out\nb:\n  %s = lshr i32 %x, 10\n  \
         %z = zext nneg i32 %s to i64\n  %p = getelementptr inbounds nuw [8 x i8], ptr %t, i64 %z\n  \
         %v = load ptr, ptr %p\n  %m = and i32 %x, 1023\n  %mz = zext nneg i32 %m to i64\n  \
         %q = getelementptr inbounds nuw i8, ptr %v, i64 %mz\n  %r = load i64, ptr %q\n  ret i64 %r\n\
         out:\n  ret i64 0\n}\n",
    );
    assert!(text.contains("lsl #3]"), "no scaled offset:\n{text}");
    assert!(!text.contains("0x1fffff8"), "the pair became a mask:\n{text}");
}

fn one(body: &str) -> String {
    assembly(&format!("define i32 @f(i32 %x, ptr %p, ptr %t) {{\n{body}\n}}\n"))
}

/// Rule 1 (`AArch64ISelLowering.cpp:20480`): a shift pair whose inner shift
/// has another use stays two shifts: not an `and` (equal amounts are another fold, not covered here).
#[test]
fn a_shared_inner_shift_keeps_the_pair() {
    let text = one("  %s = lshr i32 %x, 7\n  store i32 %s, ptr %p\n  %l = shl i32 %s, 3\n  ret i32 %l");
    assert!(!text.contains("and ") && !text.contains("0xfffffff8"), "{text}");
}

/// Rule 2 (`:20485-20489`): `srl (shl x, 3), 5` (c1 < c2) is one `ubfx`, not a
/// shift and a mask; with c1 >= c2 the pair is the mask form (`ubfiz`).
#[test]
fn a_shl_then_srl_is_a_bitfield_extract() {
    let text = one("  %s = shl i32 %x, 3\n  %l = lshr i32 %s, 5\n  ret i32 %l");
    assert!(text.contains("ubfm w0, w0, #2, #28") && !text.contains("and "), "{text}");
}

/// Rule 3 (`:20493-20508`) for an `i32` table: `t[x >> 7]` is `lsr; ldr
/// [t, w, uxtw #2]`, no mask.
#[test]
fn an_int_table_index_keeps_its_shift_for_the_scaled_load() {
    let text = one(
        "  %s = lshr i32 %x, 7\n  %z = zext i32 %s to i64\n  %a = getelementptr inbounds i32, ptr %t, i64 %z\n  \
         %v = load i32, ptr %a\n  ret i32 %v",
    );
    assert!(text.contains("uxtw #2]") && !text.contains("and "), "{text}");
}
