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

Not adopted: one clang for the pin, the m16 fork and the m68k patch. The fork would have to change in its own repository first.

Two replays on a Linux host recorded the clang commands `llrm-cc` issues and ran each through the reference clang of its row and through the unified clang, as IR (and as assembly for x86). Controls: the reference twice matched on every sampled unit, and a different clang changed every sampled unit.

- Replay 1 (the integration suite's commands, 369 units): 106 host-triple units differ, because the fork honours `#pragma aux NAME "LINK"` and renames the QB runtime's symbols; 2 differ only in DWARF string offsets.
- Replay 2 (384 C inputs on all 23 rows, 11904 units, repeated with a stamped `llrm-cc` and the same 6922 commands): 6808 identical, 15 differ, 5081 not comparable because the reference clang itself refuses (missing headers, no backend for assembly). All 15 are one fixture: the fork crashes on a Watcom inline-code `#pragma aux` with a register result on a non-16-bit target; the plain pin ignores the pragma.

Unifying needs a `#pragma aux` that is Watcom-only and never crashes elsewhere.

Stamps: pin `d1106deb71cc`, m16 fork `1f5727ac`, m68k `0a5317ce`, unified (fork plus `m68k-linux.patch`) `4ff904660e6f`, `llrm-cc` `5a23c855de`.

Not covered, so not parity: assembly for the m16, m68k and code16 rows; 6502, 65c02 and z80 beyond the clang front end; wasm; arm64-macos beyond the front end; the inputs of `bench/` and the examples; the integration suite's own pass and fail set.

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
