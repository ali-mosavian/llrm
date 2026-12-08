mod common;

use llrm_6502::driver::{Level, Request, assembly};

/// The pin's default `shouldConvertConstantLoadToIntImm` (load from the data)
/// grew struct_of_bytes_field from 243 to 293 B on the 6502.
#[test]
fn a_constant_copy_stores_immediates() {
    let ir = format!(
        "target datalayout = \"{}\"\n{}",
        common::pipeline::datalayout(),
        "@table = private unnamed_addr constant [12 x i8] c\"\\11\\22\\33\\44\\55\\66\\77\\88\\99\\AA\\BB\\CC\", align 1
declare void @llvm.memcpy.p0.p0.i16(ptr, ptr, i16, i1)
define void @copy(ptr %d) {
  call void @llvm.memcpy.p0.p0.i16(ptr %d, ptr @table, i16 12, i1 false)
  ret void
}
"
    );
    let text = assembly(&ir, &Request::new(Level::O2)).unwrap();
    for byte in ["#17", "#34", "#51", "#68", "#153", "#204"] {
        assert!(text.contains(byte), "{byte}:\n{text}");
    }
}
