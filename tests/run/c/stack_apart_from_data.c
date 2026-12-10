// flags: -O1 -mno-stack-is-data -mabi=regparm3 | -O2 -mno-stack-is-data -mabi=regparm3 | -Os -mno-stack-is-data -mabi=regparm3
// link: stack_apart_from_data.asm
// targets: x86-m16
// Called with SS apart from DS, as from an interrupt handler: an indexed local has to be written where a constant
// offset reads it. A realigned frame reached its indexed locals through DS (`aligned` printed 1 for 12).
extern void report(long value);

__attribute__((noinline)) int plain(int i)
{
    int a[8];
    a[3] = 1;
    a[i] = 12;
    return a[3];
}

__attribute__((noinline)) int aligned(int i)
{
    __attribute__((aligned(16))) int a[8];
    a[3] = 1;
    a[i] = 12;
    return a[3];
}

/* stack_apart_from_data.asm: calls `probe` on a stack outside the data group. */
int elsewhere(int i);

int probe(int i) { return plain(i) * 100 + aligned(i); }

volatile int three = 3;

int main(void)
{
    report(elsewhere(three));
    return 0;
}
