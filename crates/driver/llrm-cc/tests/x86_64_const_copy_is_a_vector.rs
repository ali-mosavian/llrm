//! x86-64: a 16-byte copy from a constant global (a struct table, a byte
//! table, a string) was stored as two 64-bit immediates (`movabs` + `mov`
//! pairs, 28 B per copy); the pin loads the 16 bytes (`movaps` + `movups`, 13 B
//! and 16 B of rodata). pscr.c -O1 +128 B against the pin on that.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::process::Command;

const IR: &str =
    "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
target triple = \"x86_64-unknown-linux-gnu\"
%S = type { i8, i8 }
@bytes = internal unnamed_addr constant [16 x i8] c\"\\50\\19\\50\\2B\\50\\32\\50\\3C\\84\\19\\84\\2B\\84\\32\\84\\3C\", align 16
@structs = internal unnamed_addr constant [8 x %S] [%S { i8 80, i8 25 }, %S { i8 80, i8 43 }, %S { i8 80, i8 50 }, %S { i8 80, i8 60 }, %S { i8 -124, i8 25 }, %S { i8 -124, i8 43 }, %S { i8 -124, i8 50 }, %S { i8 -124, i8 60 }], align 16
@text = private unnamed_addr constant [16 x i8] c\"0123456789abcdef\", align 1
define void @from_bytes(ptr %out) #0 {
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %out, ptr align 16 @bytes, i64 16, i1 false)
  ret void
}
define void @from_structs(ptr %out) #0 {
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %out, ptr align 16 @structs, i64 16, i1 false)
  ret void
}
define void @from_text(ptr %out) #0 {
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %out, ptr align 1 @text, i64 16, i1 false)
  ret void
}
declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)
attributes #0 = { nounwind \"target-cpu\"=\"x86-64\" \"target-features\"=\"+cmov,+cx8,+fxsr,+mmx,+sse,+sse2,+x87\" \"tune-cpu\"=\"generic\" }
";

#[test]
fn a_16_byte_copy_from_a_constant_global_loads_a_vector() {
    let dir = scratch::dir("const-copy-vector");
    let (source, asm) = (dir.join("f.ll"), dir.join("f.s"));
    std::fs::write(&source, IR).unwrap();
    for level in ["-O1", "-O2"] {
        let run = Command::new(tools::llc()).args([level, "-m64", "-S", "-o"]).arg(&asm).arg(&source).output().unwrap();
        assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
        let text = std::fs::read_to_string(&asm).unwrap();
        assert_eq!(text.matches("movups xmmword ptr [rdi], xmm0").count(), 3, "{level}:\n{text}");
        assert!(!text.contains("mov rax,"), "{level}: the copy was stored as immediates:\n{text}");
    }
}
