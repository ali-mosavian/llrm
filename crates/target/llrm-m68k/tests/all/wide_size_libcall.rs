//! `llvm.memset.p0.i64` (clang's zeroing of a compound literal at -O0) on a
//! 32-bit target: the size went to `memset` as two words, so the callee read
//! the high one, 0, as its length and cleared nothing. QB's `symb_new` left
//! its tables' fields as garbage and every unit test crashed at -O0. The pin
//! passes the size as the pointer-sized integer (`getMemset`,
//! `getCopyToParts` truncates).

use llrm_m68k::compile::{Options, items_with};
use llrm_m68k::dagisel::hooks::Cpu;
use llrm_m68k::object::{executable, start, write_executable};

use crate::support;

const DATALAYOUT: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"";

/// A `memset` and a `memcpy` of their own, byte by byte through volatile
/// stores so nothing turns them back into calls of themselves.
const RUNTIME: &str = "
define ptr @memset(ptr %d, i32 %c, i32 %n) #0 {
entry:
  %b = trunc i32 %c to i8
  br label %head
head:
  %i = phi i32 [ 0, %entry ], [ %j, %body ]
  %more = icmp ult i32 %i, %n
  br i1 %more, label %body, label %done
body:
  %p = getelementptr i8, ptr %d, i32 %i
  store volatile i8 %b, ptr %p
  %j = add i32 %i, 1
  br label %head
done:
  ret ptr %d
}
define ptr @memcpy(ptr %d, ptr %s, i32 %n) #0 {
entry:
  br label %head
head:
  %i = phi i32 [ 0, %entry ], [ %j, %body ]
  %more = icmp ult i32 %i, %n
  br i1 %more, label %body, label %done
body:
  %q = getelementptr i8, ptr %s, i32 %i
  %v = load volatile i8, ptr %q
  %p = getelementptr i8, ptr %d, i32 %i
  store volatile i8 %v, ptr %p
  %j = add i32 %i, 1
  br label %head
done:
  ret ptr %d
}
attributes #0 = { noinline }
";

/// The second word of a 400-byte buffer, set to 7 and then cleared through
/// `memset` with an i64 size and copied through `memcpy` with one: 5 + 0.
#[test]
fn a_64_bit_size_reaches_memset_and_memcpy_as_the_pointer_sized_length() {
    let Some(qemu) = support::qemu() else { return };
    let ir = format!(
        "{DATALAYOUT}
declare void @llvm.memset.p0.i64(ptr, i8, i64, i1)
declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)
{RUNTIME}
define internal i32 @peek(ptr %p) #0 {{
  %q = getelementptr [100 x i32], ptr %p, i32 0, i32 1
  %v = load volatile i32, ptr %q
  ret i32 %v
}}
define i32 @f(i32 %n) {{
  %a = alloca [100 x i32]
  %b = alloca [100 x i32]
  %p = getelementptr [100 x i32], ptr %a, i32 0, i32 1
  store volatile i32 7, ptr %p
  call void @llvm.memset.p0.i64(ptr %a, i8 0, i64 400, i1 false)
  %q = getelementptr [100 x i32], ptr %b, i32 0, i32 1
  store volatile i32 9, ptr %q
  call void @llvm.memcpy.p0.p0.i64(ptr %b, ptr %a, i64 400, i1 false)
  %v = call i32 @peek(ptr %b)
  %r = add i32 %v, %n
  ret i32 %r
}}"
    );
    let module = llrm_mir::parse::module(&ir).expect("parses");
    for (cpu, model) in [(Cpu::M68000, "m68000"), (Cpu::M68020, "m68020")] {
        let options = Options { size: true, call_targets: false, ..Options::default() };
        let mut all = start("f", &[5]);
        for name in ["f", "peek", "memset", "memcpy"] {
            all.extend(items_with(&module, name, cpu, options.clone()).expect("compiles"));
        }
        let path = support::unique_path("wide_size_libcall");
        write_executable(&path, &executable(&all).unwrap()).unwrap();
        let code = support::run(&qemu, &["-cpu", model], &path);
        std::fs::remove_file(&path).ok();
        assert_eq!(code, Some(5), "{cpu:?}");
    }
}
