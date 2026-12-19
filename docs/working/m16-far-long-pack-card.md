# M16-FAR-LONG-PACK: a `long` made a far pointer is packed and taken apart again (retired)

- Owner: m16-hotloops. Opened 2026-12-16 with #11749, retired 2026-12-17: 2 sites in one function of corpus -Os (about 28 B), under the 3-site bar.
- Repro, `x86_16-dos -Os`:

```c
extern long get(unsigned n);
short __far *keep;
int f(void)
{
    long v = get(0x4000);
    short __far *q;
    unsigned i;
    if (!v) return 0;
    q = (short __far *)v;
    for (i = 0; i < 0x2000; i++) q[i] = 0;
    keep = q;
    return 1;
}
```

- Code: `shl ebx, 16; shrd ebx, edx, 16` (9 B) packs `dx:ax` for the fill block, then `shld edx, ebx, 16; mov edi, ebx` takes it apart for `es` and `di`. Clean (`mov es, dx; rep stosw`) when the null test is on the far pointer, or there is none.
- Cause: SelectionDAGBuilder exports `v` across the null test as one i32 register, and `REP_STOS` takes the whole i32 in `$di`; its selector is cut after the DAG, so no combine sees the pair. Beyond the pin, which has no far pointers.
- Reopen when a corpus has 3 sites.
