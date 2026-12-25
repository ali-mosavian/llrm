// flags: -O1 | -O2 | -Os
// targets: x86-m64
/* The spill store of an argument that arrives in an SSE register was sunk past the call that writes that register, into the one
   block that reads the slot: `x` was read back as the first call's result, and the sum was 0 (-m64 -O1 to -O3). */
extern void report(long value);

__attribute__((noinline)) double half_more(double a, double b, double c)
{
    return b + 0.5;
}

__attribute__((noinline)) double last(double x, double z, int n)
{
    double t = 0, u = 1, w = half_more(0, z, 0);
    for (int i = 0; i < n; i++) {
        u = t;
        t = half_more(z, x, w);
        if (t > 1e6 || t < -1e6) t = x;
    }
    return w + u;
}

int main(void)
{
    report((long)(last(1.25, -0.75, 5) * 1000));
    return 0;
}
