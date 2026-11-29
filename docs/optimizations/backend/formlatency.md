> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/formlatency.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/formlatency.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/formlatency.rs sha256:d686179fd42d7c86818e251bbd852c9d5e09b5b37567202ab96d45cf67a1f2fd -->

# formlatency

The latency of an instruction from the target description's row for its
form (`[latency]` of `machine/tune/`), for the passes that ask a
scheduling model: `X86CmovConversion` (DEVIATE CMC1) and the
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
Named by `cmovconversion`, `combiner`.
