use llrm_wasm::Width;
use llrm_wasm::dag::Options;
use llrm_wasm::driver::{Level, assembly};

const IR: &str = "target datalayout = \"e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20\"
target triple = \"wasm32-unknown-unknown\"
@src = private unnamed_addr constant [6 x i16] [i16 1, i16 2, i16 3, i16 4, i16 5, i16 6], align 2
declare void @llvm.memcpy.p0.p0.i32(ptr, ptr, i32, i1)
declare void @use(ptr)
define void @fill() {
  %local = alloca [6 x i16], align 2
  call void @llvm.memcpy.p0.p0.i32(ptr align 2 %local, ptr align 2 @src, i32 12, i1 false)
  call void @use(ptr %local)
  ret void
}
";

/// A local a copy fills kept its stated alignment: a 12-byte one sat at offset
/// 4 of its 16-byte frame where the pin raises it to the copy's 8 bytes and
/// puts it at 0 (struct_of_bytes_field: 9 B of `i32.const 4; i32.add` over the
/// pin).
#[test]
fn a_copy_raises_the_alignment_of_the_local_it_fills() {
    let text = assembly(IR, Width::W32, Options { level: Level::O2, ..Options::default() }).unwrap();
    assert!(!text.contains("i32.const\t4\n\ti32.add"), "the local is not at the frame's base:\n{text}");
    assert!(text.contains("i64.store\t0:p2align=3") || text.contains("i64.store\t0\n"), "{text}");
}
