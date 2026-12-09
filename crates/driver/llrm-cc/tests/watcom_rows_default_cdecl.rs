//! The Open Watcom rows default to cdecl; Open Watcom's library, `main` and
//! what the source marks `__watcall` take its register convention. Needs the
//! fork's clang (`LLRM_CLANG_M16`), the Open Watcom tree and the DOSBox of the
//! release binaries.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::process::Command;

const PROGRAM: &str = r#"#include <stdio.h>
#include <stdlib.h>
#include <conio.h>
int __watcall twice(int a) { return a + a; }
int __cdecl half(int a) { return a / 2; }
__attribute__((noinline)) int add3(int a, int b, int c) { return a + b + c; }
void say(void) { cprintf("%d", 1); }
int main(void)
{
    printf("%d %d %d\n", add3(1, 2, 3), twice(atoi("21")), half(atoi("10")));
    return 0;
}
"#;

fn built(
    row: &str,
    machine: &str,
    flags: &[&str],
) -> Option<(String, String)> {
    built_from(PROGRAM, row, machine, flags)
}

/// The listing of `source` for `row`, and what it prints where it is linked and
/// run; None without tools.
fn built_from(
    source: &str,
    row: &str,
    machine: &str,
    flags: &[&str],
) -> Option<(String, String)> {
    if !tools::needs(row) {
        return None;
    }
    // The tests run in parallel: a directory per program, row and ABI.
    let dir = scratch::dir(&format!("llrm-cc-cdecl-{row}-{}-{}", flags.len(), source.len()));
    let (c, listing, exe) = (dir.join("p.c"), dir.join("p.s"), dir.join("p.exe"));
    std::fs::write(&c, source).unwrap();
    for (stop, out) in [(vec!["-S"], &listing), (vec![], &exe)] {
        let done = tools::cc(row)
            .env("LLRM_LLC", tools::llc())
            .args(["-O2", "-o"])
            .arg(out)
            .args(stop)
            .args(flags)
            .arg(&c)
            .output()
            .unwrap();
        assert!(done.status.success(), "{row} {flags:?}: {}", String::from_utf8_lossy(&done.stderr));
    }
    let text = std::fs::read_to_string(&listing).unwrap();
    let ran = Command::new("python3")
        .arg("-I")
        .arg(tools::root().join("tools/dosbatch/run_exe.py"))
        .arg(machine)
        .arg(&exe)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    if String::from_utf8_lossy(&ran.stderr).contains("stale binaries") {
        tools::fault(
            "the release binaries tools/dosbatch/run_exe.py reads are older than their sources",
            "cargo build --release --workspace --bins",
        );
    }
    Some((text, String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n").trim().to_owned()))
}

/// Unmarked functions were `_add3@3` (regparm3) on x86_16-wat and `add3_` on
/// x86_32-wat, and `__watcall` meant nothing.
#[test]
fn an_unmarked_function_is_cdecl_and_the_library_is_watcalls() {
    for (row, machine) in [("x86_16-wat", "x86-m16"), ("x86_32-wat", "x86-m32")] {
        let Some((text, printed)) = built(row, machine, &[]) else { continue };
        for name in ["_add3 proc", "_half proc", "twice_ proc", "main_ proc", "atoi_", "printf_", "cprintf_"] {
            assert!(text.contains(name), "{row}: no {name}\n{text}");
        }
        assert!(!text.contains("@3"), "{row}:\n{text}");
        assert_eq!(printed, "6 42 5", "{row}");
    }
}

/// `-mabi=watcom` alone: unmarked functions are `__watcall`, `__cdecl` stays.
#[test]
fn mabi_watcom_moves_the_unmarked_ones_and_leaves_cdecl() {
    for (row, machine) in [("x86_16-wat", "x86-m16"), ("x86_32-wat", "x86-m32")] {
        let Some((text, printed)) = built(row, machine, &["-mabi=watcom"]) else { continue };
        for name in ["add3_ proc", "_half proc", "twice_ proc", "main_ proc"] {
            assert!(text.contains(name), "{row}: no {name}\n{text}");
        }
        assert_eq!(printed, "6 42 5", "{row}");
    }
}

/// `wat_link.py` builds floatm.c (`sqrtf`, `floorf`) with the row's default:
/// they are the library's, so `__watcall` whatever the program's `-mabi=`.
/// Unmarked, the link failed with `floorf_` undefined under a cdecl default.
#[test]
fn the_float_support_links_with_a_program_of_either_abi() {
    let source = r#"#include <stdio.h>
#include <math.h>
volatile float v = 6.25f;
int main(void)
{
    printf("%d %d %d\n", (int)sqrtf(v), (int)floorf(v), (int)ceilf(v));
    return 0;
}
"#;
    for (row, machine) in [("x86_16-wat", "x86-m16"), ("x86_32-wat", "x86-m32")] {
        for flags in [&[][..], &["-mabi=watcom"][..]] {
            let Some((_, printed)) = built_from(source, row, machine, flags) else { continue };
            assert_eq!(printed, "2 6 7", "{row} {flags:?}");
        }
    }
}

/// A function nothing outside the module reaches takes registers under the
/// cdecl default, and pops what is left on the stack; one that is exported or
/// whose address escapes stays cdecl. Without it every static helper passed its
/// arguments on the stack.
#[test]
fn a_private_function_takes_registers_and_a_reachable_one_stays_cdecl() {
    let source = r#"#include <stdio.h>
#define OWN static __attribute__((noinline))
volatile int v = 1;
OWN int three(int a, int b, int c) { return a * 100 + b * 10 + c; }
OWN long five(int a, int b, int c, int d, int e) { return three(a, b, c) * 100L + d * 10 + e; }
OWN int held(int a) { return a + v; }
int (*volatile through)(int) = held;
__attribute__((noinline)) int shown(int a) { return a + v; }
int main(void)
{
    printf("%ld %ld %d %d\n", five(v, v + 1, v + 2, v + 3, v + 4), five(v + 4, v + 3, v + 2, v + 1, v), through(v), shown(v + 6));
    return 0;
}
"#;
    let Some((text, printed)) = built_from(source, "x86_16-wat", "x86-m16", &[]) else { return };
    let body = |name: &str| {
        let start = text.lines().position(|line| line.contains(name) && line.contains(" proc")).expect(name);
        let lines: Vec<&str> = text.lines().skip(start).take_while(|line| !line.ends_with(" endp")).collect();
        lines.join("\n")
    };
    assert!(!body("three").contains("[bp+"), "three reads the stack\n{}", body("three"));
    assert!(body("five").contains("ret 4"), "five keeps its two stack words for the caller\n{}", body("five"));
    for name in ["_held", "_shown"] {
        assert!(body(name).contains("[bp+"), "{name} is not cdecl\n{}", body(name));
    }
    assert_eq!(printed, "12345 54321 2 8");
}

/// Open Watcom's library calls a comparator by `__watcall`. Under the cdecl
/// default an unmarked one compiled (m32 without a word) and `qsort` returned
/// the array unsorted, `41523`. It is refused, as Watcom refuses it; marked, or
/// under `-mabi=watcom`, it sorts.
#[test]
fn a_callback_in_another_convention_is_refused_not_called_wrongly() {
    let program = |marker: &str| {
        format!(
            r#"#include <stdio.h>
#include <stdlib.h>
static int {marker} up(const void *a, const void *b) {{ return *(const int *)a - *(const int *)b; }}
int main(void)
{{
    static int v[5] = {{ 4, 1, 5, 2, 3 }};
    qsort(v, 5, sizeof *v, up);
    printf("%d%d%d%d%d\n", v[0], v[1], v[2], v[3], v[4]);
    return 0;
}}
"#
        )
    };
    for (row, machine) in [("x86_16-wat", "x86-m16"), ("x86_32-wat", "x86-m32")] {
        if !tools::needs(row) {
            continue;
        }
        let dir = scratch::dir(&format!("llrm-cc-callback-{row}"));
        let c = dir.join("p.c");
        std::fs::write(&c, program("")).unwrap();
        let refused = tools::cc(row)
            .env("LLRM_LLC", tools::llc())
            .args(["-O2", "-c", "-o"])
            .arg(dir.join("p.obj"))
            .arg(&c)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&refused.stderr);
        assert!(!refused.status.success() && said.contains("incompatible function pointer types"), "{row}: {said}");
        let _ = std::fs::remove_dir_all(&dir);
        for (marker, flags) in [("__watcall", &[][..]), ("", &["-mabi=watcom"][..])] {
            let Some((_, printed)) = built_from(&program(marker), row, machine, flags) else { continue };
            assert_eq!(printed, "12345", "{row} {marker} {flags:?}");
        }
    }
}

/// A library function called with a far pointer (truncated, as Watcom does)
/// went to `_strcpy`: clang declares the builtin again for the pointer's
/// address space and dropped the header's `__watcall`, so the program did not
/// link.
#[test]
fn a_library_call_given_a_far_pointer_keeps_its_convention() {
    let source = r#"#include <stdio.h>
#include <string.h>
struct host { char next[32]; };
struct host here;
struct host far *volatile there = &here;
const char *volatile map = "start";
int main(void)
{
    struct host far *h = there;
    strcpy(h->next, map);
    strcat(h->next, map);
    printf("%s %d\n", here.next, (int)strlen(h->next));
    return 0;
}
"#;
    let Some((text, printed)) = built_from(source, "x86_16-wat", "x86-m16", &[]) else { return };
    assert!(text.contains("strcpy_") && !text.contains("_strcpy:"), "{text}");
    assert_eq!(printed, "startstart 10");
}

/// The Open Watcom 2.0 release writes `typedef char *__va_list[1]`, the pinned
/// tree `char *__va_list`; watcom.h typedef'd its own over both ("typedef
/// redefinition with different types", the first line of any program that
/// included <stdio.h> and <stdarg.h>). The headers' type stands and va_start,
/// va_arg and va_end take the pointer it holds.
#[test]
fn va_list_is_the_headers_own_pointer_or_array() {
    let body = r#"static int sum(int n, va_list ap)
{
    int total = 0;
    while (n--) total += va_arg(ap, int);
    return total;
}
int f(int n, ...)
{
    va_list ap;
    int total;
    va_start(ap, n);
    total = sum(n, ap);
    va_end(ap);
    return total;
}
int main(void)
{
    printf("%d\n", f(3, 100, 20, 3));
    return 0;
}
"#;
    // As the release spells it, before any header does.
    let array = format!(
        "#define ___VA_LIST_DEFINED\ntypedef char *__va_list[1];\n#include <stdarg.h>\n#include <stdio.h>\n{body}"
    );
    let pointer = format!("#include <stdarg.h>\n#include <stdio.h>\n{body}");
    for (row, machine) in [("x86_16-wat", "x86-m16"), ("x86_32-wat", "x86-m32")] {
        for (name, source) in [("array", &array), ("pointer", &pointer)] {
            let Some((_, printed)) = built_from(source, row, machine, &[]) else { continue };
            assert_eq!(printed, "123", "{row} {name}");
        }
    }
}
