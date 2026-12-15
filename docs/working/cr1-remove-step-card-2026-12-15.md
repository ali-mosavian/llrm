# CR-1-REMOVE-STEP (2026-12-15)

- Owner: greedy-anyisa. Marker: `ColdReadCopies`, `crates/codegen/llrm-codegen/src/backend/constrain.rs` (DEVIATE CR-1), exit 2027-01-14.
- Done: `tryInstructionSplit` is translated (regionsplit.rs:231), the first half of the exit.
- Open: remove the step and compare the cold narrow-read counter on the 230-EXE Os gate; unchanged = retire the marker.
- Needs: one gate run of a head without the step (build + m16 gate), not run today (cargo held during gates).
