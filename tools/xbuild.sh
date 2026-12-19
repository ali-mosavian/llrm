#!/bin/sh
# Cross-build the llrm binaries on a Linux host: tools/xbuild.sh <target-triple>
# Fast check, no linking: tools/xbuild.sh --check x86_64-pc-windows-gnu
# Output: $CARGO_TARGET_DIR (default target/) /<triple>/release. docs/working/cross-build.md.
set -eu

CHECK=
[ "${1:-}" = --check ] && { CHECK=1; shift; }
T=${1:?usage: tools/xbuild.sh [--check] <target-triple>}
cd "$(dirname "$0")/.."

# --no-default-features: the default `toolchain` feature has build.rs clone and
# build jwasm, jwlink and DOSBox-X for the build host, which a cross build cannot use.
ARGS="--release --workspace --bins --no-default-features"

need() { command -v "$1" >/dev/null 2>&1 || { echo "xbuild: $1 not found (docs/working/cross-build.md)" >&2; exit 1; }; }

# The pip `ziglang` package has no zig binary on PATH: cargo-zigbuild runs `python3 -m ziglang` itself.
zig_on_path() {
    command -v zig >/dev/null 2>&1 || python3 -m ziglang version >/dev/null 2>&1 \
        || { echo "xbuild: neither zig nor python3 -m ziglang found (docs/working/cross-build.md)" >&2; exit 1; }
}

case "$T" in
    x86_64-unknown-linux-gnu) BUILD="cargo build" ;;
    *-unknown-linux-*|*-apple-darwin|universal2-apple-darwin|*-windows-gnu)
        zig_on_path; need cargo-zigbuild; BUILD="cargo zigbuild" ;;
    *-pc-windows-msvc)
        need cargo-xwin; BUILD="cargo xwin build" ;;
    *) echo "xbuild: unsupported target $T" >&2; exit 1 ;;
esac

# zig's clang makes __DATE__ an error (-Wdate-time); mimalloc's C source uses it.
export CFLAGS="${CFLAGS:-} -Wno-date-time -Wno-error=date-time"

if [ -n "$CHECK" ]; then
    # cargo check still compiles C dependencies (mimalloc): point cc-rs at zig, without its --target.
    [ "$T" = x86_64-pc-windows-gnu ] || { echo "xbuild: --check supports x86_64-pc-windows-gnu" >&2; exit 1; }
    W=$(mktemp -d); trap 'rm -rf "$W"' EXIT
    printf '%s\n' '#!/bin/sh' 'for a; do shift; case "$a" in --target=*) ;; *) set -- "$@" "$a";; esac; done' \
        'exec python3 -m ziglang cc -target x86_64-windows-gnu "$@"' > "$W/cc"
    printf '%s\n' '#!/bin/sh' 'exec python3 -m ziglang ar "$@"' > "$W/ar"
    chmod +x "$W/cc" "$W/ar"
    CC_x86_64_pc_windows_gnu="$W/cc" AR_x86_64_pc_windows_gnu="$W/ar" \
        nice -n 19 cargo check -j1 --target "$T" -p llrm-support -p llrm-m68k
    exit
fi

# One job at low priority: the host is shared.
# shellcheck disable=SC2086
if [ "$T" = universal2-apple-darwin ]; then
    # Not zigbuild's own universal2: it pairs the two architectures' artifacts by position (tools/fatmerge.py).
    OUT="${CARGO_TARGET_DIR:-target}"
    for one in x86_64-apple-darwin aarch64-apple-darwin; do
        nice -n 19 $BUILD -j1 $ARGS --target "$one"
    done
    exec python3 tools/fatmerge.py "$OUT/x86_64-apple-darwin/release" "$OUT/aarch64-apple-darwin/release" "$OUT/$T/release"
fi
exec nice -n 19 $BUILD -j1 $ARGS --target "$T"
