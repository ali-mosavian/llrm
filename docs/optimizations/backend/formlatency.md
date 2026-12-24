> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/formlatency.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/formlatency.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/formlatency.rs sha256:7166bd6d50e4663eb6ce234e1b57f5092aafd1feb016329b8af0fab052475654 -->

# formlatency

The latency of an instruction from the target description's row for its
form (`[latency]` of `machine/tune/`), for the passes that ask a
scheduling model: `X86CmovConversion` and the
`MachineCombiner` of a CPU whose pin model states latencies.

## Example
On x86-64 (SandyBridge rows) a register `imul` is `imul_r32`, 3 clocks; a
load into a register is `mov_rm`, 5; a register copy has no row and is 0.

```text
imul v3, v1, v2    -> imul_r32 -> 3
mov  v4, [v5]      -> mov_rm   -> 5
mov  v6, v3        -> (copy)   -> 0
```

## Used by
Named by `cmovconversion`, `combiner`, `schedule`.
