//! A segment register already holding a constant is not loaded with it again.

use std::process::Command;

const IR: &str = "target datalayout = \"e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3\"\n\
target triple = \"i386-unknown-unknown-code16\"\n\
define i32 @both(i16 %c) addrspace(1) {\n\
entry:\n\
  br label %fill\n\
fill:\n\
  %o = phi i16 [ 0, %entry ], [ %o1, %fill ]\n\
  %m = and i16 %o, 15\n\
  %v = add i16 %m, %c\n\
  %b = trunc i16 %v to i8\n\
  %p = getelementptr inbounds i8, ptr addrspace(1) inttoptr (i32 -1207959552 to ptr addrspace(1)), i16 %o\n\
  store i8 %b, ptr addrspace(1) %p\n\
  %o1 = add nuw nsw i16 %o, 1\n\
  %d = icmp eq i16 %o1, 4000\n\
  br i1 %d, label %sum, label %fill\n\
sum:\n\
  %q = phi i16 [ 0, %fill ], [ %q1, %sum ]\n\
  %s = phi i32 [ 0, %fill ], [ %s1, %sum ]\n\
  %r = getelementptr inbounds i8, ptr addrspace(1) inttoptr (i32 -1207959552 to ptr addrspace(1)), i16 %q\n\
  %x = load i8, ptr addrspace(1) %r\n\
  %z = zext i8 %x to i32\n\
  %s1 = add i32 %s, %z\n\
  %q1 = add nuw nsw i16 %q, 1\n\
  %e = icmp eq i16 %q1, 4000\n\
  br i1 %e, label %out, label %sum\n\
out:\n\
  ret i32 %s1\n\
}\n\
";

/// The assembly of `ir` at `level`.
fn compiled(
    ir: &str,
    level: &str,
) -> String {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("a.ll"), ir).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_llrm-llc"))
        .current_dir(scratch.path())
        .args([level, "-mabi=cdecl", "--isel=dag", "-S", "-o", "-", "a.ll"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Two loops through one far constant pointer (bench textfill: the video
/// segment): ES was set again before the second loop, `pushw -18432; pop es`,
/// 4 B a call, because the late cleanup took only symbolic segment constants.
#[test]
fn test_a_numeric_segment_constant_is_loaded_once() {
    for level in ["-Os", "-O2"] {
        let asm = compiled(IR, level);
        assert_eq!(asm.matches("pop es").count(), 1, "{level}: {asm}");
    }
}

/// A call between the loops may change ES: the second loop loads it again.
#[test]
fn test_a_segment_constant_is_loaded_again_after_a_call() {
    let ir = IR
        .replace("define i32 @both", "declare void @g() addrspace(1)\ndefine i32 @both")
        .replace(
            "label %sum, label %fill",
            "label %mid, label %fill\nmid:\n  call addrspace(1) void @g()\n  br label %sum",
        )
        .replace("[ 0, %fill ]", "[ 0, %mid ]");
    for level in ["-Os", "-O2"] {
        let asm = compiled(&ir, level);
        assert_eq!(asm.matches("pop es").count(), 2, "{level}: {asm}");
    }
}

/// A store through another far pointer between the loops sets ES to that
/// pointer's segment: the video segment is loaded into ES again after it.
#[test]
fn test_a_segment_constant_is_loaded_again_after_a_far_store() {
    let ir = IR
        .replace("@both(i16 %c)", "@both(i16 %c, ptr addrspace(1) %other)")
        .replace(
            "label %sum, label %fill",
            "label %mid, label %fill\nmid:\n  store i8 1, ptr addrspace(1) %other\n  br label %sum",
        )
        .replace("[ 0, %fill ]", "[ 0, %mid ]");
    for level in ["-Os", "-O2"] {
        let asm = compiled(&ir, level);
        let store = asm.find("mov byte ptr es:[bx], 1").unwrap_or_else(|| panic!("{level}: {asm}"));
        assert!(asm[store..].contains("pop es"), "{level}: {asm}");
    }
}
