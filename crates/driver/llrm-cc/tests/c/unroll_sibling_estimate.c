/* The six-trip `shift` loop sits in a two-trip `up` loop: unrolling `up` makes a second copy of `shift`, a sibling that
   the loop pass manager runs `indvars` on before the parent's estimate. Run after it (the copy kept the dead-path
   counter of the first), the copy measured 52 and stayed rolled; the pin measures 49 and unrolls it (6 x 49 < 300). */
extern void report(long value);
extern void *memmove(void *dst, const void *src, unsigned long n);
static unsigned char got[70100], want[70100];
static void *(*volatile move)(void *, const void *, unsigned long) = memmove;
static unsigned long sizes[] = {0, 1, 2, 3, 4, 5, 7, 8, 9, 63, 64, 65, 129, 70000};
static void reference_move(unsigned char *dst, const unsigned char *src, unsigned long n)
{
    unsigned long i;
    if (dst <= src || dst >= src + n)
        for (i = 0; i < n; i++)
            dst[i] = src[i];
    else
        for (i = n; i > 0; i--)
            dst[i - 1] = src[i - 1];
}
static void pattern(void)
{
    unsigned long i;
    for (i = 0; i < sizeof got; i++)
        got[i] = want[i] = (unsigned char)(i * 13 + 5);
}
static long same(void)
{
    unsigned long i;
    for (i = 0; i < sizeof got; i++)
        if (got[i] != want[i])
            return 0;
    return 1;
}
int main(void)
{
    long cases = 0;
    unsigned long k, shift, dst_at, src_at, n;
    int up;
    for (k = 0; k < sizeof sizes / sizeof sizes[0]; k++) {
        n = sizes[k];
        for (up = 0; up < 2; up++)
            for (shift = 0; shift <= 5; shift++) {
                dst_at = up ? 8 + shift : 8;
                src_at = up ? 8 : 8 + shift;
                pattern();
                reference_move(want + dst_at, want + src_at, n);
                if (move(got + dst_at, got + src_at, n) != got + dst_at || !same())
                cases++;
            }
        for (shift = 0; shift < 4; shift++) {
        }
    }
    report(cases);
}