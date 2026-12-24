> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/interleavedaccess_pass.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/interleavedaccess_pass.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/interleavedaccess_pass.rs sha256:de485e323798ed41be95780006ae902c8d09766f4a86321da3e946edc4133582 -->

# interleavedaccess_pass

LLVM's `InterleavedAccessPass` (InterleavedAccessPass.cpp at
`d1106deb71cc`), store half, with AArch64's `lowerInterleavedStore`: a store
of a one-use `shufflevector` that re-interleaves two vectors becomes
`llvm.aarch64.neon.stN` of the `N` sub-vectors and the address; a load
whose users are all de-interleaving shuffles becomes `llvm.aarch64.neon.ldN`
and one `extractvalue` per shuffle.

## Example
`store <32 x i8> (shufflevector <16 x i8> %a, <16 x i8> %b, <0, 16, 1, 17,
..>), ptr %p` becomes `call void @llvm.aarch64.neon.st2.v16i8.p0(<16 x i8>
%a', <16 x i8> %b', ptr %p)` with `%a'`, `%b'` the sequential sub-shuffles,
which fold to `%a` and `%b`.

## Runs
After SelectOptimize, before CodeGenPrepare, where the target
`selects_interleaved_accesses`.

## Limits
DEVIATE IAP-1 (owner anyisa, exit 2027-03-31, checked 2026-12-24, card
docs/working/deviation-card-m16-unmeasured-2026-12-24.md): left as they are,
where the pin makes `ldN`/`stN`: a load with extract or binary-operator
users (`tryReplaceExtracts`, `replaceBinOpShuffles`); a sub-vector over 128
bits (several stores); pointer elements; every 64-bit factor-2 store (the
pin keeps those with element 0 first and no paired store nearby); every
nontemporal store (the pin leaves only factor 2, not at `-Os`, of a legal
type).
