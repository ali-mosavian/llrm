//! A `memmove` call ending the function, with the caller's own parameters as
//! its arguments, is a sibling call (the pin's `bra memmove`). `mem_libcall`
//! took the tail candidate before the target's `lower_tail_call` could, so QB
//! block.c's `copy_rt` was `move.l x3 ; jsr memmove ; lea ; rts` (24 B
//! against 4).

use llrm_m68k::driver::{Level, assembly, cpu_of};

const IR: &str = r#"
target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-f80:32-n8:16:32-a:0:16-S16"
declare void @llvm.memmove.p0.p0.i32(ptr, ptr, i32, i1 immarg)

define void @copy_rt(ptr %d, ptr %s, i32 %n) {
  tail call void @llvm.memmove.p0.p0.i32(ptr %d, ptr %s, i32 %n, i1 false)
  ret void
}

define ptr @copy_ret(ptr %d, ptr %s, i32 %n) {
  tail call void @llvm.memmove.p0.p0.i32(ptr %d, ptr %s, i32 %n, i1 false)
  ret ptr %d
}

define ptr @copy_past(ptr %d, ptr %s, i32 %n) {
  tail call void @llvm.memmove.p0.p0.i32(ptr %d, ptr %s, i32 %n, i1 false)
  %end = getelementptr i8, ptr %d, i32 %n
  ret ptr %end
}
"#;

/// The instructions of `name`, trimmed.
fn body(
    text: &str,
    name: &str,
) -> Vec<String> {
    text.lines()
        .skip_while(|line| line.trim() != format!("{name}:"))
        .skip(1)
        .take_while(|line| !line.trim().ends_with(':') || line.trim().starts_with('.'))
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|line| !line.is_empty() && !line.starts_with('.'))
        .collect()
}

#[test]
fn a_memmove_ending_the_function_is_a_branch_not_a_call() {
    for cpu in ["68000", "68020"] {
        for level in [Level::O1, Level::O2, Level::O3] {
            let text = assembly(IR, cpu_of(cpu).unwrap(), level).unwrap_or_else(|why| panic!("{cpu}: {why}"));
            for name in ["copy_rt", "copy_ret"] {
                let lines = body(&text, name);
                assert!(
                    lines.iter().any(|one| one.starts_with("bra memmove") || one.starts_with("jra memmove"))
                        && !lines.iter().any(|one| one.starts_with("jsr") || one.starts_with("bsr")),
                    "{cpu} {name}: memmove is not a tail jump:\n{}",
                    lines.join("\n")
                );
            }
        }
    }
}

/// The `ret` returns something else than the destination: not a tail call.
#[test]
fn a_memmove_whose_return_is_not_the_destination_stays_a_call() {
    let text = assembly(IR, cpu_of("68000").unwrap(), Level::O2).unwrap();
    let lines = body(&text, "copy_past");
    assert!(lines.iter().any(|one| one.starts_with("jsr")), "{}", lines.join("\n"));
}
