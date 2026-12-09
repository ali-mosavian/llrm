#!/bin/bash
# build.sh PROG: llrm (OMF; ELF as llrmElfO2/llrmElfOs), gcc and clang (ELF) at -O1, -O2, -O3 and -Os into $VSGCC_WORK, flags as tools/bench, without: wrap.py keeps the kernel a call
set -e
# a compile or link that fails prints its FAIL line and makes the script exit 1 at its end: a caller that reads only the exit code sees it
FAILED=0; fail() { echo "$@"; FAILED=1; }
P=$1; R=$(cd "$(dirname "$0")/../../../.." && pwd); O=${VSGCC_WORK:-$HOME/scratch/vsgcc-work}; K=$(cd "$(dirname "$0")" && pwd)/kernels; if [ "${P#run_}" != "$P" ]; then S=$R/tests/run/c/${P#run_}.c; elif [ -d $K/$P ]; then S=$K/$P/$P.c; else S=$R/bench/$P/$P.c; fi
LLRM=${LLRM:-$(python3 "$R/tools/llrmbin.py" bin)/llrm-cc}
# VSGCC_TARGET: ours' target row. x86_32-wat (default) is OMF with a 4-byte call stack; an ELF row (x86_32-linux: 16) is built and run as llrmElfO1..Os, the format its objects have.
T=${VSGCC_TARGET:-x86_32-wat}; ELF_OURS=0; [ "$T" = x86_32-wat ] || ELF_OURS=1
# llrm-cc takes its target as a row; the pin comes from the environment, the Open Watcom tree is {ow}
mkdir -p $O/b $O/o
ORIG=$S
# the kernel is called through a volatile pointer in every compiler's copy: it stays a call, and the rest inlines as it would
python3 "$(dirname "$0")/wrap.py" $P $ORIG > $O/b/$P.c
# the flags of the program's own `// flags:` header at a level (headerflags.py): -fwrapv, -fno-inline-functions ... are its meaning, so every column gets them
HF() { python3 "$(dirname "$0")/headerflags.py" "$1" $ORIG "$2"; }
S=$O/b/$P.c
# llrm side in the convention gcc and clang use, or the table measures register arguments against stack ones
ABI=${VSGCC_ABI:-sysv}
# long double is one width on both sides: 80 bits (llrm -mlong-double-80, gcc and clang by default) or 64 (llrm's Watcom default, gcc and clang -mlong-double-64);
# VSGCC_LLRM_LD is llrm's flag, spelled out only to test the refusal below
LD=${VSGCC_LD:-80}
case $LD in 80) LLRM_LD=${VSGCC_LLRM_LD--mlong-double-80}; REF_LD=;; 64) LLRM_LD=${VSGCC_LLRM_LD-}; REF_LD=-mlong-double-64;; *) echo "VSGCC_LD is 80 or 64, not $LD" >&2; exit 2;; esac
echo -n $LD > $O/ld
echo -n "$(md5sum < "$LLRM" | cut -c1-12)+$(md5sum < "$(dirname "$LLRM")/llrm-llc" | cut -c1-12)" > $O/o/$P.cc
echo -n $ABI > $O/abi
EMU=$(python3 "$R/tools/linkrecipe.py" x86-m32 ld-emulation)
# the 64-bit divides gcc and clang call, from each compiler's own 32-bit runtime
# VSGCC_ONLY=llrm: llrm's objects alone, for what compares llrm with itself (m16.py), with no gcc or clang installed
# llrm's ELF objects call the same `__divdi3` family gcc's do (its OMF objects carry them): linked with the host's libgcc, loops.py got no
# ELF for x_int64_division and x_ll_div, and run.sh stopped there
RT_llrmElf=$(gcc -m32 -print-libgcc-file-name)
if [ -z "${VSGCC_ONLY:-}" ]; then
RT_gcc=$RT_llrmElf
# the pin's clang only: PATH's is the distro's 20.1.8 (its numbers were read as the pin's); pin_clang.py refuses anything else
CLANG=$(python3 "$R/tools/pin_clang.py")
export LLRM_PIN_CLANG=$CLANG
RT_clang=$($CLANG -m32 --rtlib=compiler-rt -print-libgcc-file-name)
# the pin has no 32-bit compiler-rt on this host: the 64-bit divides come from the host's libgcc (the kernels' code is clang's)
[ -f "$RT_clang" ] || RT_clang=$RT_gcc
fi
# a row is refused when the compilers disagree on sizeof(long double): the table once set llrm's 8 bytes beside gcc's 12
echo 'char ld_probe[sizeof(long double)];' > $O/b/ld_probe.$P.c
size_of() { size -A "$1" | while read -r name bytes _; do [ "$name" = .bss ] && echo $bytes; done; }
$LLRM --target=$T ${LLRM_FLAGS:-} -mabi=$ABI $LLRM_LD -march=i486 -fobject-format=elf -c -o $O/b/ld_probe.$P.llrm.o $O/b/ld_probe.$P.c 2>/dev/null || { echo "FAIL ld probe llrm $P"; exit 1; }
WANT=8; [ $LD = 80 ] && WANT=12
if [ -z "${VSGCC_ONLY:-}" ]; then gcc -m32 $REF_LD -c -o $O/b/ld_probe.$P.gcc.o $O/b/ld_probe.$P.c && [ "$(size_of $O/b/ld_probe.$P.gcc.o)" = $WANT ] || { echo "FAIL long double: gcc is not $WANT bytes ($LD bit) $P"; exit 1; }; fi
[ "$(size_of $O/b/ld_probe.$P.llrm.o)" = $WANT ] || { echo "FAIL long double: llrm is $(size_of $O/b/ld_probe.$P.llrm.o) bytes, the reference $WANT ($LD bit) $P"; exit 1; }
if [ $ELF_OURS = 0 ]; then
$LLRM --target=$T ${LLRM_FLAGS:-} $(HF llrm O2) -mabi=$ABI $LLRM_LD -O2 -march=i486 -c -o $O/o/$P.llrm.obj $S 2>$O/o/$P.llrm.err || fail "FAIL llrm $P"
$LLRM --target=$T ${LLRM_FLAGS:-} $(HF llrm Os) -mabi=$ABI $LLRM_LD -Os -march=i486 -c -o $O/o/$P.llrmOs.obj $S 2>$O/o/$P.llrmOs.err || fail "FAIL llrmOs $P"
for o in O1 O3; do $LLRM --target=$T ${LLRM_FLAGS:-} $(HF llrm $o) -mabi=$ABI $LLRM_LD -$o -march=i486 -c -o $O/o/$P.llrm$o.obj $S 2>$O/o/$P.llrm$o.err || fail "FAIL llrm$o $P"; done
fi
[ -z "${VSGCC_ONLY:-}" ] || exit $FAILED
cd $O/b
# The externals keep their Linux default stack (16): ours is `-mabi=sysv`, whose convention keeps 16 at a call (DEVIATE CF6, rewritten 2026-11-10).
F="$REF_LD -Dfar= -m32 -march=i486 $(python3 "$R/tools/external_flags.py" --reloc=-fno-pic) ${VSGCC_GCC_EXTRA:-}"
# VSGCC_GCC_EXTRA: one more flag on the externals' lines, spelled out only to test the flag parity refusal below
# VSGCC_NOVEC=1: the scalar column, both competitors with their vectorizers off (gcc 13 runs its vectorizer at O2/O3 even with no SIMD)
NV_GCC=; NV_CLANG=; [ -z "${VSGCC_NOVEC:-}" ] || { NV_GCC="-fno-tree-vectorize -fno-tree-slp-vectorize"; NV_CLANG="-fno-vectorize -fno-slp-vectorize"; }
# Our objects (the x86_32-wat row) keep a 4-byte stack at a call; the externals' default is 16, where they store arguments into a
# reserved frame instead of pushing them. VSGCC_STACK=default leaves them at theirs, spelled out only to test the refusal below.
[ "${VSGCC_STACK:-}" = default ] || { NV_GCC="$NV_GCC -mpreferred-stack-boundary=2"; NV_CLANG="$NV_CLANG -mstack-alignment=4"; }
PYTHONDONTWRITEBYTECODE=1 python3 -c "import sys; sys.path.insert(0, sys.argv[1]); import flagcheck; print(flagcheck.PROBE, end='')" "$K/.." > stack.$P.c
$LLRM --target=$T ${LLRM_FLAGS:-} -mabi=$ABI -march=i486 -O2 -S -o stack.$P.llrm.s stack.$P.c 2>stack.$P.err || fail "FAIL stack probe llrm $P"
gcc $F $NV_GCC -O2 -S -masm=intel -o stack.$P.gcc.s stack.$P.c && python3 "$K/../flagcheck.py" stack stack.$P.llrm.s stack.$P.gcc.s || fail "FAIL stack parity gcc $P"
$CLANG $F $NV_CLANG -O2 -S -masm=intel -o stack.$P.clang.s stack.$P.c && python3 "$K/../flagcheck.py" stack stack.$P.llrm.s stack.$P.clang.s || fail "FAIL stack parity clang $P"
python3 "$(dirname "$0")/flagcheck.py" source $S || fail "FAIL flag parity: $P uses wchar_t"
for o in O1 O2 O3 Os; do
  # flag parity (flagcheck.py): a flag on one external's line only is refused, not measured (the NV_* switches are on both)
  # the program's header flags; gcc with no spelling for one (headerflags.py exits 3) has no column here: n/a, nothing built or linked for it
  HFC=$(HF clang $o) || fail "FAIL header flags clang$o $P"
  GCC_NA=0; HFG=$(HF gcc $o) || { GCC_NA=1; echo "n/a gcc$o $P: no gcc spelling for its header flags"; }
  VSGCC_SOURCE=$ORIG python3 "$(dirname "$0")/flagcheck.py" externals clang $o $F $HFC -$o || fail "FAIL flag parity clang$o $P"
  [ $GCC_NA = 1 ] || VSGCC_SOURCE=$ORIG python3 "$(dirname "$0")/flagcheck.py" externals gcc $o $F $HFG -$o || fail "FAIL flag parity gcc$o $P"
  [ $GCC_NA = 1 ] || gcc $F $HFG $NV_GCC -$o -c -o $P.gcc$o.o $S 2>$P.gcc$o.err || fail "FAIL gcc$o $P"
  $CLANG $F $HFC $NV_CLANG -$o -c -o $P.clang$o.o $S 2>$P.clang$o.err || fail "FAIL clang$o $P"
  # the objects above carry no unwind tables, as the other columns need; the .eh_frame column reads these (llrm always writes one)
  [ $GCC_NA = 1 ] || gcc ${F/-fno-asynchronous-unwind-tables/-fasynchronous-unwind-tables} $HFG $NV_GCC -$o -c -o $P.gcc$o.eh.o $S 2>/dev/null || fail "FAIL gcc$o eh $P"
  $CLANG ${F/-fno-asynchronous-unwind-tables/-fasynchronous-unwind-tables} $HFC $NV_CLANG -$o -c -o $P.clang$o.eh.o $S 2>/dev/null || fail "FAIL clang$o eh $P"
  CS="gcc clang"; [ $GCC_NA = 0 ] || CS="clang"
  if [ $o = O2 ] || [ $o = Os ] || [ $ELF_OURS = 1 ]; then  # the ELF build of llrm: loops.py, and every level of an ELF target row
    $LLRM --target=$T ${LLRM_FLAGS:-} $(HF llrm $o) -mabi=$ABI $LLRM_LD -$o -march=i486 -fobject-format=elf -c -o $P.llrmElf$o.o $S 2>$P.llrmElf$o.err || fail "FAIL llrmElf$o $P"
    CS="gcc clang llrmElf"; [ $GCC_NA = 0 ] || CS="clang llrmElf"
  fi
  for c in $CS; do
    ld -m $EMU -static -e 0 -Ttext=0x10000 --just-symbols=$O/stub.elf -Map=$P.$c$o.map -o $P.$c$o.elf $P.$c$o.o $(eval echo \${RT_$c:-}) 2>$P.$c$o.lderr || fail "LINK FAIL $c$o $P: $(grep -o 'undefined reference to.*' $P.$c$o.lderr | sort -u | tr '\n' ' ')"
    sha256sum $P.$c$o.o | cut -d" " -f1 | tr -d "\n" > $P.$c$o.elf.src  # harness.fresh_elf: the image is the object's
  done
done
exit $FAILED
