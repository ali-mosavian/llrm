> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/postralicm.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/postralicm.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/postralicm.rs sha256:233a14f6bd560e1e1964cd2d2c9791495b9c34ba096b2e0bb12dd14604a6a6a5 -->

# postralicm

Moves a constant or a spill reload a loop makes on every trip to the
loop's entry.

## How it works
The pin's post-allocation MachineLICM (`HoistRegionPostRA`, `ProcessMI`,
`HoistPostRA` of
[MachineLICM.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineLICM.cpp#L602)).
After allocation an instruction reads no value the loop
changes only if it reads no register at all, so what it moves is an
instruction that makes a constant (`mov r, imm`, the address of a symbol,
a zeroing `xorps x, x`, a `push imm / pop es`) or reloads a spill slot the
loop does not store, into a register that the loop defines nowhere else
and that no block of the loop is entered with a live value in. The
instruction goes to the end of the block before the loop, before its jump.
Where the loop's one entering block also leaves elsewhere, the edge gets a
block (`getOrCreatePreheader`), but not at -Os (DEVIATE EDGE-SPLIT-OS). A
loop entered from several blocks is left as it is, as the pin leaves it.

The early MachineLICM leaves the same constant in the loop when a phi in
an exit block takes it (`HasLoopPHIUse`, which rejects every exit block):
`for (...) if (c) return 0; return 1;` makes the `0` in the loop and
returns it in `eax` from the exit. Allocation then names that phi's value
`eax` alone, and this pass hoists the `xor eax, eax`.

## Example
`safe` of queens -O1, the zero returned from inside the loop:

```text
  loop:  mov r8d, [rdi]                 pre:   xor eax, eax
         xor eax, eax            =>     loop:  mov r8d, [rdi]
         sub r8d, edx                          sub r8d, edx
         je  exit                              je  exit
```

## Runs
After `peephole` (spill traffic is final), before `schedule`, at every -O
level but -O0. `LLRM_DEBUG=traffic` prints the frame traffic by cause first.
