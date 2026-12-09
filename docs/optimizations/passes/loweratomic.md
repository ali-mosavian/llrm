> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/loweratomic.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/loweratomic.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/loweratomic.rs sha256:b4721c769fb4946e09e443522886f5501dc514bb2b16e68fb0c64e9c2fe05a6c -->

# loweratomic

Atomics where one thread runs the module: LLVM's `LowerAtomicPass`.

## How it works
An atomic load or store is a plain one. A read-modify-write is a load, the
operation and a store; a compare-exchange a load, a compare, a select and a
store. A fence stays for the instruction selector's compiler barrier.

## Example
`%o = atomicrmw add ptr %p, i32 %v seq_cst`

```text
  %o = load i32, ptr %p
  %new = add i32 %o, %v
  store i32 %new, ptr %p
```

## Runs
Before the pipeline, on a target without atomics (wasm without the
`atomics` feature).

## See also
LLVM's `LowerAtomicPass` and
[LowerAtomic.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/Transforms/Utils/LowerAtomic.cpp),
whose `buildAtomicRMWValue` `atomicexpand` shares (`perform`).
