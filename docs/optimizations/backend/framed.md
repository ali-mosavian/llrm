> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/framed.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/framed.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/framed.rs sha256:7ca4735ac72e1fa6e90b2590dfb85ee3f250fa317f4fc24cd1b11d4c9a09536e -->

# framed

A function's frame laid once it is through the machine phases: its returns
take the arguments back, the frame's registers are saved, and what each
return takes down is made instructions, whose tails are then merged.

All it reads is in `Unframed`, so the builds of a compile's -Os trials
take a function's frame from each other (`Frames`) where that is the same.

## Used by
`assemble::assembled_by`, for each function of a module.

## Example
`mov eax, [bp-4]; ret` with SI saved becomes `mov eax, [bp-8]; pop esi;
leave; ret`.
