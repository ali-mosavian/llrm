> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/slplookahead.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/slplookahead.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/slplookahead.rs sha256:704c31171f0a7fdc90245bd27a1f5599025ca0917d34136780f4d169b341fe6b -->

# slplookahead

How well two operands would stand in neighbouring lanes of one vector:
`LookAheadHeuristics` (`getShallowScore` l.1119, `getScoreAtLevelRec`
l.1317).

## Example

The second lane adds the two products the other way round. Both are
`fmul`; only the loads below them say which goes in which column:

```text
r[0] = p[0]*3 + q[0]*5
r[1] = q[1]*5 + p[1]*3
;  =>  load <2> p, load <2> q, and no gather
```

DEVIATE SLP9 (owner midend, exit 2027-03-31): masked gathers, legal on no
baseline target, score as they do where illegal. Exit: a target that has
them.

## Used by
Named by `slpcompatibility`, `slptree`.
