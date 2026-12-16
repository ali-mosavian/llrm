> Generated from the `//!` header of [`crates/opt/llrm-transforms/src/combine_icmp_toggle.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/opt/llrm-transforms/src/combine_icmp_toggle.rs); edit the header, not this file.
<!-- src: crates/opt/llrm-transforms/src/combine_icmp_toggle.rs sha256:3d128301d5b00f50a54fd327d35d20c795c25ffb0524d5767bfc4e2a9ecc0a7d -->

# combine_icmp_toggle

A range test over a value that is first moved by one power of two when it
lies in a range: the test sees only the bit, so the select goes.

DEVIATE TOGGLE-RANGE (beyond the pin, which keeps the select): gcc folds
the same shape. Owner arm64-deviate, review 2027-01-14, exit 2027-03-13;
row `TOGGLE-RANGE`.

With `K = 2^m` and the tested interval `S = [b, b + n)`:

- down: `x + select(ult(x - (b+K), n), -(b+K), -b)` is in `S` exactly when
  `(x & ~K)` is, if `S` has bit `m` clear throughout and does not wrap;
- up: the dual with `x | K`, `S` having bit `m` set throughout.

Inside the select's range `x - K == x & ~K`; outside it with bit `m` clear
nothing differs; outside it with bit `m` set both sides are false.

## Example
```text
%t = add i8 %x, -97
%c = icmp ult i8 %t, 26
%s = select i1 %c, i8 -97, i8 -65          %m = and i8 %x, -33
%y = add i8 %s, %x                  ==>    %s = add i8 %m, -65
%r = icmp ult i8 %y, 26                    %r = icmp ult i8 %s, 26
```

## Used by
Named by `combine_compares`.
