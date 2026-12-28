// flags: -O1 | -O2 | -Os
// targets: x86-m16 z80-sdcc
/* Variable-length arrays beside what else a z80 frame holds: an object out of IX's reach, spill slots, the stack arguments of a call, an array in a loop, an alloca aligned past the stack and recursion. An address counted from SP is off by the array's size, and a slot pushed before the array is popped from inside it. */
extern void report(long value);

struct big { char pad[150]; int at; };

__attribute__((noinline)) static int sum(int a, int b, int c, int d, char *p, int n)
{
    int s = a + b * 2 + c * 3 + d * 4;

    while (n--)
        s += *p++;
    return s;
}

__attribute__((noinline)) static long beside(int n, int k, int j)
{
    struct big big;
    char a[n];
    int fixed[3] = {k, j, n};
    int i, q, s = 0;
    long total = 0;

    big.at = k * 7;
    big.pad[0] = 1;
    for (i = 0; i < n; i++) {
        char b[i + 1];

        for (q = 0; q <= i; q++)
            b[q] = (char)(q + i);
        a[i] = (char)(i * 3);
        s += sum(i, k, j, n, b, i + 1);
        total += big.at + fixed[i % 3];
    }
    s += sum(k, big.at, big.pad[0], fixed[2], a, n);
    return total * 1000 + s;
}

__attribute__((noinline)) static unsigned aligned(int n)
{
    char *p = __builtin_alloca_with_align(n, 256);
    unsigned s = 0;
    int i;

    for (i = 0; i < n; i++)
        p[i] = (char)i;
    for (i = 0; i < n; i++)
        s += p[i];
    return s * 32 + ((unsigned)p & 31);
}

__attribute__((noinline)) static int nested(int n)
{
    char a[n + 1];
    int i;

    if (!n)
        return 1;
    for (i = 0; i <= n; i++)
        a[i] = (char)i;
    i = nested(n - 1);
    return i + a[n];
}

int main(void)
{
    int i;

    for (i = 1; i < 12; i += 3) {
        report(beside(i, i + 2, i * 5));
        report(aligned(i + 9));
        report(nested(i));
    }
    return 0;
}
