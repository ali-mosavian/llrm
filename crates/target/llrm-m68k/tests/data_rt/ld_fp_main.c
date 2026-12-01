/* ld_fp.ll (llrm) against the same source built by gcc, and glibc's floorl and sinl underneath both */
#include <string.h>
#include <math.h>
typedef long double ld;
ld ld_fp_use(ld); ld gcc_fp_use(ld);
ld ld_fp_via(ld (*)(ld), ld); ld gcc_fp_via(ld (*)(ld), ld);
ld ld_fp_pass(ld); ld gcc_fp_pass(ld);

static int same(ld a, ld b)
{
    /* the 10 bytes of the value: the pad word is not */
    return memcmp(&a, &b, 2) == 0 && memcmp((char *)&a + 4, (char *)&b + 4, 8) == 0;
}

int main(void)
{
    static const ld xs[] = { 0.5L, -1.25L, 2.75L, 10.0L, -0.0L, 1e10L };
    int bad = 0;
    for (unsigned i = 0; i < sizeof xs / sizeof *xs; i++) {
        ld x = xs[i];
        bad += !same(ld_fp_use(x), gcc_fp_use(x));
        bad += !same(ld_fp_pass(x), x);
        bad += !same(ld_fp_via(gcc_fp_pass, x), x);
        bad += !same(gcc_fp_via(ld_fp_pass, x), x);
        bad += !same(ld_fp_via(floorl, x), floorl(x));
    }
    return bad;
}
