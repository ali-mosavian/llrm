//! A byte stepped in its frame cell leaves the register it went through
//! stale: nothing may read the register afterwards.

use llrm_support::hash::HashMap;
use llrm_z80::compile::text;
use llrm_z80::driver::{Level, Request};

const IR: &str = r#"target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
declare i32 @step(i16, i32)
declare void @report(i32)
define i16 @main() {
  %i = alloca i32, align 1
  %s = alloca i32, align 1
  store i32 5, ptr %s, align 1
  store i32 -1, ptr %i, align 1
  br label %h
h:
  %a = load i32, ptr %i, align 1
  %c = icmp slt i32 %a, 100
  br i1 %c, label %b, label %x
b:
  %v = load i32, ptr %i, align 1
  %t = trunc i32 %v to i16
  %o = load i32, ptr %s, align 1
  %r = call i32 @step(i16 %t, i32 %o)
  store i32 %r, ptr %s, align 1
  %q = load i32, ptr %s, align 1
  call void @report(i32 %q)
  %n = load i32, ptr %i, align 1
  %n1 = add nsw i32 %n, 1
  store i32 %n1, ptr %i, align 1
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

/// The average of two longs by their bits (`expandAVG`): the reload of `a`'s
/// high word before the `and` was dropped, as `de` held it since the one before
/// the `xor`, and that one was folded into the `xor` (`xor a, -4(iy)`) for
/// having one reader. `de` was never loaded, and 32 of the 162 signed
/// averages of `tests/run/c/averages.c` were wrong.
#[test]
fn a_reload_a_later_instruction_relies_on_is_not_folded_away() {
    let ir = r#"target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
define i32 @f(i32 %a, i32 %b) optsize {
  %x = sext i32 %a to i64
  %y = sext i32 %b to i64
  %s = add nsw i64 %y, %x
  %h = lshr i64 %s, 1
  %r = trunc i64 %h to i32
  ret i32 %r
}
"#;
    let asm = text(ir, "f", 0, &Request::new(Level::Os)).expect("compiles");
    // the frame cell each register was last loaded from
    let mut held: HashMap<&str, &str> = HashMap::default();
    let (mut differ, mut common) = (Vec::new(), Vec::new());
    for line in asm.lines().map(str::trim) {
        let Some((name, operands)) = line.split_once(' ') else { continue };
        match (name, operands.split_once(", ")) {
            ("ld", Some((to, from))) if from.ends_with(')') => _ = held.insert(to, from),
            ("ld", Some((to, _))) => _ = held.remove(to),
            ("pop", _) => held.retain(|register, _| !operands.contains(*register)),
            ("xor", Some((_, value))) => differ.extend(cell_of(&held, value)),
            ("and", Some((_, value))) => common.extend(cell_of(&held, value)),
            _ => {}
        }
    }
    assert!(!differ.is_empty(), "no `xor` reads a frame cell:\n{asm}");
    for cell in differ {
        assert!(common.contains(&cell), "the `and` of {cell}'s byte does not read it:\n{asm}");
    }
}

/// The frame cell an operand's byte is from: itself, or the one its register
/// holds.
fn cell_of<'a>(
    held: &HashMap<&str, &'a str>,
    operand: &'a str,
) -> Option<&'a str> {
    if operand.ends_with(')') { Some(operand) } else { held.get(operand).copied() }
}
