> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/datagroup.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/datagroup.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/datagroup.rs sha256:632ba07bc1b58ec256cced2e68f598c970b9acb3e2ff688c1627ce975ddb70a3 -->

# datagroup

Make the data segment register a fourth selector register where the
stack lives in the data group.

## How it works
When the stack segment reaches the same memory as the data segment, an
access to the data group can name the stack segment instead (`ss:`).
The data segment register is then free to hold a far-pointer selector
between the points that need it to hold the data group
(`target::needs_data_group`: calls, returns, traps, opaque
instructions, x87 and string instructions). Allocation may place a
selector there. This pass makes the rest of the body agree.

`restored` runs a forward analysis, "the register may hold something
else", over the allocated body. A write to the register sets it. It
stays set across blocks to every successor.

```text
  mov  ds, bx            ; DS now a selector       dirty
  mov  ax, [si]          ; a data cell      =>     mov ax, ss:[si]
  les  di, [var]         ; data cell        =>     les di, ss:[var]
  call f                 ; needs DS = data  =>     mov ds, ss   (restore)
                                                   call f
```

Where it is set, each memory operand that would take its segment from
the data segment register is prefixed with the stack segment. That means
an operand with no segment of its own, in a segment, external or
literal space, whose base is not itself the frame or stack register
(those select the stack segment already). Immediately before an
instruction that needs the data group the register is reloaded from the
stack segment register and the flag clears. A block with no successor
that leaves with the flag set restores before its jump or return.

Nothing is done when the target has no stack-segment route
(`Segments::through` is none) or when the body writes no data segment
register. `names_data_segment` tells allocation to leave the register
alone when the body already names it, since such a body manages DS
itself, and then `data_free` is false here.

The runtime's interrupt handlers load their own data segment, so a value
held in DS is safe from them.

`GroupFromRegister` is the other direction, at size: where a body never
writes the data segment register, the register is a shorter name for the
group than its constant, which takes two bytes and a relocation.

```text
  push DGROUP; pop es   4 B     =>     push ds; pop es   2 B
  mov  ax, DGROUP       3 B     =>     mov  ax, ds       2 B
  push DGROUP           3 B     =>     push ds           1 B
```

It runs after the passes that share or hoist loads of the constant, so
they see one value. At speed the constant stays: a push of a segment
register is 3 clocks on a 486 and of a constant 1.

## Example
`s[i + 80] = s[i]`, counted down, over a near array at m16 -Os: the string
move is preceded by `push ds; pop es`.

## Used by
Register allocation (`allocate.rs`): `names_data_segment` before it,
`restored` on the allocated body it keeps. The machine phases (`flow.rs`):
`GroupFromRegister`.

## See also
`-m[no-]stack-is-data`; `crate::backend`
