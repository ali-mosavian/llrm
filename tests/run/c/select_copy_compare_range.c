// flags: -O2 -fno-inline-functions | -O2 -fno-inline-functions -m32
/* The small shapes the 6502's late rules serve: a returned bool select, a word copied between two globals, a 64-bit
   compare, and a range test on a word. Each is a function a program calls; the results are reported. */
extern void report(long value);

unsigned short g1, g2;
static unsigned short count;

static unsigned short __attribute__((noinline)) hit(unsigned short x, unsigned short m) { return (x & m) != 0; }
static void __attribute__((noinline)) copy_word(void) { g1 = g2; }
static unsigned short __attribute__((noinline)) below(long long a, long long b) { return a < b; }
static unsigned short __attribute__((noinline)) in_range(unsigned x) { return x - 5u < 10u; }

int main(void)
{
    unsigned short i;
    for (i = 0; i < 64; i++) {
        g2 = (unsigned short)(i * 1031u);
        copy_word();
        count += hit(g1, 0x0F00) + below((long long)g1 << 20, (long long)g2 << 19) + in_range(i);
        report((long)g1 + count);
    }
    return 0;
}
