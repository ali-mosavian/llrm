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
