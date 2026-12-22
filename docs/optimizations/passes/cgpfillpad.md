> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/cgpfillpad.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/cgpfillpad.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/cgpfillpad.rs sha256:483d999e7a6532bfdbac3b69493c5c141c9c163fc159a6e2fd0d0421294d8472 -->

# cgpfillpad

A stack object filled to its end is given whole words, and so is the fill.

## How it works
An `llvm.memset` of constant length that ends where its `alloca` ends may
write past the object once the object is longer: nothing reads the added
bytes. The object grows to a multiple of the unit it is filled in, and each
such fill that starts a whole number of units into it grows by the same
bytes. A fill that stops short of the end keeps its length: the bytes after
it are the program's. So does a volatile one.

The unit is the one that makes the fill fewer steps:
- of a fill the target expands to stores (`Tuning::memset_store_limit`), the
  widest native integer, where the end takes two stores or more: one narrow
  store costs no more than the wide one in its place.
- of a longer one, what the target's fill writes at once
  (`Tti::fill_cell_bytes`): a dword on x86, a word in real mode at size,
  where `rep stosd` is longer than `rep stosw`, a byte where the target has
  no wider fill.

DEVIATE FILL-PAD (owner x86-m16, exit 2027-03-13, re-measure by 2027-01-14,
row FILL-PAD): the pin pads no stack object; its
`TargetTransformInfo::getNumBytesToPadGlobalArray` does this for a global
array a `memcpy` reads, on ARM only.

## Example
In x86 real mode at speed,

```text
%t = alloca [903 x i16], align 2
call void @llvm.memset.p0.i16(ptr %t, i8 0, i16 1806, i1 false)
```

becomes

```text
%t = alloca [1808 x i8], align 2
call void @llvm.memset.p0.i16(ptr %t, i8 0, i16 1808, i1 false)
```

which is 452 `stosd`, not 903 `stosw`.

## Runs
In `cgpaddr`, before `cgpmemalign`: after every pass that splits an `alloca`
or shortens a fill.
