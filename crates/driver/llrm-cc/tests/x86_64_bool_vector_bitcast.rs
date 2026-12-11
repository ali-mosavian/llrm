//! x86-64: an `i16` cast to `<16 x i1>`, xored and cast back was refused
//! (`Unsupported BitCast promote operand`); then, once it compiled, the two
//! casts did not cancel and 16 lanes went through the stack. The pin emits one
//! `xor`. A `<16 x i1>` read as an integer is a `pmovmskb`, one made of an
//! integer is a broadcast and a `pcmpeqb`; both went lane by lane through the
//! stack.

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

const HEADER: &str =
    "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
target triple = \"x86_64-unknown-linux-gnu\"
";

fn compile(
    tag: &str,
    body: &str,
    level: &str,
) -> String {
    let dir = scratch::dir(tag);
    let (source, asm) = (dir.join("f.ll"), dir.join("f.s"));
    std::fs::write(&source, format!("{HEADER}{body}")).unwrap();
    let run = Command::new(tools::llc()).args([level, "-m64", "-S", "-o"]).arg(&asm).arg(&source).output().unwrap();
    assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(&asm).unwrap()
}

#[test]
fn a_boolean_vector_read_as_an_integer_is_a_pmovmskb() {
    let body = "define i16 @f(<16 x i8> %a) {
  %v = trunc <16 x i8> %a to <16 x i1>
  %r = bitcast <16 x i1> %v to i16
  ret i16 %r
}
";
    for level in ["-O1", "-O2"] {
        let text = compile("bool-vector-movmsk", body, level);
        assert!(text.contains("pmovmskb"), "{level}:\n{text}");
        assert!(!text.contains("rsp"), "{level}: the lanes went through the stack:\n{text}");
    }
}

#[test]
fn a_boolean_vector_made_of_an_integer_is_a_broadcast_and_compare() {
    let body = "define <16 x i8> @f(i16 %a) {
  %v = bitcast i16 %a to <16 x i1>
  %r = zext <16 x i1> %v to <16 x i8>
  ret <16 x i8> %r
}
";
    for level in ["-O1", "-O2"] {
        let text = compile("bool-vector-widen", body, level);
        assert!(text.contains("pcmpeqb"), "{level}:\n{text}");
        assert!(!text.contains("rsp"), "{level}: the lanes went through the stack:\n{text}");
    }
}
