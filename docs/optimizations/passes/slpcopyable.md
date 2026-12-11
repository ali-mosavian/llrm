> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/slpcopyable.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/slpcopyable.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/slpcopyable.rs sha256:b5cf8cd834da3a665e22dff6ab1cab9341b9d6ad4ef8a3dc725327c2a14ed102 -->

# slpcopyable

`SLPVectorizer`'s copyable elements: a bundle whose lanes are not all one
operation is still one vector operation when the lanes that are another
value stand as `value op identity` (the idempotent operand), and the scalar
of such a lane stays.

## How it works
`buildInstructionsState` (l.11087) first asks `getSameOpcode`; where the
lanes differ and `VectorizeCopyableElements` holds,
`findAndSetMainInstruction` (l.10479) picks the operation most lanes are,
among the `isSupportedOpcode` ones (l.10451), and every lane that is not
that operation is a copyable
element (`InstructionsState::isCopyableElement`,
`SLPCompatibilityAnalysis.cpp` l.546). A copyable lane reads `(value,
identity)`: `getBinOpIdentity` (`ConstantExpr`), 0 for add, sub, or, xor and
the shifts, 1 for mul and the divides, all-ones for and.

## Runs
Under `slptree`, where a bundle's lanes are not one opcode.

## Used by
`slptree`.

## Example
The lanes `[%ld, %a + %b, %c + %d, %e + %f]` are one `add`, lane 0 reading
`(%ld, 0)`.

```text
[load, add, add, add]  =>  add <4 x i32> [%ld, %a, %c, %e], [0, %b, %d, %f]
```
