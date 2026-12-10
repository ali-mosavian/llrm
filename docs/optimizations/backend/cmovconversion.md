> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/cmovconversion.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/cmovconversion.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/cmovconversion.rs sha256:47b4ed4541d48ad119e39fb608cdae8b6c23ec73f980dc39f0ccefb93223c679 -->

# cmovconversion

Conditional moves turned into branches where that is faster: LLVM's
`X86CmovConversion`
([X86CmovConversion.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86CmovConversion.cpp)).

## How it works
A group is consecutive `cmovcc` in a block that read the same flags and
test one condition or its opposite (`collect_candidates`). Every group with
a load is converted, anywhere (`ForceMemOperand`: a `cmov` makes the load
wait for the condition). In each innermost loop the other groups are
converted when the loop's critical path shrinks enough and every `cmov`
waits longer for its condition than for its likelier value
(`profitable_groups`). A conversion is a diamond: the block ends in a
`jcc` over a block holding the loads, and the join starts with a phi per
`cmov` (`convert_group`).

```text
  b:  flags := cmp ...                  b:     flags := cmp ...
      v := cmovne f, t            =>           jne join   ; jmp skip
      rest                          skip: (loads)
                                    join:  v := phi [f, skip], [t, b]
                                           rest
```

## Example
The unit tests `a_cmov_of_a_load_in_a_loop_is_a_branch` and
`a_register_cmov_outside_a_loop_stays`.

## Runs
On SSA, after `combiner` and before `machinelicm` (the pin's `addILPOpts`),
at every -O level but -O0.

## Limits
The latency of an instruction is the target description's row for its
form (`form_of`), which holds the pin's SandyBridge scheduling-model figure
(`X86SchedSandyBridge.td`, cited per row): a copy takes 1 (`COPY` is
`WriteMove`, :116), `cmova`/`cmovbe` 3 (:1209), `idiv` 25 (:160). The
misprediction penalty is the target's `mispredict_penalty`; with none
stated only the load groups convert. A cmov whose result a 64-bit reader
takes (`SUBREG_TO_REG` in the pin) is skipped (`relies_on_zero_extension`):
the LIR has no `SUBREG_TO_REG`, a reader wider than 4 bytes is the same
test (switching the rule off changed 0 of 1,504 objects, 2026-12-10).

The depth walk keeps the pin's two def maps: virtual registers (SSA values)
and physical ones, including the flags, cleared per block. A call reads and
writes the stack pointer and the registers it delivers, as does
`ADJCALLSTACKDOWN`/`UP`, so the calls of a block chain.

Not ported: the unpredictable flag (`MIFlag::Unpredictable`, which nothing
sets here), and the debug-instruction numbers (`setDebugInstrNum`).
