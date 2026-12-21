# `intrinsic_attrs.rs` hand-edited while its generator fails

- Owner: x87. Opened 2026-12-21. Fix after R3 (its own head), unless w12/tools has it.
- Failure: `tools/intrinsics/gen.py` stops at 355b357950 with "not in Intrinsics.td: llvm.aarch64.neon., llvm.wasm.memory.".
- Hand-edited rows in `crates/ir/llrm-mir/src/intrinsic_attrs.rs` (marked `@generated ... do not edit`): `llvm.fma`, `llvm.lround`, `llvm.llround`, `llvm.ldexp`, set 7, type suffix; the count line 133 to 137.
- Exit: the generator runs again and reproduces the file byte for byte.
