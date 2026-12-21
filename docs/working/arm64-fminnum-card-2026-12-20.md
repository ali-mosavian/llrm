# arm64 calls fmin where the pin selects fminnm

- Owner: arm64. Opened 2026-12-20. Decide by 2027-01-14.
- Shape: `llvm.minnum`/`llvm.maxnum` on arm64 call `fmin`/`fmax`; the pin's llc selects `fminnm`/`fmaxnm` (FMINNUM and FMAXNUM are Legal on AArch64).
- Cause: `pin_opcode` in `crates/codegen/llrm-codegen/src/backend/selectiondag/dagisel_adapter.rs` maps `ISD::FMinNum`/`FMaxNum` to no pin opcode, and the generated `isd` ids of `crates/backend/llrm-dagisel` have no FMINNUM; arm64 keeps the default Expand.
- Cost: a call per site; correct code.
- Test to extend: `crates/driver/llrm-cc/tests/fmin_fmax.rs`.
