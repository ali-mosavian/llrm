//! A byte stepped in its frame cell leaves the register it went through
//! stale: nothing may read the register afterwards.

use llrm_z80::compile::text;
use llrm_z80::driver::{Level, Request};

const IR: &str = r#"target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
declare i32 @step(i16, i32)
declare void @report(i32)
define i16 @main() {
  %i = alloca i32, align 2
  %s = alloca i32, align 2
  store i32 5, ptr %s, align 2
  store i32 -1, ptr %i, align 2
  br label %h
h:
  %a = load i32, ptr %i, align 2
  %c = icmp slt i32 %a, 100
  br i1 %c, label %b, label %x
b:
  %v = load i32, ptr %i, align 2
  %t = trunc i32 %v to i16
  %o = load i32, ptr %s, align 2
  %r = call i32 @step(i16 %t, i32 %o)
  store i32 %r, ptr %s, align 2
  %q = load i32, ptr %s, align 2
  call void @report(i32 %q)
  %n = load i32, ptr %i, align 2
  %n1 = add nsw i32 %n, 1
  store i32 %n1, ptr %i, align 2
  br label %h
x:
  ret i16 0
}
"#;

/// A counter narrowed to a byte in a frame cell was stepped with `inc -1(ix)`
/// and then compared through `a`, which still held the old count: `xor a,
/// #128; cp a, #227` ran on a stale byte and switch_table_in_code printed the
/// wrong value at -O2.
#[test]
fn a_byte_stepped_in_its_cell_is_not_read_from_the_register() {
    let asm = text(IR, "main", 0, &Request::new(Level::O2)).expect("compiles");
    let lines: Vec<&str> = asm.lines().map(str::trim).collect();
    for (at, line) in lines.iter().enumerate() {
        if !(line.starts_with("inc ") || line.starts_with("dec ")) || !line.ends_with("(ix)") {
            continue;
        }
        for next in &lines[at + 1..] {
            if next.ends_with(':') || next.starts_with('j') || next.starts_with("call") || next.starts_with("ld a,") {
                break;
            }
            let reads_a = next.split_once(' ').is_some_and(|(_, args)| args.split(", ").any(|arg| arg == "a"));
            assert!(!reads_a, "`{next}` reads a after `{line}` left it stale:\n{asm}");
        }
    }
}
