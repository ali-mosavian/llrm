> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/formlatency.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/formlatency.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/formlatency.rs sha256:d6ea0c27cc58c6f343302fef46f52f5782b1e20143cf11c4a9fee39e86fb1c2c -->

# formlatency

The latency of an instruction from the target description's row for its
form (`[latency]` of `machine/tune/`), for the passes that ask a
scheduling model: `X86CmovConversion` (DEVIATE CMC1) and the
`MachineCombiner` of a CPU whose pin model states latencies.

## Used by
Named by `cmovconversion`, `combiner`.
