# m68k -Os: the modules the whole stack grows, #11203 on top

QB, 126 objects (qb-canonical), -Os, whole bytes, clean dists, one cwd. Base `0286c25f47`; head = #11205 + the tail-merge head
+ the empty-block merge after LSR (#11192) + the early tail duplication (this PR).

| CPU | base | head | net | grown | shrunk |
|---|---|---|---|---|---|
| 68000 | 363,717 | 363,619 | -98 | 21 | 31 |
| 68020 | 358,317 | 358,135 | -182 | 20 | 30 |

This PR alone, over the stack without it: 68000 363,613 -> 363,619 (+6: `fuse.c` +18, `declare.c` +14, `play.c` +2; 6 shrink
-28), 68020 358,131 -> 358,135 (+4: the same three; 7 shrink -30).

With the symbol-`lea` fixes (`symbol_lea_follows_pin`, `from_ssa` value floor) over the stack without this PR (qbbars whole bytes, 125/126 modules): 68000 Os -188 B: `fuse.c` +24, `exec.c` +18, `declare.c` +14 (3 grow, +56), 24 shrink -244; 68020 Os -206 B: `exec.c` +22, `declare.c` +14 (2 grow, +36), 25 shrink -242. `exec.c` is the computed-goto interpreter: its early copies of the dispatch cost bytes at -Os (the pin copies at any size).

Every grown module is `(module, B, cause)`: the measured shape of its changed functions (instructions added, stack operations
added, `bcc.s` turned `bcc.w`, +2 B each). The mechanisms are the rows': `M68K-ECB-AFTER-LSR-OS`, `M68K-OS-OPTSIZE-FOLD`,
`M68K-ETD-OS-GROWERS`.

68000:

- `plat_synth_synth.c` +174: `voice` +180 B (shape: +28 stack ops, +52 instructions); `render` +16 B (branch relaxation, +1 word branch); `voices` +14 B (shape: +6 instructions).
- `core_comp_listing.c` +32: `list_body` +32 B (shape: +12 instructions, +3 word branches).
- `core_comp_fuse.c` +18: `fuse_code` +18 B (shape: +10 instructions).
- `core_vm_stmts.c` +18: `stmt_dim` +18 B (shape: +3 stack ops, +0 instructions).
- `plat_host_ttyin.c` +12: `tty_parse` +12 B (shape: +2 stack ops, +6 instructions).
- `core_comp_suggest.c` +10: `sugg_find` +12 B (shape: +5 stack ops, -2 instructions); `sugg_names` -2 B (shape: -1 instructions).
- `core_vm_chain.c` +8: `chai_chain` +8 B (shape: +4 instructions).
- `core_num_double.c` +6: `dubl_in` +6 B (branch relaxation, +1 word branch).
- `core_vm_flow.c` +6: `flow_handler` +4 B (branch relaxation, +1 word branch); `end_call` +2 B (shape: +0 instructions).
- `core_comp_bind.c` +4: `bind_module` +4 B (shape: +1 instructions).
- `core_comp_import.c` +4: `module_text` +4 B (shape: +2 stack ops, +4 instructions).
- `core_io_qbxfile.c` +4: `qbxf_is` +20 B (shape: +5 instructions); `qbxf_read` +6 B (shape: -4 instructions, +5 word branches).
- `core_mem_alloc.c` +4: `allo_grow` +4 B (branch relaxation, +2 word branches).
- `core_vm_ncall.c` +4: `ncal_call` +4 B (shape: +1 instructions).
- `qbrt_llrm_qb_gpaint.c` +4: `B_PNTC` +4 B (shape: +2 instructions).
- `core_comp_blocks.c` +2: `blok_pair` +2 B (shape: +1 instructions).
- `core_comp_comp.c` +2: `act_print` +4 B (branch relaxation, +2 word branches); `comp_skipdata` -2 B (shape: -1 instructions).
- `core_io_file.c` +2: `file_files` +2 B (shape: +1 instructions).
- `core_io_path.c` +2: `path_norm` +2 B (shape: +1 instructions).
- `core_io_repl.c` +2: `blanks` +2 B (shape: +1 instructions); `declare_program` -2 B (shape: -1 instructions); `run_file` +2 B (shape: +0 instructions).
- `core_vm_system.c` +2: `syst_init` +2 B (shape: +1 instructions).

68020:

- `core_comp_listing.c` +32: `list_body` +32 B (shape: +12 instructions, +3 word branches).
- `qbrt_llrm_qb_gpaint.c` +22: `B_PNTC` +22 B (shape: +7 stack ops, +5 instructions).
- `core_comp_fuse.c` +18: `fuse_code` +18 B (shape: +10 instructions).
- `plat_host_pfpu.c` +16: `pfpu_digits` +16 B (shape: +6 instructions).
- `core_vm_chain.c` +12: `chai_chain` +8 B (shape: +4 instructions); `elem_count` +4 B (shape: +2 instructions).
- `core_vm_stmts.c` +12: `stmt_dim` +12 B (shape: +2 stack ops, -1 instructions).
- `core_vm_flow.c` +6: `flow_handler` +4 B (branch relaxation, +1 word branch); `end_call` +2 B (shape: +0 instructions).
- `plat_host_ttyin.c` +6: `tty_parse` +6 B (shape: +2 stack ops, +5 instructions).
- `core_comp_bind.c` +4: `bind_module` +4 B (shape: +1 instructions).
- `core_comp_import.c` +4: `module_text` +4 B (shape: +2 stack ops, +4 instructions).
- `core_io_qbxfile.c` +4: `qbxf_is` +20 B (shape: +5 instructions); `qbxf_read` +6 B (shape: -4 instructions, +5 word branches).
- `core_mem_alloc.c` +4: `allo_grow` +4 B (branch relaxation, +2 word branches).
- `core_num_double.c` +4: `dubl_in` +4 B (shape: +1 instructions).
- `core_comp_blocks.c` +2: `blok_pair` +2 B (shape: +1 instructions).
- `core_io_file.c` +2: `file_files` +2 B (shape: +1 instructions).
- `core_io_path.c` +2: `path_norm` +2 B (shape: +1 instructions).
- `core_io_repl.c` +2: `blanks` +2 B (shape: +1 instructions); `declare_program` -2 B (shape: -1 instructions); `run_file` +2 B (shape: +0 instructions).
- `core_vm_ncall.c` +2: `ncal_call` -44 B (shape: +4 stack ops, -9 instructions).
- `core_vm_system.c` +2: `syst_init` +2 B (shape: +1 instructions).
- `qbrt_llrm_qb_gdraw.c` +2: `execute` +2 B (branch relaxation, +1 word branch).

Sizes and shapes from `nm -S` and `objdump -d` of the two object sets.
