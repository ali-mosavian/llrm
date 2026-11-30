// flags: -O1 | -O2 | -Os
// targets: x86-m16 x86-m32 x86-m64
/* A reserved call area is the frame's lowest bytes. Where the asm kept the frame from being laid out registers first, the
   callee-saved registers were pushed after the locals' `sub`, and each call's argument stored at [esp] (m32 `one`) or
   [rsp] (m64 `seven`, its seventh argument) went over the last one saved: `caller`'s values came back wrong. */
extern void report(long value);

__attribute__((noinline)) int take1(int *p) { return *p + 1; }
__attribute__((noinline)) int take7(int *p, int a, int b, int c, int d, int e, int f)
{
    return *p + 1 + (a ^ b ^ c ^ d ^ e ^ f);
}

__attribute__((noinline)) int one(int n)
{
    int a[4], s = 0, t = n * 3, i;
    for (i = 0; i < 4; i++) {
        a[i] = n + i;
        s += take1(&a[i]) * t;
    }
    __asm__ volatile("nop");
    return s + t;
}

__attribute__((noinline)) int seven(int n)
{
    int a[4], s = 0, t = n * 3, i;
    for (i = 0; i < 4; i++) {
        a[i] = n + i;
        s += take7(&a[i], n, 1, 2, 3, 4, i) * t;
    }
    __asm__ volatile("nop\n\tnop");
    return s + t;
}

__attribute__((noinline)) int opaque(int v) { return v * 7 + 3; }

__attribute__((noinline)) int caller(int k, int (*f)(int))
{
    int x = opaque(k), y = opaque(x), z = opaque(y);
    int r = f(k);
    return r ^ x ^ (y << 1) ^ (z << 2);
}

int main(void)
{
    report(caller(5, one));
    report(caller(5, seven));
    return 0;
}
