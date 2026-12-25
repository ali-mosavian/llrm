> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/combiner.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/combiner.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/combiner.rs sha256:0b3937d685490b5ddd4944ef93fb0d9a2f840e7fac722766c3b82f2887182ecb -->

# combiner

A chain of one integer operation rebuilt so the operand that arrives last
joins last: LLVM's `MachineCombiner`
([MachineCombiner.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineCombiner.cpp))
with the generic reassociation patterns of `TargetInstrInfo`, the only ones
i486 has.

## How it works
Each block is walked in order. An instruction is a root when it is
`add`, `and`, `or`, `xor` or `imul` on two registers
(`X86InstrInfo::isAssociativeAndCommutative`) with no live flags, and one
of its operands is the result of the same operation (`prev`) that this
root alone reads, also with no live flags, defined in the block
(`getMachineCombinerPatterns`, `isReassociationCandidate`,
`hasReassociableSibling`, `hasReassociableOperands`). With
`B = A op X` and `C = B op Y` the four patterns (`REASSOC_AX_BY`,
`XA_BY`, `AX_YB`, `XA_YB`) say which of `prev`'s operands is `A`; the
alternative is `N = X op Y`, `C = A op N` (`reassociateOps`,
`mustSwapOperands` for the operand order), both placed where the root was.
It replaces the pair when the depth of the new root is smaller than the old
root's (`improvesCriticalPathLen`, `MustReduceDepth`). A value's depth is
the largest `depth + latency` over the values its definition reads
(`getDepth`). A copy takes 0 cycles. A CPU whose pin model states
latencies (x86-64: SandyBridge) takes its `[latency]` rows, `imul` 3 and
a load 5; the others take `defaultDefLatency`, a load 4 and anything else 1
(i486 has no model).

```text
  t1 = a + load        n  = a + b
  t2 = t1 + b    ==>   t2 = n + load     (the load, 4 cycles, joins last)
```

## Example
The unit tests `a_chain_whose_last_operand_arrives_late_is_rebuilt` and
`an_intermediate_two_instructions_read_stays`.

## Runs
On SSA, after `leaopt` and before `phielim` (the pin's `addILPOpts`, after
`MachineSink`), at every -O level but -O0.

## Limits
`preservesResourceLen` is true at once (no scheduling model), and
`reduceRegisterPressure` and the throughput and accumulator patterns are
not X86's.

DEVIATE COMBINER-OS-TRIAL (owner x86, exit 2027-03-10, row
COMBINER-OS-TRIAL): at -Os a pattern is taken only where it inserts fewer
instructions than it deletes, for every pattern on every target: none
shrinks, so none is made. The pin falls back to the critical path there,
which grew x86_64 -Os code (div8_os +7 B) through the allocator's luck with
the new order. A module with a chain so left is assembled again, taking only
the functions that can change, with the rule lifted, and the smaller kept
(`driver::trial`). Measured: -26 B on the 230-EXE gate, -5 B on the QB
worse-sum; compile cost +0.50% over the QB modules at m64 -Os, +0.80% on
comp.c (bar +1.0%, `test_combiner_trial_cost`). Exit: re-measure at every
pin move and on 2026-12-31; closes when the pin's combiner is within 0 B on
the 230-EXE gate, or the aggregate cost passes +1.0%. The pin's allocator
order (row COMBINER-MC-OS-RA) would replace it.

DEVIATE MC1 (owner anyisa, exit 2027-03-24, checked 2026-12-24): the trace
is the block alone. `MachineTraceMetrics`
([updatePhysDepsDownwards](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineTraceMetrics.cpp#L745))
also follows predecessors and every physical register; here only the stack
pointer around calls does, as a chain of `CALL_FRAME_LATENCY` per call, so
two calls arrive in order (still O(n)). A value made outside the block has
depth 0 and the latency of its definition. Calls at depth 0, as the pin,
measured +233 B net (23 cells; x86 O2, Os). Exit: a trace analysis on LIR.

DEVIATE MC3 (owner anyisa, exit 2027-03-24, checked 2026-12-24, card
docs/working/deviation-card-x87-structural-2026-12-24.md): reads of a value
are counted from the operands and phis of the body (`hasOneNonDBGUse`), and
a value's one definition is found in a table made once, not
`MachineRegisterInfo`'s use-def chains. No kill flags exist in LIR, so none
are carried over, and the new instructions copy the old ones' fields except
the operands.
