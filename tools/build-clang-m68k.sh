#!/usr/bin/env bash
# tools/build-clang-m68k.sh: the pinned clang plus toolchain/clang/m68k-linux-align.patch (gcc's 2-byte m68k Linux
# alignment), built front end only, as tools/build-clang-m16.sh builds m16's. Prints the clang path.
# Env: LLVM_SRC (a checkout holding the pin, default ~/scratch/llvm-src), M68K_DIR (default ~/scratch), JOBS (ninja -j).
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
pin=$(head -1 "$root/toolchain/clang/pin" | tr -d '[:space:]')
src=${LLVM_SRC:-$HOME/scratch/llvm-src}
base=${M68K_DIR:-$HOME/scratch}
tree=$base/llvm-src-m68k
build=$base/llvm-build-m68k
if [ ! -d "$tree" ]; then
  git -C "$src" worktree add --detach "$tree" "$pin" >&2
  # a fixed committer and date: the same commit (toolchain/clang/pin) on every machine
  GIT_COMMITTER_NAME=llrm GIT_COMMITTER_EMAIL=llrm@localhost \
    git -C "$tree" -c commit.gpgsign=false am -q --committer-date-is-author-date "$root/toolchain/clang/m68k-linux-align.patch" >&2
fi
[ -f "$build/build.ninja" ] || cmake -G Ninja -S "$tree/llvm" -B "$build" -DCMAKE_BUILD_TYPE=Release \
  -DLLVM_ENABLE_PROJECTS=clang -DLLVM_TARGETS_TO_BUILD=X86 -DLLVM_USE_LINKER=lld \
  -DCMAKE_CXX_FLAGS_RELEASE="-O1 -DNDEBUG" -DCMAKE_C_FLAGS_RELEASE="-O1 -DNDEBUG" \
  -DLLVM_INCLUDE_TESTS=OFF -DLLVM_INCLUDE_BENCHMARKS=OFF -DCLANG_INCLUDE_TESTS=OFF -DLLVM_INCLUDE_EXAMPLES=OFF \
  -DLLVM_PARALLEL_LINK_JOBS=2 ${CMAKE_EXTRA:-} >&2
nice -n 19 ninja -C "$build" ${JOBS:+-j"$JOBS"} clang >&2
echo "$build/bin/clang"
