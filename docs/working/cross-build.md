# Cross builds

Build `llrm-cc` and the `llrm-*` drivers for Linux, macOS and Windows on a Linux host.

```
tools/xbuild.sh <target>     # output: target/<target>/release/
```

Fast check (no linking, about 30 s): `tools/xbuild.sh --check x86_64-pc-windows-gnu`. It catches Unix-only code (`libc`, `std::os::unix`) in `llrm-support` and `llrm-m68k`.

## Prerequisites

- rustup target for the triple: `rustup target add <target>`
- `zig` (or `pip install ziglang`) and `cargo install --locked cargo-zigbuild`: Linux, macOS, Windows-gnu targets
- `cargo install --locked cargo-xwin`: `*-pc-windows-msvc`

## Targets

| Target | Tool | Notes |
|---|---|---|
| `x86_64-unknown-linux-gnu` | cargo | native |
| `aarch64-unknown-linux-gnu`, `*-linux-musl` | zigbuild | zig links its own libc |
| `x86_64-apple-darwin`, `aarch64-apple-darwin` | zigbuild | zig supplies the libSystem stubs; no Apple SDK needed while no crate links a framework |
| `universal2-apple-darwin` | zigbuild, `tools/fatmerge.py` | builds both single-arch targets, then merges by file name; needs both rustup targets; builds twice |
| `x86_64-pc-windows-gnu` | zigbuild | zig's bundled mingw |
| `x86_64-pc-windows-msvc` | xwin | downloads the Microsoft CRT and SDK on first use; accepting that licence is the user's |

## Notes

- The script passes `--no-default-features`: the default `toolchain` feature has `build.rs` clone and build jwasm, jwlink and DOSBox-X for the build host, and needs a Unix host.
- Apple's SDK is licensed for Apple hardware use only. Do not download or commit it. If a crate ever needs one, supply it from your own Mac outside the repository.
- Builds are `-j1` under `nice 19`.

## Release archive

One `llrm-<target>-<sha>.tar.gz` per target:

```
bin/    the llrm binaries, llrm-clang, llrm-clang-m16, llrm-clang-m68k
lib/clang/<version>/include/    clang's resource headers
```

`llrm-cc` runs the first of: the target's own clang variable, `LLRM_PIN_CLANG`, `llrm-clang` in its own directory, then the tree `toolchain/clangbuild.sh` builds under the cache directory. A row with its own clang variable (m16, m68k) uses `llrm-clang-m16` or `llrm-clang-m68k` there instead. z80 and 6502 use the plain pin; wasm has no fork in the archive. The clang is the pinned one, cross-built with zig (host table generators first, `-sectcreate` and `-lrt` dropped from the link). The Open Watcom tree is not in the archive: the DOS and `x86_*-wat` rows need it, and `tools/ow-fetch.sh` makes it under `$XDG_CACHE_HOME/llrm` (else `~/.cache/llrm`). The macOS clang was built but never run: it needs a first run on a Mac, including the pin check (`llrm-clang --version` must name the pin's commit).

### One clang instead of three

Unifying the pin, the m16 fork and the m68k patch into one clang is on hold: it needs a fork change in the fork's own repository.

A replay on a Linux host checked it. The integration suite's clang commands were recorded and run through the plain pin and through the fork plus the m68k patch, each as IR and as assembly. A/A (the plain pin twice) matched 369 of 369, and a different clang changed 367 of 367. 106 host-triple units differ: the fork honours `#pragma aux NAME "LINK"`, so the QB runtime's symbols are renamed. 2 differ only in DWARF string offsets, from the longer producer string.

Not covered, so not parity: the m16 and m68k rows, 6502, 65c02, z80, wasm, DOS and `x86_*-wat` (no Open Watcom tree), arm64-macos, and the inputs of `bench/` and the examples.

## Limits

- Built and checked with `file` only: `aarch64-apple-darwin` (Mach-O arm64), `x86_64-pc-windows-gnu` and `x86_64-pc-windows-msvc` (PE32+ x86-64), 23 binaries each. Never run: macOS binaries cannot run on Linux, and `wine` was not installed.
- Not built: `aarch64-unknown-linux-gnu`. `x86_64-apple-darwin` was built only as the first half of a universal2 build.
- `universal2-apple-darwin`: do not use `cargo zigbuild --target universal2-apple-darwin` directly. cargo-zigbuild 0.25.1 pairs the two architectures' artifacts by position (`src/build.rs:117-120`), so a different compile order gave 18 of 22 binaries another binary's arm64 slice, and silently dropped `llrm-nib`. An earlier note here that 22 fat binaries were checked was wrong: `file` reports a mispaired fat binary as fine. `tools/xbuild.sh` builds the two targets and merges them with `tools/fatmerge.py`, which errors on a name on one side only or a file that is not Mach-O. The merge was checked on existing single-arch builds: all 23 slices byte-equal (sha256) their own single-arch file. `tools/xbuild.sh universal2-apple-darwin` itself has not been run end to end.
- `llrm-nib`: built on macOS arm64 (Mach-O, 51 MB checked); on windows-gnu and msvc counted among the 23 `.exe`, size and format not recorded; never executed.
- `llrm-cc` size: windows-gnu 57 MB, msvc 13 MB, macOS 15 MB. The gap is in the zig/MinGW link; the cause is untested.
- `x86_64-pc-windows-msvc` needs the Microsoft CRT and Windows SDK. `cargo-xwin` downloads them on first use (about 1.2 GB in a user cache dir) under Microsoft's licence.
- Check a build with `file target/<target>/release/llrm-cc*`.

## Run-time dependencies

The cross builds contain none of these. Lines are in `crates/driver/llrm-cc/src/lib.rs` at `0bfc3ab5f8`.

| Binary | Needs | Where |
|---|---|---|
| `llrm-cc` | the pinned clang: `LLRM_PIN_CLANG`, or the per-target clang for m16 and m68k | `:1160` (`missing_clang`), `:1173`, run at `:1239` and `:1317` |
| `llrm-cc` | a backend `llc`: `LLRM_LLC`, else beside the executable | `:1187` |
| `llrm-cc` | for AArch64 inline-asm blocks: `LLRM_A64_CLANG`, `LLRM_A64_OBJCOPY`, else `aarch64-linux-gnu-objcopy`; `objcopy` elsewhere | `:1426` |
| `llrm-cc` | the linker command of the target | `:1480` |
| `llrm-cc` | a user cache dir (`XDG_CACHE_HOME`, else `~/.cache`) for the Open Watcom tree | `:272` |
| other binaries | none outside tests | |

The default clang path is a Unix path under the home directory. `ndisasm` is spawned only in a test module of the `bcobj` crate.
