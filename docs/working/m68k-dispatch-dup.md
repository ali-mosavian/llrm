# m68k computed-jump copies (QB `exec_loop`)

Pin: d1106deb71cc. A computed-goto interpreter reaches one dispatch block from every handler; the pin copies it back into each handler, so each ends in its own `jmp`.

## Order in the pin

1. LSR, then CodeGenPrepare's empty-block merge (TargetPassConfig.cpp#L874, #L1113): the latch LSR's loop-simplify made is merged away before isel (#11192).
2. Early tail duplication, pre-RA: refuses the dispatch block of `exec_loop` (more than 16 predecessors and successors, with phis; TailDuplicator.cpp#L673).
3. Branch folder after allocation: `exec_loop` 224 predecessors of the dispatch block become 34.
4. Tail duplication after allocation: a block ending in a computed jump with successors may hold 10 instructions (#L617; the 20 of `tail-dup-indirect-size` is the pre-RA cap, #L608). The pass runs until a run copies nothing (TailDuplication.cpp#L98). 94 `jmp` blocks after it, 98 in the object.

## What m68k does

- `tail_duplicate_computed_jumps` (spike-mf `taildup.rs`) is step 4. At -Os it is off (DEVIATE DISPATCH-DUP-OS: QB `exec.c` +2,604 B at 68020, +2,880 B at 68000).
- Early tail duplication is the shared pass, through `tolir::host_ssa_with`; `Target::is_indirect_jump` names the table jumps (`JMP32j`, `JMP32kw`).
- Branch folding read a table jump as a block with no successors and tail-merged the copies back (`Mf::edges`, tailmerge.rs). The pin's `indirectbr` block has every target as a successor, and `analyzeBranch` fails on it, so it is never merged.

## Open

`exec_loop`: 117 `jmp` against the pin's 98. The dispatch block has 223 predecessors before the fold (pin 224) and 73 after (pin 34). In ours, 8 identical `ADDQ #1,%d?; bra` blocks stay unmerged; why the pin merges more is not found.

## Check

```
llc -mtriple=m68k-unknown-linux-gnu -mcpu=M68020 -O1 X.ll -o - | grep -c jmp
```
`crates/target/llrm-m68k/tests/all/dispatch_copies.rs` holds 3, 6 and 12 handlers; the pin gives 4, 7 and 13.
