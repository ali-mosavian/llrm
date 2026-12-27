// flags: -O0 | -O2 | -Os
// A word read, then written, beside a read of the next word: at -O2 the two reads became one vector read placed after
// the write, and the first difference was 0.
extern void report(long value);

static volatile int start[4] = {1, 20, 300, 4000};

__attribute__((noinline)) static void apart(int *restrict d, int *restrict s, int k)
{
    int before = s[1] - k;
    s[1] = k;
    d[2] = before;
    d[3] = s[2] - k;
}

__attribute__((noinline)) static void overlapping(int *restrict d, int *s, int *q, int k)
{
    int before = s[1] - k;
    *q = k;
    d[2] = before;
    d[3] = s[2] - k;
}

int main(void)
{
    int s[4], d[4], i;
    for (i = 0; i < 4; ++i) s[i] = start[i];
    apart(d, s, 7);
    report(d[2]);
    report(d[3]);
    for (i = 0; i < 4; ++i) s[i] = start[i];
    overlapping(d, s, s + 1, 7);
    report(d[2]);
    report(d[3]);
    return 0;
}
