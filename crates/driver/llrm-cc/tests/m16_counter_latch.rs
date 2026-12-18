//! A word counter compared before its unit step at m16 -O2 was stepped into a
//! copy: `lea ax,[si+1]; cmp si,[bp-2]; mov si,ax` (the step stayed `mov` and
//! `inc`, whose flags kept the compare from going first), one copy a trip in
//! recgcd's loop. The pin: `cmp; lea si,[si+1]; jne`.

#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

const IR: &str = "target datalayout = \"e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3\"\n\
define i32 @gcds(i16 %n) {\n\
entry:\n  %skip = icmp slt i16 %n, 1\n  br i1 %skip, label %end, label %body\n\
body:\n  %i = phi i16 [ %inc, %latch ], [ 1, %entry ]\n  %total = phi i32 [ %sum, %latch ], [ 0, %entry ]\n\
  %a = mul nuw nsw i16 %i, 7\n  %b = add nuw nsw i16 %a, 3\n  %c = mul nuw nsw i16 %i, 5\n  %d = add nuw nsw i16 %c, 2\n  br label %gcd\n\
gcd:\n  %y = phi i16 [ %r, %gcd ], [ %d, %body ]\n  %x = phi i16 [ %y, %gcd ], [ %b, %body ]\n  %r = srem i16 %x, %y\n  %z = icmp eq i16 %r, 0\n  br i1 %z, label %latch, label %gcd\n\
latch:\n  %w = sext i16 %y to i32\n  %sum = add nsw i32 %total, %w\n  %inc = add nuw i16 %i, 1\n  %last = icmp eq i16 %i, %n\n  br i1 %last, label %end, label %body\n\
end:\n  %out = phi i32 [ 0, %entry ], [ %sum, %latch ]\n  ret i32 %out\n}\n";

#[test]
fn a_counter_compared_before_its_step_is_not_copied_at_m16_o2() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let source = dir.join("latch.ll");
    let asm = dir.join("latch.s");
    std::fs::write(&source, IR).unwrap();
    let out =
        Command::new(tools::llc()).args(["-march=i386", "-O2", "-S", "-o"]).arg(&asm).arg(&source).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    // The outer loop's back branch: the last conditional jump to the body.
    let body = lines.iter().position(|line| line.ends_with(':') && line.starts_with('L')).expect("a block");
    let back = lines.iter().rposition(|line| line.starts_with('j') && !line.starts_with("jmp")).expect("a back branch");
    let latch =
        &lines[lines[body..back].iter().rposition(|line| line.ends_with(':')).map_or(body, |at| body + at)..=back];
    let copy = latch.iter().find(|line| {
        line.strip_prefix("mov ")
            .and_then(|operands| operands.split_once(", "))
            .is_some_and(|(to, from)| [to, from].iter().all(|reg| ["ax", "bx", "cx", "dx", "si", "di"].contains(reg)))
    });
    assert!(copy.is_none(), "the latch copies the counter ({copy:?}):\n{}", latch.join("\n"));
}
