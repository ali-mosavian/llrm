// flags: -O0 | -O2 | -O3 | -Os
// targets: !int16
// A select whose arm is made on its own path (`x > 65520 ? x - 65521 : x`) and one whose arm reads nothing of the
// other operand (`m == 4 ? 2 : 1` into a shift count, `c > 7 ? y * 3 : x`): both forms give the select's value, over
// the values on either side of each compare.
extern void report(long value);

typedef __UINT32_TYPE__ u32;

static volatile u32 v[] = {0u, 1u, 3u, 4u, 7u, 8u, 19u, 65520u, 65521u, 65522u, 131041u, 0x80000000u, 0xffffffffu};

static u32 reduce(u32 x)
{
    return x > 65520 ? x - 65521 : x;
}

static u32 bits_of(u32 mode, u32 w)
{
    u32 bits = mode == 0x13 ? 8 : mode == 4 ? 2 : 1;
    return (w * bits + 7) / 8;
}

static u32 unrelated(u32 c, u32 x, u32 y)
{
    return c > 7 ? y * 3 : x;
}

int main(void)
{
    int i, j;
    for (i = 0; i < 13; ++i) {
        u32 h = 0;
        for (j = 0; j < 13; ++j)
            h = h * 257u + reduce(v[i]) + bits_of(v[i], v[j]) * 31u + unrelated(v[i], v[j], v[(i + j) % 13]) * 65599u;
        report((long)(int)h);
    }
    return 0;
}
