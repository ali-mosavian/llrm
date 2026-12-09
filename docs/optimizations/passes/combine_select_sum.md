> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/combine_select_sum.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/combine_select_sum.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/combine_select_sum.rs sha256:7ae668bebacc6bb2e5c0295d6a0fae2d7d6ab92db265989e2eb91f08a6362434 -->

# combine_select_sum

A sum of `select`s with constant arms and `zext`s of `i1`, merged by the
condition they read.

DEVIATE SELECT-SUM (owner m68k, exit 2026-12-31): the pin has no such fold.
`SimplifySelectsFeedingBinaryOp` needs two selects of one condition as the
two operands of one binary operator, which an add chain never gives it.
`(a<b) + 2*(a<=b) + 4*(a>b) + 8*(a>=b)` stays eight terms in the pin;
gcc adds one constant per outcome of the compare.

## How it works
At an `add`, `fold_select_sum` reads the one-use `add` chain under it
(at most `LEAVES` leaves). A leaf is a one-use `select c, K1, K2`,
`zext c` or `sext c`. Leaves of one `icmp` pair (either operand order,
one signedness) read the pair's three outcomes (less, equal, greater): the
group's value per outcome is the sum of its leaves', and the group is one
or two selects over compares the leaves already made. Leaves of one other
condition become one select. The chain is rebuilt from what was not merged
and the merged values.

## Example
```text
%p = icmp ult i32 %a, %b        %p = icmp ult i32 %a, %b
%q = icmp ugt i32 %a, %b        %q = icmp ugt i32 %a, %b
%x = zext i1 %p to i32          %i = select i1 %q, i32 12, i32 10
%y = select i1 %q, i32 4, i32 0 ==>  %s = select i1 %p, i32 3, i32 %i
%z = select i1 %p, i32 0, i32 8
%s1 = add i32 %x, %y
%s = add i32 %s1, %z
```

## Used by
Named by `combine_addsub`.
