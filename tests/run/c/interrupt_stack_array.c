// flags: -O1 -mabi=regparm3 | -O2 -mabi=regparm3 | -Os -mabi=regparm3 | -O0 -mabi=regparm3
// link: interrupt_stack_array.asm
// targets: x86-m16
// A handler runs on the interrupted program's stack with DS on the data group: its arrays are in SS. A loop's store
// went through a register, so through DS, and the constant read came from SS (`out` printed stack garbage).
extern void report(long value);

volatile int count = 8;
int out;

void __attribute__((__interrupt__)) handler(void *frame)
{
    int a[8];
    int n = count;
    for (int i = 0; i < n; ++i)
        a[i] = i + 10;
    out = a[5];
}

/* interrupt_stack_array.asm: enters `handler` as an interrupt on a stack outside the data group. */
void elsewhere(void);

int main(void)
{
    elsewhere();
    report(out);
    return 0;
}
