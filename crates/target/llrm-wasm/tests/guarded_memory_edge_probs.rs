use llrm_wasm::Width;
use llrm_wasm::dag::Options;
use llrm_wasm::driver::{Level, assembly};

/// Each fill of unknown length adds two blocks around its zero-length guard,
/// without their edge probabilities: a later edge split indexed past the table
/// and llrm-wasm-llc panicked ("insertion index (is 36) should be <= len (is
/// 30)": QB's using.c, locate.c and suggest.c).
#[test]
fn a_critical_edge_after_guarded_fills_is_split() {
    let ir = "target datalayout = \"e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20\"
target triple = \"wasm32-unknown-unknown\"
declare void @llvm.memset.p0.i32(ptr, i8, i32, i1)
declare void @g()
define i32 @f(ptr %p, i32 %n, i32 %a, i1 %c) #0 {
entry:
  call void @llvm.memset.p0.i32(ptr %p, i8 0, i32 %n, i1 false)
  call void @llvm.memset.p0.i32(ptr %p, i8 1, i32 %n, i1 false)
  call void @llvm.memset.p0.i32(ptr %p, i8 2, i32 %n, i1 false)
  %x = mul i32 %a, %a
  br i1 %c, label %then, label %join
then:
  call void @g()
  br label %join
join:
  %r = phi i32 [ %x, %entry ], [ 0, %then ]
  ret i32 %r
}
attributes #0 = { \"target-features\"=\"+bulk-memory,+bulk-memory-opt\" }
";
    let text = assembly(ir, Width::W32, Options { level: Level::O2, ..Options::default() }).unwrap();
    assert_eq!(text.matches("memory.fill").count(), 3, "{text}");
}
