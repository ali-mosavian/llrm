//! x86-64: an `i16` cast to `<16 x i1>`, xored and cast back was refused
//! (`Unsupported BitCast promote operand`); then, once it compiled, the two
//! casts did not cancel and 16 lanes went through the stack. The pin emits one
//! `xor`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::process::Command;

const IR: &str =
    "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
target triple = \"x86_64-unknown-linux-gnu\"
define i16 @f(i16 %a, i16 %b) {
  %va = bitcast i16 %a to <16 x i1>
  %vb = bitcast i16 %b to <16 x i1>
  %x = xor <16 x i1> %va, %vb
  %r = bitcast <16 x i1> %x to i16
  ret i16 %r
}
";

#[test]
fn a_boolean_vector_xor_between_two_casts_is_one_integer_xor() {
    let dir = scratch::dir("bool-vector-bitcast");
    let (source, asm) = (dir.join("f.ll"), dir.join("f.s"));
    std::fs::write(&source, IR).unwrap();
    for level in ["-O1", "-O2"] {
        let run = Command::new(tools::llc()).args([level, "-m64", "-S", "-o"]).arg(&asm).arg(&source).output().unwrap();
        assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
        let text = std::fs::read_to_string(&asm).unwrap();
        assert!(!text.contains("rsp"), "{level}: the lanes went through the stack:\n{text}");
        assert_eq!(text.matches("xor ").count(), 1, "{level}:\n{text}");
    }
}
