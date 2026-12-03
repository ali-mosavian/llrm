# m68k -Os: the modules #11192 grows, with the tail merge beneath

QB, 126 objects (qb-canonical), -Os, whole bytes, clean dists, one cwd. Base `0286c25f47`; head = #11205 + the tail-merge head
(`perf(m68k): fold branch tails at -Os like the pin`) + the empty-block merge after LSR (measured on the same code, before the
tail-merge commit's test, docs and rustfmt).

| CPU | base | head | net | grown | shrunk |
|---|---|---|---|---|---|
| 68000 | 363,717 | 363,613 | -104 | 21 | 28 |
| 68020 | 358,317 | 358,131 | -186 | 20 | 28 |

Every grown module is `(module, B, cause)`. The cause is the measured shape of its changed functions: instructions added,
stack operations (`sp@` loads and stores) added, `bcc.s` turned `bcc.w` (+2 B each). Why the shapes change is the mechanism
of `M68K-ECB-AFTER-LSR-OS`: the pin merges the latch block after LSR (TargetPassConfig.cpp#L874, #L1113), and the
allocation of the blocks that change drifts. The 68000 `qbxfile.c` also inlines `upcase` (`M68K-OS-OPTSIZE-FOLD`).

68000:

- `plat_synth_synth.c` +174: `voice` +180 B (shape: +28 stack ops, +52 instructions); `render` +16 B (branch relaxation, +1 word branch); `voices` +14 B (shape: +6 instructions).
- `core_comp_listing.c` +38: `list_body` +38 B (shape: +13 instructions, +2 word branches).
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
- `core_ui_indent.c` +4: `indt_enter` +4 B (branch relaxation, +2 word branches).
- `core_vm_ncall.c` +4: `ncal_call` +4 B (shape: +1 instructions).
- `qbrt_llrm_qb_gpaint.c` +4: `B_PNTC` +4 B (shape: +2 instructions).
- `core_comp_blocks.c` +2: `blok_pair` +2 B (shape: +1 instructions).
- `core_comp_comp.c` +2: `act_print` +4 B (branch relaxation, +2 word branches); `comp_skipdata` -2 B (shape: -1 instructions).
- `core_io_file.c` +2: `file_files` +2 B (shape: +1 instructions).
- `core_io_path.c` +2: `path_norm` +2 B (shape: +1 instructions).
- `core_io_repl.c` +2: `blanks` +2 B (shape: +1 instructions); `declare_program` -2 B (shape: -1 instructions); `run_file` +2 B (shape: +0 instructions).
- `core_vm_system.c` +2: `syst_init` +2 B (shape: +1 instructions).

68020:

- `core_comp_listing.c` +38: `list_body` +38 B (shape: +13 instructions, +2 word branches).
- `qbrt_llrm_qb_gpaint.c` +22: `B_PNTC` +22 B (shape: +7 stack ops, +5 instructions).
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
- `core_ui_indent.c` +4: `indt_enter` +4 B (branch relaxation, +2 word branches).
- `qbrt_llrm_qb_gdraw.c` +4: `execute` +4 B (branch relaxation, +2 word branches).
- `core_comp_blocks.c` +2: `blok_pair` +2 B (shape: +1 instructions).
- `core_io_file.c` +2: `file_files` +2 B (shape: +1 instructions).
- `core_io_path.c` +2: `path_norm` +2 B (shape: +1 instructions).
- `core_io_repl.c` +2: `blanks` +2 B (shape: +1 instructions); `declare_program` -2 B (shape: -1 instructions); `run_file` +2 B (shape: +0 instructions).
- `core_vm_ncall.c` +2: `ncal_call` -44 B (shape: +4 stack ops, -9 instructions).
- `core_vm_system.c` +2: `syst_init` +2 B (shape: +1 instructions).

Sizes and shapes from `nm -S` and `objdump -d` of the two object sets.
