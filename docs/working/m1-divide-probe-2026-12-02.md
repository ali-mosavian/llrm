# M1-MUL: a divide-by-constant probe, 2026-12-02

Whether DEVIATE M1-MUL (`cheapest_chain` in `crates/codegen/llrm-codegen/src/backend/arithmetic.rs`, the clock-priced multiply chains) pays on code that divides by constants. The 81 vsgcc kernels do not exercise it (0 of 324 cells differ with it off), so this probe does: seven constant divisions per iteration, 2000 iterations. Harness `crates/target/llrm-x86-m32/vsgcc` (`build.sh`, `harness.py`), variants llrmO1, llrm (O2), llrmO3, llrmOs, 486 clock model (deterministic); the result of the run (1078038990) equals a Python evaluation of the same expression.

Switch from the tip: in `cheapest_chain` return `Ok(None)` for a constant that `combineMul` (`X86ISelLowering.cpp#L51191`) does not decompose (not 3, 5, 9 or 2^n +- 1, times 2^k); rebuild `llrm-cc` and `llrm-llc`; run the harness with that dist and with the unmodified one.

| variant | ins on -> off | clocks on -> off | bytes on -> off |
|---|---|---|---|
| llrmO1 | 151,943 -> 129,954 | 705,570 -> 691,581 | 301 -> 269 |
| llrm (O2) | 151,945 -> 129,956 | 705,573 -> 691,584 | 301 -> 269 |
| llrmO3 | 151,945 -> 129,956 | 705,573 -> 691,584 | 301 -> 269 |
| llrmOs | 94,017 -> 94,017 | 770,012 -> 770,012 | 192 -> 192 |

At -O2 the object has 0 `idiv`, 12 `imul`, 26 `lea` with M1-MUL on and 2 `idiv`, 10 `imul`, 20 `lea` with it off. With it off the code is smaller, has fewer instructions and fewer clocks: the chain pricing does not buy clocks here by the harness's model.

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
