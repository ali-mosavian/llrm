> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/slplookahead.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/slplookahead.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/slplookahead.rs sha256:01559c47fb008c8ea25504cfd895a7707ae1984d177033701860dbe52eb39bed -->

# slplookahead

How well two operands would stand in neighbouring lanes of one vector:
`getSameOpcode` and `LookAheadHeuristics` (`getShallowScore` l.1119,
`getScoreAtLevelRec` l.1317).

## Example

The second lane adds the two products the other way round. Both are
`fmul`; only the loads below them say which goes in which column:

```text
r[0] = p[0]*3 + q[0]*5
r[1] = q[1]*5 + p[1]*3
;  =>  load <2> p, load <2> q, and no gather
```

DEVIATE SLP9 (owner midend, exit 2027-03-31): interchangeable operations
(`BinOpSameOpcodeHelper`, `CmpSamePredicateHelper`) are not one opcode, and
masked gathers, legal on no baseline target, score as they do where illegal.
Measured 2026-12-24 on 1000 generated arm64 modules whose lanes mix `shl`
with `mul` or `add` with `sub`, `or` or `xor`: the pin vectorizes 752, this
283; with one opcode in every lane both make the same code in all 1000.
Exit: port the pin's `SLPCompatibilityAnalysis.h`.

## Used by
Named by `slptree`.
