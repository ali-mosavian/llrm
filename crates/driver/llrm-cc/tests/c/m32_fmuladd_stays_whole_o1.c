// clang contracts `x[i] + r * 2^26` into `llvm.fmuladd`; the pin's LICM keeps it whole, so the product is made in the
// loop. Splitting it first (FMULADD-SPLIT, dropped) cost m32 -O1 97 B and 3.8% instructions.
extern long double x[64];

long bench(int n, int m)
{
    unsigned long t = 0;
    for (int r = 0; r < m; r++)
        for (int i = 0; i < n; i++)
            t = t * 5 + ((unsigned long)(x[i] + r * 67108864.0L) >> 24);
    return (long)t;
}
