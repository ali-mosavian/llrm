// flags: -O2 -march=i486 | -Os -march=i486 | -O2 -march=i486 -m32 | -Os -march=i486 -m32
/* Stack arrays of odd sizes cleared to their end, whole or from an offset: the arrays beside them keep their bytes. */
extern void report(long value);
char *volatile sink;
static short sum(const char *p, short n) { short i, s = 0; for (i = 0; i < n; ++i) s += p[i]; return s; }
static void mark(char *p, short n, char v) { short i; for (i = 0; i < n; ++i) p[i] = v; sink = p; }
short whole(short at)
{
    char before[5], a[101], after[3];
    short i;
    mark(before, 5, 7);
    mark(after, 3, 9);
    for (i = 0; i < 101; ++i) a[i] = 0;
    a[at] = 1;
    sink = a;
    return sum(before, 5) * 100 + sum(after, 3) + sum(a, 101);
}
short from_offset(short at)
{
    char before[7], a[79], after[7];
    short i;
    mark(before, 7, 3);
    mark(after, 7, 5);
    mark(a, 79, 1);
    for (i = 8; i < 79; ++i) a[i] = 0;
    a[at] += 2;
    sink = a;
    return sum(before, 7) * 100 + sum(after, 7) * 10 + sum(a, 79);
}
short twice(short n)
{
    char before[3], a[7], after[1];
    short i, s = 0;
    mark(before, 3, 4);
    mark(after, 1, 6);
    while (n-- > 0) {
        for (i = 0; i < 7; ++i) a[i] = 0;
        a[n % 7] = 1;
        sink = a;
        s += sum(a, 7);
    }
    return sum(before, 3) * 100 + sum(after, 1) * 10 + s;
}
int main(void)
{
    report(whole(0)); report(whole(100));
    report(from_offset(3)); report(from_offset(78));
    report(twice(9));
    return 0;
}
