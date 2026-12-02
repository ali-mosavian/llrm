# the divide-by-constant price: a divide-by-constant probe, 2026-12-02

> **Correction 2026-12-02.** m32: the old combined switch = M1-only (3-way probe: M1ALL = M1-only exactly); m16: confounded with SD446's `chain_at_speed`, not separated. The 3-way probe (switch at M1's consumers, SD446's fallback, both) is not additive: parts -45,977 ins / +57,339 clocks, both -35,982 / +31,987. Pin on this probe (clang d1106deb71cc, `-m32 -march=i486`): O1/O2/O3 16 `imul`, 0 `lea`, 0 `div`; Os 8 `imul`. Ours at the tip, O2: 12 `imul`, 26 `lea`, 0 `idiv`.

Whether DEVIATE M1-MUL (`cheapest_chain` in `crates/codegen/llrm-codegen/src/backend/arithmetic.rs`, the clock-priced multiply chains) pays on code that divides by constants. The 81 vsgcc kernels do not exercise it (0 of 324 cells differ with it off), so this probe does: seven constant divisions per iteration, 2000 iterations. Harness `crates/target/llrm-x86-m32/vsgcc` (`build.sh`, `harness.py`), variants llrmO1, llrm (O2), llrmO3, llrmOs, 486 clock model (deterministic); the output of the run (1078038990) equals `python3` evaluating the same expression with 32-bit wraparound and C truncating division (`s=(s*1664525+1013904223)%2**32; t=signed(s)>>3; sum+=cdiv(t,1000)+cmod(t,86400)+cdiv(t,100)+cdiv(t,60)+cdiv(t,7)+cdiv(t,1000000)+s//10000`, 2000 iterations).

Switch from the tip: in `cheapest_chain` return `Ok(None)` for a constant that `combineMul` (`X86ISelLowering.cpp#L51191`) does not decompose (not 3, 5, 9 or 2^n +- 1, times 2^k); rebuild `llrm-cc` and `llrm-llc`; run the harness with that dist and with the unmodified one.

Direction: on -> off, "on" is the tip, "off" has the switch.

| variant | ins on -> off | clocks on -> off | bytes on -> off |
|---|---|---|---|
| llrmO1 | 151,943 -> 129,954 | 705,570 -> 691,581 | 301 -> 269 |
| llrm (O2) | 151,945 -> 129,956 | 705,573 -> 691,584 | 301 -> 269 |
| llrmO3 | 151,945 -> 129,956 | 705,573 -> 691,584 | 301 -> 269 |
| llrmOs | 94,017 -> 94,017 | 770,012 -> 770,012 | 192 -> 192 |

At -O2 the object has 0 `idiv`, 12 `imul`, 26 `lea` with M1-MUL on and 2 `idiv`, 10 `imul`, 20 `lea` with it off. With it off the code is smaller, has fewer instructions and fewer clocks: the chain pricing does not buy clocks here by the harness's model. The pricing function is the `product` closure in `div_prices` (`crates/target/llrm-x86-backend/src/dag_function.rs`), which prices the multiply a divide by a constant becomes as the cheaper of `immediate_multiply` and `cheapest_chain`; why the priced choice measures slower is unread.

Probe source (`x_m1_probe.c`, not in the kernel set):

```c
extern void report(long value);
typedef unsigned long u32;
typedef long i32; /* the width these kernels are written for: int is 16 bits at m16 */

long bench_x_m1_probe(i32 n)
{
    u32 s = 7; i32 i; long sum = 0;
    for (i = 0; i < n; ++i) {
        i32 t = (i32)(s = s * 1664525ul + 1013904223ul) >> 3;
        sum += t / 1000 + t % 86400 + t / 100 + t / 60 + t / 7 + t / 1000000 + (long)(s / 10000ul);
    }
    return sum;
}

int main(void)
{
    report(bench_x_m1_probe(2000));
    return 0;
}
```

## Result after the drop
`divide_product_clocks` prices a divide's product with `pin_multiply_clocks`,
the clocks of the chain `combineMul` emits. Objects are byte-identical to the
tip: QB m32 and m64, 126 modules at O1-O3 and Os, 0 differ (A/A 0); x86-m16
`os_bytes`, 231 files, 1,005,647 B both; identity on tests/run/c at m16/m32/m64,
no DIFF. The M1 effect at m32 was the SD446-emitted chain priced where it is
emitted (DEVIATE SD446-MUL).
