//! -Os placed blocks by the pin's chains on m16 and by loop frequency on m32: a
//! sieve's loop body ended in a `jmp` over its inner loop to the exit. Ext-TSP
//! for size with unit weights moves the inner loop out of the way and the loop
//! falls into its exit (EXT-TSP-SIZE; m16 bench -399 B, m32 corpus -617 B).

#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

const M16: &str = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3";
const M32: &str = "e-p:32:32-i8:8-i16:16-i32:32-i64:32-f32:32-f64:32-f80:32-n8:16:32-S32";

const IR: &str = "\
define i32 @primes(ptr %marks, i16 %limit) optsize {\n\
entry:\n  br label %outer\n\
outer:\n  %sum = phi i32 [ 0, %entry ], [ %sum.next, %next ]\n  %count = phi i16 [ 0, %entry ], [ %count.next, %next ]\n  %i = phi i16 [ 2, %entry ], [ %inc, %next ]\n\
  %at = getelementptr inbounds i8, ptr %marks, i16 %i\n  %mark = load i8, ptr %at\n  %clear = icmp eq i8 %mark, 0\n  br i1 %clear, label %prime, label %next\n\
prime:\n  %found = add i16 %count, 1\n  %wide = zext i16 %i to i32\n  %added = add i32 %sum, %wide\n  %small = icmp ult i16 %i, 32\n  %square = mul i16 %i, %i\n\
  %inside = icmp ult i16 %square, %limit\n  %strike = select i1 %small, i1 %inside, i1 false\n  br i1 %strike, label %inner, label %next\n\
inner:\n  %multiple = phi i16 [ %step, %inner ], [ %square, %prime ]\n  %to = getelementptr i8, ptr %marks, i16 %multiple\n  store i8 1, ptr %to\n\
  %step = add i16 %multiple, %i\n  %more = icmp ult i16 %step, %limit\n  br i1 %more, label %inner, label %next\n\
next:\n  %count.next = phi i16 [ %count, %outer ], [ %found, %prime ], [ %found, %inner ]\n  %sum.next = phi i32 [ %sum, %outer ], [ %added, %prime ], [ %added, %inner ]\n\
  %inc = add i16 %i, 1\n  %last = icmp eq i16 %inc, %limit\n  br i1 %last, label %done, label %outer\n\
done:\n  %high = zext i16 %count.next to i32\n  %shifted = shl i32 %high, 16\n  %out = xor i32 %shifted, %sum.next\n  ret i32 %out\n}\n";

/// The unconditional jumps of `primes` at -Os.
fn jumps(
    machine: &str,
    layout: &str,
) -> (usize, String) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let (source, asm) = (dir.join(format!("primes{machine}.ll")), dir.join(format!("primes{machine}.s")));
    std::fs::write(&source, format!("target datalayout = \"{layout}\"\n{IR}")).unwrap();
    let out = Command::new(tools::llc())
        .args([machine, "-march=i486", "-Os", "-S", "-o"])
        .arg(&asm)
        .arg(&source)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    (text.lines().filter(|line| line.trim().starts_with("jmp ")).count(), text)
}

#[test]
fn a_loop_falls_into_its_exit_at_m16_os() {
    let (count, text) = jumps("-m16", M16);
    assert_eq!(count, 1, "only the inner loop jumps back:\n{text}");
}

#[test]
fn a_loop_falls_into_its_exit_at_m32_os() {
    let (count, text) = jumps("-m32", M32);
    assert_eq!(count, 1, "only the inner loop jumps back:\n{text}");
}
