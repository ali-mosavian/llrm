//! x86_16-wat programs against Open Watcom's headers and library, linked and
//! run. Needs the fork's clang (`LLRM_CLANG_M16`), the Open Watcom tree and the
//! DOSBox of the release binaries.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::process::Command;

/// What `source`, built with `flags`, prints under DOS; None without tools.
fn printed(
    name: &str,
    flags: &[&str],
    source: &str,
) -> Option<String> {
    if !tools::needs("x86_16-wat") {
        return None;
    }
    let dir = scratch::dir(&format!("llrm-cc-watlib-{name}"));
    let (c, exe) = (dir.join("p.c"), dir.join("p.exe"));
    std::fs::write(&c, source).unwrap();
    let built = tools::cc("x86_16-wat")
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-o"])
        .arg(&exe)
        .args(flags)
        .arg(&c)
        .output()
        .unwrap();
    assert!(built.status.success(), "{name}: {}", String::from_utf8_lossy(&built.stderr));
    let ran = Command::new("python3")
        .arg("-I")
        .arg(tools::root().join("tools/dosbatch/run_exe.py"))
        .arg("x86-m16")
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
    Some(String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n").trim().to_owned())
}

/// The headers test `_M_IX86` for `__far`: unset, every far parameter was
/// near, `_fmemcpy` got no segment and a program faulted (exception 6) as it
/// started.
#[test]
fn a_far_pointer_reaches_the_library_with_its_segment() {
    let source = r#"#include <stdio.h>
#include <string.h>
int main(void)
{
    static char from[8] = "carried";
    static char __far away[8];
    char back[8] = "";
    _fmemcpy(away, from, 8);
    _fmemcpy(back, away, 8);
    printf("%s\n", back);
    return 0;
}
"#;
    if let Some(text) = printed("far", &["-mabi=watcom"], source) {
        assert_eq!(text, "carried");
    }
}

/// `<i86.h>` stopped at "for use with Intel platforms" and `<malloc.h>` at
/// `__segment`.
#[test]
fn the_librarys_dos_headers_compile_and_their_far_heap_works() {
    let source = r#"#include <stdio.h>
#include <dos.h>
#include <i86.h>
#include <malloc.h>
int main(void)
{
    char near_cell = 0;
    char __far *away = _fmalloc(8);
    printf("%d\n", FP_SEG(away) != FP_SEG((char __far *)&near_cell));
    return 0;
}
"#;
    if let Some(text) = printed("headers", &["-mabi=watcom"], source) {
        assert_eq!(text, "1");
    }
}

/// `floor` reaches the backend as `llvm.floor.f64`; the call made of it was
/// declared near, and a near call of the library's far code crashed.
#[test]
fn a_rounding_function_is_called_far() {
    let source = r#"#include <stdio.h>
#include <math.h>
volatile double nine = 9.0;
int main(void)
{
    printf("%d %d\n", (int)floor(nine / 2), (int)ceil(nine / 2));
    return 0;
}
"#;
    if let Some(text) = printed("rounding", &["-mabi=watcom"], source) {
        assert_eq!(text, "4 5");
    }
}

/// `copysign` of a `double` loads the byte holding the sign as a byte, and the
/// compiler panicked: "an extending load widens".
#[test]
fn copysign_takes_the_sign_of_its_second_argument() {
    let source = r#"#include <stdio.h>
#include <math.h>
volatile double three = 3.0, minus = -0.0;
volatile long double wide = -3.0L, plus = 2.0L;
int main(void)
{
    printf("%d %d %d\n", (int)copysign(three, minus), (int)copysign(-three, three), (int)__builtin_copysignl(wide, plus));
    return 0;
}
"#;
    if let Some(text) = printed("copysign", &["-mabi=watcom"], source) {
        assert_eq!(text, "-3 3 3");
    }
}

/// Watcom keeps DX for the caller of a function that takes nothing in it. A
/// tail call loaded the argument into DX, popped the caller's DX over it and
/// jumped: the callee got garbage and the caller lost DX.
#[test]
fn a_tail_call_neither_loses_its_argument_nor_the_callers_register() {
    let source = r#"#include <stdio.h>
volatile int seen;
__attribute__((noinline)) void two(int a, int b) { seen = a * 10 + b; }
__attribute__((noinline)) void tail(void) { two(1, 2); }
volatile int one = 1;
int main(void)
{
    int w = one, x = one + 1, y = one + 2, z = one + 3, i;
    for (i = 0; i < 3; i++) {
        tail();
        w += x; x += y; y += z; z += w;
    }
    printf("%d %d %d %d %d\n", seen, w, x, y, z);
    return 0;
}
"#;
    if let Some(text) = printed("tail", &["-mabi=watcom"], source) {
        assert_eq!(text, "12 20 26 29 35");
    }
}

/// borland.h erased `cdecl`, so a callback an assembly library calls with its
/// arguments on the stack read them from DX:AX and BX, and wrote through a
/// garbage far pointer.
#[test]
fn a_function_marked_cdecl_takes_its_arguments_from_the_stack() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let dir = scratch::dir("llrm-cc-watlib-cdecl");
    let (c, listing) = (dir.join("p.c"), dir.join("p.s"));
    std::fs::write(
        &c,
        "static void far cdecl cb(unsigned char far *to, unsigned short n) { to[0] = (unsigned char)n; }\n\
         void (far *keep)(unsigned char far *, unsigned short) = cb;\n\
         int _cdecl one(int a) { return a; }\n\
         int __cdecl two(int a) { return a; }\n\
         int _Cdecl three(int a) { return a; }\n",
    )
    .unwrap();
    let built = tools::cc("x86_16-wat")
        .env("LLRM_LLC", tools::llc())
        .args(["-Os", "-mabi=watcom", "-S", "-o"])
        .arg(&listing)
        .arg(&c)
        .output()
        .unwrap();
    assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
    let text = std::fs::read_to_string(&listing).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    for name in ["_cb proc", "_one proc", "_two proc", "_three proc"] {
        assert!(text.contains(name), "{name}: {text}");
    }
    assert!(text.contains("[bp+"), "{text}");
}

