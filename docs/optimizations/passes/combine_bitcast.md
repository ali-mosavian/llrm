> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/combine_bitcast.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/combine_bitcast.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/combine_bitcast.rs sha256:42071ce6b06ee1ca3fde2b500e46f18963c6a9cc8592cdf4b985a8026ab52d2f -->

# combine_bitcast

InstCombine's `visitBitCast`, from
[`InstCombineCasts.cpp`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/InstCombine/InstCombineCasts.cpp#L3426)
at d1106deb71cc: its first step, a cast from a type to itself is its
operand.

The cast-pair table turns `fptrunc (fpext x)` back to `x`'s type into a
`bitcast` to the same type, which this step removes (`commonCastTransforms`
creates it, the next visit folds it).

MIRROR: the order of the steps.

`foldBitCastSelect` (:3163): a bitcast of a one-use select is a select in
the cast's type where that drops a bitcast or casts a constant.

DEVIATE BITCAST-STEPS (owner midend, exit 2027-01-31): the rest of
`visitBitCast` before `commonCastTransforms` is not translated:
`optimizeBitCastFromPhi`, `foldBitCastBitwiseLogic`, `foldCopySignIdioms`
and the vector steps (`canonicalizeBitCastExtElt`, the shuffle and
`insertelement` folds).

## Example
```text
%r = bitcast float %x to float           ; %r is %x
%i = bitcast float %x to i32
%f = bitcast i32 %i to float              ; %f is %x
```

## Used by
`combine` (its `visit`, the `BitCast` opcode).
