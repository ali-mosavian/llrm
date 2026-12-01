/* ld_ops.ll (llrm) against the same source built by gcc (gcc_*) and exact answers. */
#include <stdint.h>

typedef long double ld;
void *memcpy(void *to, const void *from, unsigned long n)
{
    volatile unsigned char *t = to;
    for (unsigned long i = 0; i < n; i++)
        t[i] = ((const unsigned char *)from)[i];
    return to;
}
void *memset(void *to, int c, unsigned long n)
{
    volatile unsigned char *t = to;
    for (unsigned long i = 0; i < n; i++)
        t[i] = (unsigned char)c;
    return to;
}
#define DECL(ret, name, args) ret ld_##name args; ret gcc_##name args;
DECL(ld, add, (ld, ld)) DECL(ld, sub, (ld, ld)) DECL(ld, mul, (ld, ld)) DECL(ld, div, (ld, ld))
DECL(ld, neg, (ld)) DECL(ld, abs, (ld)) DECL(ld, sel, (int, ld, ld))
DECL(int, lt, (ld, ld)) DECL(int, le, (ld, ld)) DECL(int, gt, (ld, ld)) DECL(int, ge, (ld, ld))
DECL(int, eq, (ld, ld)) DECL(int, ne, (ld, ld)) DECL(int, uno, (ld, ld))
DECL(int, toi, (ld)) DECL(unsigned, tou, (ld)) DECL(long long, tol, (ld)) DECL(unsigned long long, toul, (ld))
DECL(ld, fromi, (int)) DECL(ld, fromu, (unsigned)) DECL(ld, froml, (long long)) DECL(ld, fromul, (unsigned long long))
DECL(ld, fromd, (double)) DECL(ld, fromf, (float)) DECL(double, tod, (ld)) DECL(float, tof, (ld))
DECL(void, copy, (ld *, const ld *)) DECL(ld, sum, (const ld *, int)) DECL(int, scaled, (void))
DECL(ld, via, (ld (*)(ld, ld), ld, ld))

/* the 12-byte image: sign+exponent, pad, 64-bit mantissa */
typedef struct { uint16_t se, pad; uint32_t hi, lo; } image;

static volatile int failed;
static int step;

static void same(const char *what, ld got, ld want)
{
    image g, w;
    memcpy(&g, &got, 12);
    memcpy(&w, &want, 12);
    step++;
    if (g.se != w.se || g.hi != w.hi || g.lo != w.lo)
        failed = failed ? failed : step;
    (void)what;
}

static void eq(int got, int want)
{
    step++;
    if (got != want)
        failed = failed ? failed : step;
}

/* an operand with garbage in the pad word: gcc's libgcc leaves it so */
static ld dirty(ld x)
{
    image i;
    memcpy(&i, &x, 12);
    i.pad = 0xDEAD;
    memcpy(&x, &i, 12);
    return x;
}

#define ARITH(op, f) same(#op, ld_##f(a, b), gcc_##f(a, b))
#define COMPARE(f) eq(ld_##f(a, b), gcc_##f(a, b)); eq(ld_##f(b, a), gcc_##f(b, a)); eq(ld_##f(a, a), gcc_##f(a, a))

static void with(ld a, ld b)
{
    ARITH(+, add); ARITH(-, sub); ARITH(*, mul); ARITH(/, div);
    COMPARE(lt); COMPARE(le); COMPARE(gt); COMPARE(ge); COMPARE(eq); COMPARE(ne); COMPARE(uno);
    same("neg", ld_neg(a), gcc_neg(a));
    same("abs", ld_abs(a), gcc_abs(a));
    same("sel", ld_sel(1, a, b), a);
    same("sel0", ld_sel(0, a, b), b);
    same("via", ld_via(gcc_add, a, b), gcc_add(a, b));
    same("via2", gcc_via(ld_add, a, b), gcc_add(a, b));
}

int main(void)
{
    static const ld values[] = { 0.0L, 1.5L, -2.25L, 3.0L, 1e30L, -1e-30L, 0.1L, 123456789.987654321L };
    for (unsigned i = 0; i < sizeof values / sizeof *values; i++)
        for (unsigned j = 0; j < sizeof values / sizeof *values; j++) {
            with(values[i], values[j]);
            with(dirty(values[i]), dirty(values[j]));
        }
    /* the product of the report: (int)(1.5L * 10) is 15 */
    eq(ld_scaled(), 15);
    eq(sizeof(ld), 12);
    eq(__alignof__(ld), 2);
    /* conversions */
    static const double ds[] = { 0.0, 1.5, -2.75, 1e100, 4294967295.0, -2147483648.0, 9007199254740993.0 };
    for (unsigned i = 0; i < sizeof ds / sizeof *ds; i++) {
        ld x = ds[i];
        same("fromd", ld_fromd(ds[i]), gcc_fromd(ds[i]));
        same("fromf", ld_fromf((float)ds[i]), gcc_fromf((float)ds[i]));
        eq(ld_tod(x) == ds[i], gcc_tod(x) == ds[i]);
        eq(ld_tof(x) == (float)ds[i], 1);
    }
    static const ld ints[] = { 0.0L, 1.9L, -1.9L, 2147483647.0L, -2147483648.0L, 4294967295.0L, 4294967296.0L, 1e18L, -1e18L, 1.5e19L };
    for (unsigned i = 0; i < sizeof ints / sizeof *ints; i++) {
        ld x = ints[i];
        if (x > -2147483649.0L && x < 2147483648.0L)
            eq(ld_toi(x), gcc_toi(x));
        if (x >= 0 && x < 4294967296.0L)
            eq(ld_tou(x) == gcc_tou(x), 1);
        if (x > -9e18L && x < 9e18L)
            eq(ld_tol(x) == gcc_tol(x), 1);
        if (x >= 0 && x < 1.8e19L)
            eq(ld_toul(x) == gcc_toul(x), 1);
    }
    static const long long ls[] = { 0, 1, -1, 2147483647, -2147483648LL, 4294967295LL, 1LL << 40, -(1LL << 62), 0x7fffffffffffffffLL };
    for (unsigned i = 0; i < sizeof ls / sizeof *ls; i++) {
        same("froml", ld_froml(ls[i]), gcc_froml(ls[i]));
        same("fromul", ld_fromul((unsigned long long)ls[i]), gcc_fromul((unsigned long long)ls[i]));
        same("fromi", ld_fromi((int)ls[i]), gcc_fromi((int)ls[i]));
        same("fromu", ld_fromu((unsigned)ls[i]), gcc_fromu((unsigned)ls[i]));
    }
    /* copy through memory: the value arrives; the pad word is written zero */
    ld to, from = dirty(1.5L);
    memset(&to, 0xAA, sizeof to);
    ld_copy(&to, &from);
    same("copy", to, 1.5L);
    eq(((image *)&to)->pad, 0);
    /* sum */
    static const ld arr[] = { 1.5L, 2.25L, -0.75L, 1e10L };
    for (int n = 0; n <= 4; n++)
        same("sum", ld_sum(arr, n), gcc_sum(arr, n));
    return failed;
}
static long sys3(long n, long a, long b, long c)
{
    register long d0 __asm__("d0") = n, d1 __asm__("d1") = a, d2 __asm__("d2") = b, d3 __asm__("d3") = c;
    __asm__ volatile("trap #0" : "+d"(d0) : "d"(d1), "d"(d2), "d"(d3) : "memory");
    return d0;
}
void _start(void)
{
    sys3(1, main(), 0, 0);
    for (;;)
        ;
}
