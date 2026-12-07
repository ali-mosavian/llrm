//! A copy of constant bytes reads the data as it lies, the first byte in the
//! high bits of a wider load on a big-endian target: the immediates the copy
//! was before the pin's load (`shouldConvertConstantLoadToIntImm`, false on
//! m68k) stored bytes 1, 2, 3, 4 as 0x0201 and 0x0403 (`bitfield_overhang_init`
//! -O0 read 131331 for 66051). The data is the numbers in big-endian order.

use llrm_m68k::driver::{Level, assembly, cpu_of};

const IR: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"
declare void @llvm.memcpy.p0.p0.i32(ptr, ptr, i32, i1)
@c = private unnamed_addr constant [4 x i8] [i8 1, i8 2, i8 3, i8 4], align 2
define void @f(ptr %d) {
  call void @llvm.memcpy.p0.p0.i32(ptr align 2 %d, ptr align 2 @c, i32 4, i1 false)
  ret void
}
";

#[test]
fn copied_constant_bytes_keep_their_order() {
    for cpu in ["68000", "68020"] {
        for level in [Level::O0, Level::O2] {
            let asm = assembly(IR, cpu_of(cpu).unwrap(), level).unwrap_or_else(|why| panic!("{why}"));
            let wrong = ["#513", "#1027", "#67305985"];
            assert!(wrong.iter().all(|w| !asm.contains(w)), "{cpu} {level:?}: little-endian constants:\n{asm}");
            // O0 loads the data as it lies; the mid-end folds a word to the
            // immediate 0x01020304
            assert!(
                asm.contains(".byte\t1, 2, 3, 4") || asm.contains("#16909060"),
                "{cpu} {level:?}: out of order:\n{asm}"
            );
        }
    }
}

const WORDS: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"
declare void @llvm.memcpy.p0.p0.i32(ptr, ptr, i32, i1)
@w = private unnamed_addr constant { i32, i32 } { i32 100000, i32 200000 }, align 4
@h = private unnamed_addr constant { i16, i16 } { i16 258, i16 772 }, align 2
define void @f(ptr %d, ptr %e) {
  call void @llvm.memcpy.p0.p0.i32(ptr align 4 %d, ptr align 4 @w, i32 8, i1 false)
  call void @llvm.memcpy.p0.p0.i32(ptr align 2 %e, ptr align 2 @h, i32 4, i1 false)
  ret void
}
";

/// Integer elements are read as the numbers they are: `{ 100000, 200000 }` was
/// stored as 0xa0860100 (local_initializers -O0 printed 16777216 for 1).
#[test]
fn copied_constant_integers_keep_their_value() {
    for cpu in ["68000", "68020"] {
        let asm = assembly(WORDS, cpu_of(cpu).unwrap(), Level::O0).unwrap_or_else(|why| panic!("{cpu}: {why}"));
        assert!(asm.contains(".byte\t0, 1, 134, 160, 0, 3, 13, 64"), "{cpu}: a word was byte-swapped:\n{asm}");
        assert!(asm.contains(".byte\t1, 2, 3, 4"), "{cpu}: a halfword was byte-swapped:\n{asm}");
    }
}
