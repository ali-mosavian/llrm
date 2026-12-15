> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/leaffold.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/leaffold.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/leaffold.rs sha256:29919bef3c36ef1192794c1b9fd1fd3c8d2a0b4dec84166fdcb1210be853eb6d -->

# leaffold

A constant a leaf block makes for a join, made in the block that jumps to
it.

## How it works
A block of one constant and a jump (`v := mov 3; jmp J`) that one branch
reaches costs its jump at -Os. The branching block makes the constant itself
and the branch goes to `J`; the leaf is gone and `J`'s phi takes `v` from
the branching block. A chain of tests of a sparse switch ends in one such
leaf per case; gcc loads the result ahead of its compare, as this does.

```text
  p:  cmp x, 7                    p:  v := mov 3
      je l                            cmp x, 7
  l:  v := mov 3                      je j
      jmp j                       j:  r = phi [p: v, ...]
  j:  r = phi [l: v, ...]
```

## Deviation
DEVIATE LEAF-FOLD-OS (owner x86-m32, exit 2026-12-31, measured
2026-12-03: without it m32 -Os is QB +87 B, vsgcc +20 B; row LEAF-FOLD-OS).
The pin keeps the leaf: `PHIElimination.cpp` splits an edge only for a value
live out past the phis (L841, L858, L879), and clang -Os emits `mov $c,
%edi; jmp .LBB0_19` per case. `Target::leaf_fold_at_size` turns it on (m32);
only at -Os, where the jump counts and the move on the path that does not
branch does not.

DEVIATE LEAF-FOLD-TRIAL (owner m32, exit 2027-03-13; measured #9319 2026-11-12: 4 m32 -Os cells smaller (-1..-16 B), none larger; re-measure by 2027-01-14): the fold changes the
registers after it, so a module it folded is assembled again without it
(`driver::trial`) and the smaller object is kept.

## Runs
Phase 1 of the machine phases, after `SharedConstants`, before `SsaSpill`.

## Example
At -Os on a target that enables it, a leaf block holding only a constant and
a jump is removed and the constant is made in the block that branched to it.

```text
p:  cmp x, 7 ; je l    l: v := mov 3 ; jmp j   j: r = phi [l: v]
  becomes
p:  v := mov 3 ; cmp x, 7 ; je j               j: r = phi [p: v]
```
Measured 2026-12-01 by ablation (the pin's value for this id, stamp
4d95b42c51), the pin's minus ours: QB m32 Os whole +97 B (12 modules, none
smaller); vsgcc Os +12 B in 9 cells, clocks equal. Exit 2026-12-21: re-
measured; it goes when the pin's is no worse.