/// The scheduler never told `biasPhysReg` which copies are of argument
/// registers: byte tests moved above the entry copies while AX, BX, CX and DX
/// still held the arguments ("greedy allocator could not place every range").
#[test]
fn arguments_leave_their_registers_before_byte_code_needs_them() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let dir = scratch::dir("llrm-cc-watlib-argcopies");
    let c = dir.join("p.c");
    std::fs::write(
        &c,
        r#"typedef struct { long sheet; } Board;
void blit(long from, long to, short sx, short sy, short w, short h, short x, short y);

static void paste(Board __far *b, long to, short sx, short sy, short w, short h, short x, short y)
{
    blit(b->sheet, to, sx, sy, w, h, x, y);
}

static void cell(Board __far *b, long to, short x, short y, unsigned char code, short brown)
{
    short index;
    if (code < 32 && code != 12 && code != 13) code = '?';
    if (brown) code = (unsigned char)(code + 128);
    index = code;
    paste(b, to, (short)(index % 32), (short)(index / 32), 8, 8, x, y);
}

void text(Board __far *b, long to, short x, short y, const char *s, short brown)
{
    short i;
    for (i = 0; s[i]; i++)
        cell(b, to, x, y, s[i], brown);
}

void other(Board __far *b, long to, short y)
{
    cell(b, to, 8, y, 12, 0);
    paste(b, to, 0, 0, 1, 1, 2, 2);
}
"#,
    )
    .unwrap();
    for level in ["-O1", "-O2", "-Os"] {
        let built = tools::cc("x86_16-wat")
            .env("LLRM_LLC", tools::llc())
            .args([level, "-mabi=watcom", "-c", "-o"])
            .arg(dir.join("p.obj"))
            .arg(&c)
            .output()
            .unwrap();
        assert!(built.status.success(), "{level}: {}", String::from_utf8_lossy(&built.stderr));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Clang gives its library builtins C's convention, and llrm's name table
/// lacked `tolower`: it was called by the stack convention, `_tolower`
/// undefined.
#[test]
fn a_builtin_the_name_table_lacks_takes_the_librarys_convention() {
    let source = r#"#include <stdio.h>
#include <ctype.h>
#undef tolower
#undef isalpha
volatile int upper = 'Q', mark = '!';
int main(void)
{
    printf("%c %c %d %d\n", tolower(upper), tolower(mark), isalpha(upper) != 0, isalpha(mark) != 0);
    return 0;
}
"#;
    if let Some(text) = printed("builtin", &[], source) {
        assert_eq!(text, "q ! 1 0");
    }
}
