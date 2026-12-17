> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/floathome.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/floathome.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/floathome.rs sha256:92934b0ffcc2240dbea5d114b29997d0f4189ab73b545a0260e4149a1725e86f -->

# floathome

A float variable rounded through a cell lives in that cell.

## How it works
A value rounded to its type (BASIC's assignment) is stored to a cell and
loaded again: `fst [c]; v = fld [c]`. A variable carried round a loop is
then a web of values joined by copies (the phi's), and the stack holds it
for the whole loop: one `fld` per assignment, and the `fxch` that move it.
The cell holds the web's value wherever the web is live, so each read loads
the cell instead (`FloatFold` makes that load the reader's memory operand)
and the copies and reloads go: `fadd [c]; fstp [c]` per trip.

A web is homed when

- it has more than one definition (one reload alone is `FloatFold`'s);
- each definition of a member is a copy of a member, a reload of the one
  cell, or an exact value (`fldz`, `fld1`, a float load no wider than the
  cell, or a copy of one), which is stored to the cell where it is made;
- the cell has a fixed address, and nothing writes it while a member is
  live;
- the reloads removed outweigh the reads and stores made, by block
  frequency, in the target's clocks (in bytes where code is built for size).

The cell holds a value an x87 store wrote, never a signalling NaN, so a read
moved to it raises nothing a BASIC handler would see elsewhere.

DEVIATE X87-HOME (owner x87, exit 2027-03-13, review 2027-01-14): the pin
and gcc keep the rounded value on the stack and reload it after each store
(`fstps; flds` per assignment). Reason: m16 -O2 nbody_single ran 36.2% more
instructions with BASIC's rounding than without, 23.4% with the
accumulators homed.

## Example
```text
  loop: fld [v]; fmul [x]           loop: fld [v]; fmul [x]
        faddp st(1)          =>           fadd [c]
        fstp [c]; fld [c]                 fstp [c]
```

## Runs
After `FloatUnhoist`, before `FloatFold` (which folds the loads it makes).
