/* The harness of the soft-float helper checks: the exit code is whether every CHECK held. */
typedef unsigned long long u64;
typedef unsigned u32;
static int bad;
static long sys3(long n, long a, long b, long c)
{
    register long d0 __asm__("d0") = n, d1 __asm__("d1") = a, d2 __asm__("d2") = b, d3 __asm__("d3") = c;
    __asm__ volatile("trap #0" : "+d"(d0) : "d"(d1), "d"(d2), "d"(d3) : "memory");
    return d0;
}
static void say(const char *s)
{
    int n = 0;
    while (s[n])
        n++;
    sys3(4, 1, (long)s, n);
}
#define CHECK(name, got, want)                                                                                         \
    do {                                                                                                               \
        if ((got) != (want)) {                                                                                         \
            bad++;                                                                                                     \
            say("MISMATCH " name "\n");                                                                                \
        }                                                                                                              \
    } while (0)

int main(void);
void _start(void)
{
    int r = main();
    sys3(1, r, 0, 0);
    for (;;)
        ;
}
