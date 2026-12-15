# FREESTANDING-MEM: measure by 2026-12-27 (2026-12-15)

Owner anyisa. `simplifylibcalls.rs` keeps `memcpy`, `memmove`, `memset` and `memcmp` folded in a function marked `no-builtins`, as GCC's `-ffreestanding` does; the pin's `no-builtins` turns them off. The marker records one program and no number: QuickrBasic `os.c` `llrm_os_find_next` is `ldr; b` in GCC and `bl memcpy` with a frame under clang.

Exit 2026-12-31. By 2026-12-27: the QB `.text` bytes of the 126 canonical modules with and without the deviation (m64, m32, arm64, -Os), recorded in a row; if no module moves, the deviation is retired by deleting `freestanding_mem` and its test.
