// flags: -O2
// targets: x86-m64
/* A long double narrowed into a store under FENV_ACCESS (QuickrBasic pfpu_dfn: `*out = (double)r`) is one fst, not fstp to a slot, a reload into xmm0
   and a movsd. The bits stored are the fptrunc's: 0.1 rounds, 1e400 overflows to infinity, 1e-320 is a denormal, 1e-5000 flushes to zero, -0.0 keeps
   its sign, and a float narrowing rounds twice as large as a double does. */
#pragma STDC FENV_ACCESS ON
extern void report(long value);

static void __attribute__((noinline)) store(long double x, double *out) { *out = (double)x; }
static void __attribute__((noinline)) store_float(long double x, float *out) { *out = (float)x; }

static long bits(double d)
{
    long b;
    __builtin_memcpy(&b, &d, sizeof b);
    return b;
}
static long bits_float(float f)
{
    int b;
    __builtin_memcpy(&b, &f, sizeof b);
    return b;
}

int main(void)
{
    const long double in[] = {0.1L, 1e400L, 1e-320L, 1e-5000L, -0.0L, 1.5L, 3.14159265358979323846264338327950288L};
    for (int at = 0; at < 7; at++) {
        double d = 1;
        float f = 1;
        store(in[at], &d);
        store_float(in[at], &f);
        report(bits(d));
        report(bits_float(f));
    }
    return 0;
}
