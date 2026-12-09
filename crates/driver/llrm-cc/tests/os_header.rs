//! `#include "llrm_os.h"` was "file not found" on every row whose OS layer is
//! POSIX's, so bench_io.c, os_console.c and os_exit.c compiled only for DOS.

#[path = "common/scratch.rs"]
mod scratch;

use std::process::Command;

/// A program naming the OS layer compiles for `row` with no `-I`. The extra
/// arguments stand in for what this machine lacks.
fn finds_the_os_header(
    row: &str,
    extra: &[&str],
) {
    let source = scratch::dir("llrm-cc-os-header").join("os.c");
    std::fs::write(
        &source,
        "#include \"llrm_os.h\"\nvoid stop(void) { llrm_os_exit((unsigned char)llrm_os_close(1)); }\n",
    )
    .expect("a source");
    let done = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .args(["-target", row, "-fsyntax-only"])
        .args(extra)
        .arg(&source)
        .output()
        .expect("llrm-cc");
    assert!(done.status.success(), "{row}: {}", String::from_utf8_lossy(&done.stderr));
}

macro_rules! rows {
    ($($test:ident: $row:literal $($extra:literal)*,)*) => {
        $(
            #[test]
            fn $test() {
                finds_the_os_header($row, &[$($extra),*]);
            }
        )*
    };
}

rows! {
    x86_64_linux: "x86_64-linux",
    x86_32_linux: "x86_32-linux",
    arm64_linux: "arm64-linux",
    arm64_glibc: "arm64-glibc",
    // No macOS SDK here: the compiler's own stddef.h and stdint.h.
    arm64_macos: "arm64-macos" "-ffreestanding",
    m68k_68000: "m68k-68000",
    m68k_68010: "m68k-68010",
    m68k_68020: "m68k-68020",
    m68k_68030: "m68k-68030",
    m68k_68040: "m68k-68040",
    m68k_68060: "m68k-68060",
    wasm32: "wasm32",
}

/// A dist whose checkout is gone writes the embedded headers: the POSIX one is
/// a link in toolchain/clang, and its text must be embedded, not the link.
#[test]
fn the_posix_header_is_embedded() {
    let written = llrm_cc::TOOLCHAIN_FILES.iter().find(|(name, _)| *name == "os/posix/llrm_os.h").expect("embedded");
    assert_eq!(written.1, include_bytes!("../../../../runtime/shared/posix/llrm_os.h"));
}
