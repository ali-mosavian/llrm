# EMIT-ATTRS-SAME-INLINING: seven functions the bcmp attrs changed are not shown pin-equal (card, owner m64, decision 2027-01-14)

TL;DR: `simplifylibcalls::emit` gives the new `bcmp`/`memcmp` the attributes the pin infers; QB m64 -Os grew +33 B net (suggest +6, declare +16, funcs +8, bind +4, using -1). `decl_sametype` is pin-equal (the pin's LICM hoists the same load). The other seven changed functions (`sugg_find`, `sugg_names`, `sugg_known`, `decl_dimlist`, `bind_module`, `bind_procs`, `func_instr`) are neither shown pin-equal nor wrong: the pin inlines them differently, so load counts do not compare.

## Test
Hold the inlining equal, then compare what is left.
1. The pin's IR after its inliner only: `clang -Os -Xclang -disable-llvm-passes` the unit, then `opt -passes='cgscc(inline)'` (pin `opt`), one file per QB unit (suggest.c, declare.c, funcs.c, bind.c; m64 -Os).
2. Feed that IR to the pin's remaining pipeline (`opt` to the end, `llc`) and to ours (llrm-opt then llrm-x86-llc) on the base dist and on the head dist (base = the tip before the emit-attrs change, head = with it).
3. Per function: loads, blocks, bytes for pin / ours-base / ours-head; first differing pass by `--dump` against the pin's `-print-after-all`.
Read: a function where ours-head moves toward the pin from the same IR is pin-equal; one that moves away is a row (the later choice is ours alone).

## Not done
- No per-function first differing pass for the seven (the dump alignment broke on the outlined `pipeline.body` names).
- No bytes read of `using.c` (-1 B).

Decision 2027-01-14: close each function as pin-equal or open its own row.
