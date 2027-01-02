> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/ree.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/ree.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/ree.rs sha256:082f8a287d4ea1ed5534afc835c5b4d60f2315f3e1cb61a93530f5aa508d8f77 -->

# ree

Redundant extension elimination across a phi: gcc's
[`ree.cc`](https://gcc.gnu.org/git/?p=gcc.git;a=blob;f=gcc/ree.cc)
(`pass_ree`), as the rewrite of MIR before isel.

## How it works
`E = sext/zext P` where `P = phi [c, L, ..]` and every arm is a constant or
a load: the extension is made on each arm instead (`ext c` folds; `ext L`
follows the load, where `extload` makes one extending load of the pair), and
`E` is the phi of the wide arms. A loop-carried `short` that is loaded
narrow and extended again at the top of every trip (`movzx ebx, word [m];
...; movsx ebx, bx`) is loaded once, sign-extending.

Only a phi that nothing but extensions of one kind and type read is changed,
so the narrow value does not live beside the wide one; an arm that is
anything else (a call, an add) leaves the phi alone: gcc's `ree` also
requires every reaching definition to take the extension
(`combine_reaching_defs`).

DEVIATE REE-D1 (owner m64, exit 2027-03-13): done on MIR before isel, not on
RTL after it: the arms are loads and constants, which isel selects as one
extending load and an immediate. Row `REE-D1`; review 2027-01-14.

DEVIATE WIDE-CMP-REE (owner x86-m16, exit 2027-03-31; off minus on,
measured 2026-12-29: 1 of 152 m16 bench cells changes, grep~bounds C -O2
+9.7% clocks and +4 B, -Os +9.3% and +24 B): a load arm read by a compare is
left where `Tti::wide_compare_dear` says the wide compare costs more (x86
real mode, 32-bit: an operand-size prefix). gcc's `ree` runs after isel,
where the compare stays narrow; here the extension beside the load lets
`extload` widen it, `movzx edi, byte [hit]; test edi, edi` against the pin's
`cmp byte [hit], 0` (bench/grep~bounds -O2 m16).

## Example
Before:

```mir
b1:
  %p = phi i16 [ 1, %b0 ], [ %v, %b1 ]
  %e = sext i16 %p to i32
  ...
  %v = load i16, ptr %q
```

After:

```mir
b1:
  %e = phi i32 [ 1, %b0 ], [ %v.ext, %b1 ]
  ...
  %v = load i16, ptr %q
  %v.ext = sext i16 %v to i32
```

From unit test `test_a_loop_carried_loaded_short_is_extended_once` in
`ree_tests.rs`.

## Runs
Once per body, after `cgpaddr` and before `extload`. With `wanted("ree")`.

## Needs
Nothing.

## Keeps
Blocks, dominators and loops.

## See also
Tests: `ree_tests.rs`. Levels: `docs/reference/levels.md`.
