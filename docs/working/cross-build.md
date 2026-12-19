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
| `universal2-apple-darwin` | zigbuild | one fat binary (x86_64 + aarch64); needs both rustup targets; builds twice |
| `x86_64-pc-windows-gnu` | zigbuild | zig's bundled mingw |
| `x86_64-pc-windows-msvc` | xwin | downloads the Microsoft CRT and SDK on first use; accepting that licence is the user's |

## Notes

- The script passes `--no-default-features`: the default `toolchain` feature has `build.rs` clone and build jwasm, jwlink and DOSBox-X for the build host, and needs a Unix host.
- Apple's SDK is licensed for Apple hardware use only. Do not download or commit it. If a crate ever needs one, supply it from your own Mac outside the repository.
- Builds are `-j1` under `nice 19`.

## Limits

- Built and format-checked (`file`) for aarch64-apple-darwin and x86_64-pc-windows-gnu; not run. macOS binaries cannot run on Linux. Windows binaries run under `wine` only if installed.
- Check the result with `file target/<target>/release/llrm-cc*`.
