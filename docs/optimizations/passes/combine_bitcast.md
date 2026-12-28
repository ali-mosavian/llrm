> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/combine_bitcast.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/combine_bitcast.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/combine_bitcast.rs sha256:8c6017cfc9cdeffdd796436d6a6e427385d987676f137ec39c105da6cc6bcf4a -->

# combine_bitcast

InstCombine's `visitBitCast`, from
[`InstCombineCasts.cpp`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/InstCombine/InstCombineCasts.cpp#L3426)
at d1106deb71cc: its first step, a cast from a type to itself is its
operand.

The cast-pair table turns `fptrunc (fpext x)` back to `x`'s type into a
`bitcast` to the same type, which this step removes (`commonCastTransforms`
creates it, the next visit folds it).

MIRROR: the order of the steps.

`optimizeBitCastFromPhi` (:3237): a web of phis between `A -> B` casts and
`B -> A` casts (and single-use loads) is retyped to `A`.

`foldBitCastSelect` (:3163): a bitcast of a one-use select is a select in
the cast's type where that drops a bitcast or casts a constant.

`foldCopySignIdioms` (:3407): `bitcast (or (and (bitcast X), signmask), Y)`
with `Y` known not negative is `copysign (bitcast Y), X`.

`foldBitCastBitwiseLogic` (:3089): the pin restricts it to vectors; a
bitcast of a one-use vector `and`, `or` or `xor` is the operation in the
cast's type where that drops a bitcast.

Not translated: the lane steps before `optimizeBitCastFromPhi`
(`optimizeVectorResizeWithIntegerBitCasts`,
`optimizeIntegerToVectorInsertions`, the one-element and `insertelement`
folds, the shuffle folds) and `canonicalizeBitCastExtElt`.

## Example
```text
%r = bitcast float %x to float           ; %r is %x
%i = bitcast float %x to i32
%f = bitcast i32 %i to float              ; %f is %x
```

## Used by
`combine` (its `visit`, the `BitCast` opcode).
