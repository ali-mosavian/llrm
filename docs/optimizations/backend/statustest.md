> Generated from the `//!` header of [`crates/codegen/llrm-codegen/src/backend/statustest.rs`](https://github.com/ali-mosavian/llrm/blob/main/crates/codegen/llrm-codegen/src/backend/statustest.rs); edit the header, not this file.
<!-- src: crates/codegen/llrm-codegen/src/backend/statustest.rs sha256:9d626086247984070529d65ee4af456cc27e171af291cfcfff400ff19438191f -->

# statustest

An x87 compare read from the status word: `fnstsw ax; test ah, mask; jcc`
for `fnstsw ax; sahf; jcc`. DEVIATE X87-FCMP-AH (owner x86-m32, exit
2027-03-13, re-measure by 2027-01-14, card docs/working/x87-expiry-card.md;
no pin pass: the pin's `SAHF` is kept everywhere; on the 486 `sahf` is 2
clocks, `test r8, imm` 1): one switch with X87-STATUS
(`Profile::tests_status_word`), judged by the 486 clock model; instrs:u does
not see this class. 2026-12-01 ablation: vsgcc m32, 13 of 121 programs
differ at -O1..-O3, off they are +7.8% clocks (geomean; sfm16_float_cmp
+78%) for 138 to 168 B less code; QuickrBasic m32 off is -248/-616/-632 B at
-O1/-O2/-O3. tests/run/c m32, 2026-12-16, off minus on: 7 cells -132 B, on
costs +47 executed instructions and gains at most 170 clk. gcc's
`ix86_expand_fp_compare` makes the same choice; its code is not translated.

## How it works
After `fucom`, `fnstsw ax` puts C0 in bit 0 of `ah`, C2 in bit 2 and C3 in
bit 6; `sahf` copies those into CF, PF and ZF. A condition on one flag, or
on CF and ZF together (`ja`, `jbe`), is one `test ah, mask` and a `je` or
`jne`: `ja` is `test ah, 0x41; je`. A `sahf` followed by exactly one flag
reader, a `jcc`, `setcc` or `cmovcc` of those conditions with nothing
else reading a flag after it, becomes the test. A `sahf` several readers
share (`==` is `je` and `jnp`) stays.

The test is one clock on a 486 (`test r8, imm`) against two for `sahf`, and
two bytes longer: made where the target prices `sahf` above a register-
immediate ALU operation, and not where bytes are held (size; -O1 unless the
target prices it by clocks).

## Example
`fcomp; fnstsw ax; sahf; jbe L` (`x_ld_abs` -O1, 256 executions):

```text
  fnstsw ax                fnstsw ax
  sahf              =>     test ah, 0x41
  jbe L                    jne L
```

## Runs
After allocation, before the peephole optimizer, on a target whose profile
prices `sahf`.
