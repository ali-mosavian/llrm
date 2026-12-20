# A Watcom float libcall saves ECX and EDX

- Owner: x87. Opened 2026-12-20. Decide by 2027-01-14.
- Shape: under `-mabi=watcom` on DOS, the call the legalizer makes for `llvm.tan` (and the other float routines of `crates/codegen/llrm-sdag/src/actions.rs`) saves and restores ECX and EDX (CX and DX at m16) around `call tan_`; a source call of `tan` does not. Symbol and pops are equal (`crates/driver/llrm-cc/tests/x87_float_libcalls.rs`).
- Cost: 4 bytes and 4 instructions per call site; correct code.
- Measure to take: the register mask of both calls in the DAG dump (`LLRM_DAGDUMP=all`), then the pass that adds the saves.
