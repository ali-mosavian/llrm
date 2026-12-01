// flags: -O1 | -O2 | -Os
/* Two shifts by two different masked counts that are both needed after one of them was loaded into CL: the scan masks of a fill
   (`0xFF >> (x & 7)` and `0xFF << (7 - (last & 7))`). A head that kept one copy of CL for both shifted the second by the first count. */
extern void report(long value);

typedef struct {
    unsigned first, last;
} Masks;

__attribute__((noinline)) void masks(Masks *m, int x, int last, int back)
{
    m->first = back ? 0xFF << (7 - (x & 7)) & 0xFF : 0xFF >> (x & 7);
    m->last = back ? 0xFF >> (last & 7) : 0xFF << (7 - (last & 7)) & 0xFF;
}

int main(void)
{
    unsigned long sum = 0;
    int x, last, back;

    for (back = 0; back < 2; ++back)
        for (x = 0; x < 16; ++x)
            for (last = 0; last < 16; ++last) {
                Masks m;

                masks(&m, x, last, back);
                sum = (sum * 31 + m.first * 3UL + m.last) & 0xFFFFFFFFUL;
            }
    report((long)((sum ^ 0x80000000ul) - 0x80000000ul));
    return 0;
}
