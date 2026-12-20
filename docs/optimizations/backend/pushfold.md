> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/pushfold.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/pushfold.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/pushfold.rs sha256:f18c8840b28891eaea2038b7c7768a339016f0e3f3d4ab553f6e0530b4e64672 -->

# pushfold

A value that a load made and nothing else reads is read from memory where it
is pushed or added: `mov r, [m]; push r` is `push [m]`, and `v2 := add v0,
v1` with `v1` such a load is `v2 := add v0, [m]`, whichever operand of a
commutative operation the load is. Translated from
[X86CallFrameOptimization.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86CallFrameOptimization.cpp)
(`canFoldIntoRegPush`, and the `PUSH32rmm` branch of `adjustCallSequence`).

## How it works
A `push` whose one source is a value qualifies when:

- the value is read once in the body (`hasOneNonDBGUse`);
- its definition is the nearest earlier one in the block, a plain `mov` of a
  memory cell of the value's width (a 2- or 4-byte cell: `push word ptr`,
  `push dword ptr`), not volatile, with no clobbers, requirements or group,
  and not a spill reload;
- nothing between the load and the push is volatile, a call, a barrier or an
  escape, or may write the cell (`isLoadFoldBarrier`: the pin's check is the
  same walk, from the load to the call frame setup);
- the cell is not addressed through the stack pointer, whose value the
  earlier pushes of the sequence move.

The push then reads the cell and the load is deleted. The pin does this when
it turns the stores of a reserved call frame into pushes, which
`callframe.rs` does here (DEVIATE CF1). The pin skips it where
`slowTwoMemOps` holds; the i486 and the 8086 do not set it.

DEVIATE CF2 (no number): a volatile load is not folded. The pin's
[`canFoldIntoRegPush`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86CallFrameOptimization.cpp#L603)
asks only `isLoadFoldBarrier`, so it pushes `loc[0]` before it loads
`loc[5]`: volatile loads reordered, a pin miscompile
(`os_locals_between_pushes`, +18 B on `probe` -Os). Exit: none, program
order beats bytes.

DEVIATE CF1 (owner x86-m32, exit 2027-03-13, review 2027-01-14, measured
2026-12-20 by ablation, `-mstack-alignment=16` against the DOS default over
vsgcc m32, ours only, 114-116 programs a level: the pin's alignment is +537
to +979 B and +0.2 to +0.8% instructions a level (the ELF row, already at
16, is identical in both arms: 0 B, 0 instructions); QB m32 is unchanged,
its target states 16): the pin's i386 linux
triple has a 16-byte stack alignment, so `isProfitable` keeps one 4-byte
argument a store into the reserved frame (`movl %edi,(%esp)`). `x86_32-wat`
keeps a slot's alignment (`CalleeFacts::stack_alignment`: the target's only
where it needs aligned calls), so the same translated pass pushes it, as the
pin's would at that alignment
(`one_push_is_not_worth_the_adjustments_but_two_are`). The m32 frame facts
(`stack_alignment`, `aligned_calls`) are the default convention's
(watcall32), also for `-mabi=sysv` code: sat_builtins -O1/-O2
+7/+28 B against pin_clang (one byte a `report` call). Steps: (a) read
the facts per function convention: tried 2026-11-08 and disproved (one
accessor holds two facts, the call alignment, 16 at sysv32, and the
double-tuning alignment, 8; reading the first for the second pads sysv
`f()` of `the cf1 handoff note's al.c` to `sub esp,60`, pin 44); (b) FO-1
wiring card, with the split of the two facts, 11-12; (c) wiring PR 11-17;
(d) rerun of the aligned-calls experiment 11-19 (turned on without FO-1:
cells above the best compiler 40/68/69/25 -> 98/128/124/113 at
O1/O2/O3/Os, evidence: the cf1 handoff notes).

## Example
`f(p->a, p->b, p->c)`, before (after `FloatFold`):

```lir
g: 9 instructions
  block 0x0000
    0x0001  v2 := mov [v1 + 8]
    0x0002  push v2
    0x0003  v3 := mov [v1 + 4]
    0x0004  push v3
    0x0005  v4 := mov [v1]
    0x0006  push v4
```

After:

```lir
g: 6 instructions
  block 0x0000
    0x0002  push [v1 + 8]
    0x0004  push [v1 + 4]
    0x0006  push [v1]
```

## Runs
Twice. As `LoadFold` first of the machine phases, after selection: the pin's
DAG selection folds a once-read load into `ADD32rm` before MachineCombiner
runs, and a load folded after it let the combiner rebuild a chain as a tree.
As `PushFold`, a machine phase after `floatfold`, before the register
classes are decided,
once per function, at every -O level but -O0 (the pin's pass is
`-no-x86-call-frame-opt`-switchable only, and runs at -O0 too; ours does not
at -O0, where nothing improves after selection).

## Needs
[`crate::backend::storedhomes`](storedhomes.md) for the may-write test.

## See also
[`crate::backend::floatfold`](floatfold.md), the same fold for x87 arithmetic.
