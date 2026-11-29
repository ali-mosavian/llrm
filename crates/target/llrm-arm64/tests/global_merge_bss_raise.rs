//! At -Os InferAlignment leaves a global's raise for where the padding is
//! free. GlobalMerge laid out `.bss` members as stored data, so a zero byte
//! array read as a word lost its raise inside `_MergedGlobals` (copy_runs:
//! members at `.bss+0x3`), though `.bss` stores no bytes.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

const SOURCE: &str = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
target triple = \"aarch64-unknown-linux-gnu\"\n\
@c = internal global i8 0, align 1\n\
@w = internal global [4 x i8] zeroinitializer, align 1\n\
define i32 @f() #0 {\n\
  %a = load i8, ptr @c\n\
  %x = load i32, ptr @w, align 1\n\
  %b = zext i8 %a to i32\n\
  %s = add i32 %x, %b\n\
  ret i32 %s\n\
}\n\
define void @g(i32 %y, i8 %v) #0 {\n\
  store i32 %y, ptr @w, align 1\n\
  store i8 %v, ptr @c\n\
  ret void\n\
}\n\
attributes #0 = { minsize optsize }\n";

#[test]
fn a_bss_member_read_as_a_word_keeps_its_raise_at_os() {
    let asm = driver::assembly(SOURCE, Platform::Linux, Level::Os).expect("lowers");
    assert!(asm.contains("_MergedGlobals"), "{asm}");
    let load = asm
        .lines()
        .find(|line| line.trim_start().starts_with("ldr w"))
        .unwrap_or_else(|| panic!("no word load:\n{asm}"));
    assert!(load.contains("#4]"), "the word is at offset 4: {load}\n{asm}");
}
