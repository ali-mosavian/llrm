> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/dataorder.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/dataorder.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/dataorder.rs sha256:1342a0ccc7c07617b718a79216767e6e8ce0aed0c8d5564c2eda9bb65de1ecd4 -->

# dataorder

The default data segment laid down for the last time.

## How it works
Items come in the order the module has them. Where size is preferred they go
widest first (`llrm_mir::image::size_first`), and each is raised to the
alignment it takes where that is free (`DataLayout::free_padding`) at the
offset it lands on. Assembly lays down an LLVM IR module's `.data`; the
driver lays a frontend's out again (`driver::data`), where the offsets are
only known.

## Example
At -Os `short s = 1; float f = 2.5f;` stores `_f` first, on a dword offset
at no cost, then `_s`; in module order `_s` came first and `_f` sat at
offset 2, where aligning it to 4 is never free.

```text
  _f label byte      db 000h,000h,020h,040h
  _s label byte      db 001h,000h
```

## Used by
`assemble.rs` and `driver/data.rs`.
