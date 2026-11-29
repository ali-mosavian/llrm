//! The m68k rows laid glibc's structs out as the pin's clang does, not as the
//! platform's gcc and libc do: `long long` and `double` members at 8 for 2, and
//! 32-bit `time_t` for gcc's predefined 64. `stat` filled a 108-byte struct
//! the program read as 88 bytes, so QB's editor saw a file's time as garbage
//! (editor_saves_each_changed_module). The numbers are m68k-linux-gnu-gcc 15's
//! (Debian glibc). Needs the patched clang (`LLRM_CLANG_M68K`,
//! toolchain/clangbuild.sh m68k) and the m68k glibc headers.

#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

const SOURCE: &str = "#include <stddef.h>
#include <sys/stat.h>
#include <time.h>
#include <dirent.h>
#include <pthread.h>
#include <semaphore.h>
struct ll { char c; long long v; };
struct dd { char c; double v; };
struct idc { int i; double d; char c; };
struct ff { char c; float v; };
struct a4 { char c; int __attribute__((aligned(4))) v; };
struct as4 { char c; _Alignas(4) short v; };
struct nest { char c; struct a4 in; };
struct bare { char c; int __attribute__((aligned)) v; };
double g;
_Static_assert(offsetof(struct ll, v) == 2 && sizeof(struct ll) == 10, \"long long member\");
_Static_assert(offsetof(struct dd, v) == 2 && sizeof(struct dd) == 10, \"double member\");
_Static_assert(sizeof(struct idc) == 14 && _Alignof(struct idc) == 2 && offsetof(struct idc, c) == 12, \"int, double, char\");
_Static_assert(sizeof(struct ff) == 6 && offsetof(struct ff, v) == 2 && _Alignof(_Complex float) == 2, \"float member\");
_Static_assert(offsetof(struct a4, v) == 4 && sizeof(struct a4) == 8, \"aligned(4) member\");
_Static_assert(offsetof(struct as4, v) == 4 && sizeof(struct as4) == 8, \"_Alignas(4) member\");
_Static_assert(offsetof(struct nest, in) == 4 && sizeof(struct nest) == 12, \"nested aligned struct\");
_Static_assert(offsetof(struct bare, v) == 2, \"aligned without a value\");
_Static_assert(__alignof__(double) == 2 && __alignof__(g) == 2 && __BIGGEST_ALIGNMENT__ == 2, \"global double\");
_Static_assert(sizeof(time_t) == 8 && sizeof(off_t) == 8, \"64-bit time and offsets\");
_Static_assert(sizeof(struct timespec) == 16 && offsetof(struct timespec, tv_nsec) == 12, \"timespec\");
_Static_assert(sizeof(struct stat) == 108, \"stat\");
_Static_assert(offsetof(struct stat, st_ino) == 8 && offsetof(struct stat, st_size) == 40, \"stat ino and size\");
_Static_assert(offsetof(struct stat, st_mtim) == 76, \"stat mtime\");
_Static_assert(sizeof(struct dirent) == 276 && offsetof(struct dirent, d_name) == 19, \"dirent\");
_Static_assert(sizeof(pthread_mutex_t) == 24 && _Alignof(pthread_mutex_t) == 4, \"mutex\");
_Static_assert(sizeof(sem_t) == 16 && _Alignof(sem_t) == 4, \"sem_t\");
int x;
";

#[test]
fn glibc_structs_are_laid_out_as_m68k_gcc_lays_them() {
    let Some(m68k) = tools::require("LLRM_CLANG_M68K") else { return };
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("m68kgcclayout-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("f.c"), SOURCE).unwrap();
    for cpu in ["68000", "68020"] {
        let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
            .env("LLRM_CC_TARGET", format!("m68k-{cpu}"))
            .env("LLRM_CLANG_M68K", &m68k)
            .args(["-O0", "-w", "-S", "-o"])
            .arg(dir.join("f.s"))
            .arg(dir.join("f.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "m68k-{cpu}: {}", String::from_utf8_lossy(&run.stderr));
    }
}

/// Without the patched clang llrm-cc fell back to the pin's and compiled
/// m68k with 8-byte `double` members: a silent miscompile of every struct
/// glibc shares. It refuses, naming the variable and the build.
#[test]
fn without_the_patched_clang_m68k_refuses_naming_it() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("m68knoclang-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("f.c"), "int x;\n").unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "m68k-68020")
        .env_remove("LLRM_CLANG_M68K")
        .args(["-O0", "-S", "-o"])
        .arg(dir.join("f.s"))
        .arg(dir.join("f.c"))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&run.stderr);
    assert!(!run.status.success(), "compiled without the patched clang");
    assert!(said.contains("LLRM_CLANG_M68K") && said.contains("toolchain/clangbuild.sh"), "{said}");
}
