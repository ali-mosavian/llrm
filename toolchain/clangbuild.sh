#!/bin/sh
# The pinned clang, built into ~/.cache/llrm/clang-<sha12> (pin), clang-m16-<sha12> (m16) or clang-m68k-<sha12> (m68k), and its path printed.
#   toolchain/clangbuild.sh pin|m16|m68k          build (cached per sha) and print the install directory
#   toolchain/clangbuild.sh --print pin|m16|m68k  print the directory it would be, building nothing
#   toolchain/clangbuild.sh --print lld           print the linker flag this host supports, or nothing
# The shas are toolchain/clang/pin's lines 1, 2 and 3 (TOOLCHAIN_PIN overrides the file): a pin bump names a new tree, so nothing is stale.
# m68k is the pin with toolchain/clang/m68k-linux.patch and msp430-bytes.patch (the 6502's and the Z80's C front end) committed by a fixed committer and date, so the commit is
# line 3's on every machine.
set -eu
HERE="$(cd "$(dirname "$0")" && pwd)"
PIN="${TOOLCHAIN_PIN:-$HERE/clang/pin}"
CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/llrm"

# -DLLVM_USE_LINKER=lld, only where the host compiler links with lld: an ld.lld on PATH is not proof (Homebrew's is ELF, and Apple clang refuses -fuse-ld=lld).
lld_flag() {
    probe=$(mktemp -d)
    printf 'int main(void) { return 0; }\n' > "$probe/m.c"
    ${CC:-cc} -fuse-ld=lld "$probe/m.c" -o "$probe/m" > /dev/null 2>&1 && echo -DLLVM_USE_LINKER=lld
    rm -rf "$probe"
    return 0
}

only=0
if [ "${1:-}" = --print ]; then
    only=1
    shift
fi
if [ "$only" = 1 ] && [ "${1:-}" = lld ]; then
    lld_flag
    exit 0
fi
case "${1:-}" in
pin) line=1 name=clang repo=https://github.com/llvm/llvm-project.git ;;
m16) line=2 name=clang-m16 repo=https://github.com/ali-mosavian/llvm-project.git ;;
m68k) line=3 name=clang-m68k repo=https://github.com/llvm/llvm-project.git ;;
*) echo "usage: clangbuild.sh [--print] pin|m16|m68k" >&2; exit 2 ;;
esac
sha=$(sed -n "${line}p" "$PIN" | cut -d' ' -f1)
[ "${#sha}" = 40 ] || { echo "clangbuild.sh: line $line of $PIN is not a commit sha" >&2; exit 2; }
DIR="$CACHE/$name-$(echo "$sha" | cut -c1-12)"
if [ "$only" = 1 ]; then
    echo "$DIR"
    exit 0
fi
# stdout is the path, alone; every build log goes to stderr.
exec 3>&1 1>&2
. "$HERE/cache.sh"

# build DIR: clang alone (no static analyzer, no ARCMT: 10% of the work), X86 only, installed with its resource headers.
build() {
    src=$(mktemp -d)
    git init -q "$src"
    if [ "$line" = 3 ]; then
        base=$(sed -n 1p "$PIN" | cut -d' ' -f1)
        git -C "$src" fetch -q --depth 1 "$repo" "$base"
        git -C "$src" checkout -q FETCH_HEAD
        GIT_COMMITTER_NAME=llrm GIT_COMMITTER_EMAIL=llrm@localhost \
            git -C "$src" -c commit.gpgsign=false am -q --committer-date-is-author-date "$HERE/clang/m68k-linux.patch" "$HERE/clang/msp430-bytes.patch" || return 1
        made=$(git -C "$src" rev-parse HEAD)
        [ "$made" = "$sha" ] || { echo "clangbuild.sh: the patches make $made, line 3 of $PIN names $sha" >&2; return 1; }
    else
        git -C "$src" fetch -q --depth 1 "$repo" "$sha"
        git -C "$src" checkout -q FETCH_HEAD
    fi
    extra=""
    extra="$extra $(lld_flag)"
    command -v ccache >/dev/null 2>&1 && extra="$extra -DCMAKE_C_COMPILER_LAUNCHER=ccache -DCMAKE_CXX_COMPILER_LAUNCHER=ccache"
    # shellcheck disable=SC2086
    cmake -S "$src/llvm" -B "$src/build" -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$1" \
        -DLLVM_ENABLE_PROJECTS=clang -DLLVM_TARGETS_TO_BUILD=X86 -DLLVM_ENABLE_ASSERTIONS=OFF \
        -DCLANG_ENABLE_ARCMT=OFF -DCLANG_ENABLE_STATIC_ANALYZER=OFF \
        -DLLVM_INCLUDE_TESTS=OFF -DLLVM_INCLUDE_BENCHMARKS=OFF -DLLVM_INCLUDE_EXAMPLES=OFF -DCLANG_INCLUDE_TESTS=OFF $extra || return 1
    ninja -C "$src/build" install-clang install-clang-resource-headers || return 1
    rm -rf "$src"
}
cached "$DIR" build
[ -x "$DIR/bin/clang" ] || { echo "clangbuild.sh: $DIR/bin/clang was not built" >&2; exit 1; }
echo "$DIR" >&3
