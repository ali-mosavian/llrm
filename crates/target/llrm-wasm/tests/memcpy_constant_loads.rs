use llrm_wasm::Width;
use llrm_wasm::dag::Options;
use llrm_wasm::driver::{Level, assembly};

const IR: &str = "target datalayout = \"e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20\"
target triple = \"wasm32-unknown-unknown\"
%pair = type { i32, i32 }
@table = private unnamed_addr constant [2 x %pair] [%pair { i32 168364039, i32 1 }, %pair { i32 2, i32 3 }], align 4
declare void @llvm.memcpy.p0.p0.i32(ptr, ptr, i32, i1)
define void @copy(ptr %d) {
  call void @llvm.memcpy.p0.p0.i32(ptr align 4 %d, ptr align 4 @table, i32 16, i1 false)
  ret void
}
";

/// A copy of a constant global was stored as immediates on every target; the
/// pin's `shouldConvertConstantLoadToIntImm` is false on WebAssembly, so it
/// loads from the data segment (struct_of_bytes_field -O2: ours 158 B and 99
/// instructions, the pin 152 and 95).
#[test]
fn a_constant_copy_loads_from_the_data_as_the_pin_does() {
    for level in [Level::O1, Level::O2] {
        let text = assembly(IR, Width::W32, Options { level, ..Options::default() }).unwrap();
        assert!(text.contains("i64.load\t.L") || text.contains("i32.load\t.L"), "{text}");
        assert!(!text.contains("168364039"), "{text}");
    }
}
