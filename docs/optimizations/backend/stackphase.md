> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/stackphase.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/stackphase.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/stackphase.rs sha256:5f18085361b3766908c3560051bc3d336c076279db963f7d67395b09c665e236 -->

# stackphase

Frame slots of a dword or more laid on a dword where a procedure's entry
phase (its SP at entry, modulo a dword) is known: DEVIATE STACK-PHASE (row
M16-STACK-PHASE). A real-mode frame keeps SP even only, and a dword operand
across a dword boundary costs the 486 and the P5 3 clocks
(`Profile::misaligned_dword_clocks`).

## How it works
The start-up calls `main` at a phase the target states
(`Target::start_up_call_phase`). A callee's phase is its caller's less the
bytes the caller holds at the call and the return address, walked over
every call the module makes, a call through a pointer reaching every
procedure whose address is taken. A procedure whose calls disagree, that
no call reaches, or that an interrupt enters, has no phase and keeps its
layout. A public or address-taken procedure takes the phase of its visible
calls: a caller in another module is a guess, and a wrong one costs clocks,
never correctness.

A recursion whose calls step the phase by a slot (each level 2 bytes off
its caller's: frames' `fib`, bintree's `walk`, recchop's `chop`, recpow's
`power`, in C, Nib and both BASIC runtimes) has no phase. The fewest members
of the call cycle whose locals grow by a slot, so that every call inside it
steps by whole dwords, are padded where each member then has a phase and one
holds a dword slot it may lay on a dword (`padded_cycles`). The pad goes in
the `sub sp` already there: no code byte, stack at every level, which the
stack checks count. A cycle no pad makes agree keeps its layout. Mutual
recursion has no corpus case; a unit test holds it.

A frame the BASIC runtime's entry call builds (B$ENRA) is BP and
`Procedure::entry` below the entry SP, which no instruction shows: its
callees' phases count it, and the frame keeps the runtime's layout.

A procedure with a phase has its slots below BP laid again from BP down
(`relayout::rehomed`): a slot with a dword cell, or whose address is taken,
on a dword, the rest on their old parity; the frame grows by a multiple of
a dword, so every call's phase stays as it was.

## Example
`kernel` of `test_stack_phase.py` (x86-m16 bench tests), two `long` locals
in a loop, entered at 0 modulo a dword through its one caller: BP is at 2,
so `[bp-4]` and `[bp-8]` cross a dword on every access, 3 clocks each.

```text
before                            after
  sub sp, 8                         sub sp, 12
  mov dword ptr [bp-4], 0           mov dword ptr [bp-6], 0
  mov dword ptr [bp-8], 1           mov dword ptr [bp-10], 1
  add dword ptr [bp-4], ecx         add dword ptr [bp-6], ecx
```

## Runs
Before the stack checks weigh the frames, where the target states
`start_up_call_phase` and the CPU prices a misaligned dword: in
`assembled_by` (`assemble.rs`) from C's and Nib's `main`, in BASIC's
`assembled` (`driver/basic.rs`) from the module body, at the phase its
runtime enters it (`Target::basic_module_call_phase`).
