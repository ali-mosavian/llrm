// flags: -Os | -O2
// targets: x86-m16
// A dword joined from a long's two words (dx:ax) is at -Os `push hi; push lo; pop r32`: halves that differ catch a
// swapped order, and the far case writes through a long made a far pointer after its null test.
extern void report(long v);
volatile unsigned high = 0x1234, low = 0x5678;
static char cells[4];

__attribute__((noinline)) long join(void)
{
    return (long)((unsigned long)high << 16 | low);
}

__attribute__((noinline)) long far_of(char *p)
{
    return (long)(char __far *)p;
}

int main(void)
{
    long v = join();
    long f;
    report(v + 0x01010101L);
    f = far_of(cells + 1);
    if (f) {
        char __far *q = (char __far *)f;
        q[0] = 7;
    }
    report(cells[1]);
    return 0;
}
