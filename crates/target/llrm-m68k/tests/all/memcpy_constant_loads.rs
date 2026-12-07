//! A copy from a constant global loads from the data:
//! `shouldConvertConstantLoadToIntImm` is false on m68k in the pin, which has
//! no immediate stores for it (`move.l (.Lc,%pc), (%a0)`).

use llrm_m68k::driver::{Level, assembly, cpu_of};

const IR: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"
declare void @llvm.memcpy.p0.p0.i32(ptr, ptr, i32, i1)
@c = private unnamed_addr constant [3 x i32] [i32 100000, i32 200000, i32 300000], align 4
define void @f(ptr %d) {
  call void @llvm.memcpy.p0.p0.i32(ptr align 4 %d, ptr align 4 @c, i32 12, i1 false)
  ret void
}
";

#[test]
fn a_constant_copy_loads_from_the_data_as_the_pin_does() {
    for cpu in ["68000", "68020"] {
        let asm = assembly(IR, cpu_of(cpu).unwrap(), Level::O2).unwrap_or_else(|why| panic!("{why}"));
        assert!(!asm.contains("#100000") && !asm.contains("#200000"), "{cpu}: immediates:\n{asm}");
        assert!(asm.contains("(c,%pc)") && asm.contains("(c+8,%pc)"), "{cpu}: no load from the constant:\n{asm}");
    }
}
