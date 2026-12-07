> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/functionspecialization.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/functionspecialization.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/functionspecialization.rs sha256:1911f32f28166d54c756662eedf30a58c92e0b0a192742601d3e96d8b10d38dc -->

# functionspecialization

Function specialisation. A translation of LLVM's
[`FunctionSpecialization.cpp`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/IPO/FunctionSpecialization.cpp)
(d1106deb71cc): inside IPSCCP, a function called with a constant for an
argument it was not proven to have is cloned for that constant when the
constant folds enough of the body away to pay for the copy.

## How it works
After the module solve, `FunctionSpecializer::run` takes each candidate
function (a body of at least `funcspec-min-function-size` instructions
that the solve reached) and each call to it that passes a constant for an
overdefined argument. The calls that pass the same constants make one
candidate specialisation, scored by the code size and latency the constants
fold away (`InstCostVisitor`) and by the inlining an indirect call
becoming direct allows. The best `candidates * funcspec-max-clones` are
cloned, their calls redirected, and the solve resumed on the clones with
the argument known.

```text
 f(p, 4) f(q, 4)  ==>  f.specialized.1(p) f.specialized.1(q)   (x = 4 inside)
```

## Example
`define i32 @f(i32 %x, i32 %y)` called as `f(%a, 4)` and `f(%b, 4)` with
`%x` overdefined and `%y` the constant 4: the body folds with `%y` = 4, so
the calls go to `@f.specialized.1(%a)` and `@f.specialized.1(%b)`. The pass
is off here; what the constants save is checked by the unit tests of
[`crate::instcostvisitor`](instcostvisitor.md) against the pin.

## DEVIATEs
None yet; see the module's tests for what is ported.

## See also
- Uses: [`crate::sccpsolver`](sccpsolver.md)
- Used by: [`crate::ipsccp`](ipsccp.md)

## Used by
Named by `ipsccp`.
