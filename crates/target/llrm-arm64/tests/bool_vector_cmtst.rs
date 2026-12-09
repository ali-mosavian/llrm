//! A `<8 x i1>` load extended is the pin's `ld1r`, `cmtst`, `ushr` (pin llc
//! `-O1`). Ours compared `(x & m) == m` with `cmeq` and a second constant, as
//! the single-bit lanes' `(x & m) != 0` fold was scalar only.

use llrm_arm64::driver;
use llrm_arm64::machine::Platform;

#[test]
fn a_bool_vector_load_extended_is_ld1r_cmtst_ushr() {
    let ir = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
target triple = \"aarch64-unknown-linux-gnu\"\n\
define void @f(ptr %p, ptr %r) {\n  %a = load <8 x i1>, ptr %p\n  %z = zext <8 x i1> %a to <8 x i8>\n  store <8 x i8> %z, ptr %r\n  ret void\n}\n";
    let asm = driver::assembly(ir, Platform::Linux, true).expect("lowers");
    let ops: Vec<&str> = asm.lines().filter_map(|line| line.split_whitespace().next()).collect();
    assert!(asm.contains("ld1r { v16.8b }") && asm.contains("cmtst v16.8b, v16.8b, v17.8b"), "{asm}");
    assert!(!ops.contains(&"cmeq") && !ops.contains(&"and"), "{asm}");
}
