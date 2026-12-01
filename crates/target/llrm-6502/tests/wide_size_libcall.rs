//! `llvm.memset.p0.i64` and `llvm.memcpy.p0.p0.i64` (clang's zeroing of a
//! compound literal at -O0) on a 16-bit target: the size goes as the
//! pointer-sized word (`getMemset`, `getCopyToParts` truncates). m68k's callee
//! read the high word of the 64-bit size as its length and cleared nothing;
//! here the low word comes first, so the run passes before and after the fix
//! and guards the argument change.

mod common;

use llrm_6502::driver::{Level, Request, assembly};

const PROBE: &str = "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8-S8\"

declare void @llvm.memset.p0.i64(ptr, i8, i64, i1)
declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)
declare void @touch(ptr)

define internal i8 @peek(ptr %p) noinline {
  %q = getelementptr i8, ptr %p, i16 1
  %v = load volatile i8, ptr %q
  ret i8 %v
}

define i8 @probe() {
entry:
  %a = alloca [300 x i8]
  %b = alloca [300 x i8]
  %p = getelementptr i8, ptr %a, i16 1
  store volatile i8 7, ptr %p
  call void @llvm.memset.p0.i64(ptr %a, i8 0, i64 300, i1 false)
  call void @touch(ptr %a)
  %q = getelementptr i8, ptr %b, i16 1
  store volatile i8 9, ptr %q
  call void @llvm.memcpy.p0.p0.i64(ptr %b, ptr %a, i64 300, i1 false)
  %v = call i8 @peek(ptr %b)
  %r = add i8 %v, 5
  ret i8 %r
}
";

#[test]
fn a_64_bit_size_reaches_memset_and_memcpy_as_the_pointer_sized_length() {
    for level in [Level::O1, Level::Os] {
        let compiled = assembly(PROBE, &Request::new(level)).unwrap();
        assert!(compiled.contains("jsr memset") && compiled.contains("jsr memcpy"), "{level:?}: no calls:\n{compiled}");
        let functions: String =
            compiled.lines().filter(|line| !line.contains(" = $")).map(|line| format!("{line}\n")).collect();
        // `touch` keeps the copy a copy: nothing seen of `a` after the clear
        let extra = format!("{functions}touch:\n  rts\n");
        let main = "  lda #0\n  sta rc0\n  lda #$F0\n  sta rc1\n  jsr probe\n";
        assert_eq!(common::run_with("wide-size-libcall", main, &extra), 5, "{level:?}:\n{compiled}");
    }
}
