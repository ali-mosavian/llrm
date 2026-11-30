// flags: -O0 | -O1 | -O2 | -Os
/* clang zeroes a compound literal with llvm.memset.p0.i64 on every target; on m68k the library call took the 64-bit size as two words,
   memset read the high one, 0, and cleared nothing (QB's symb_new at -O0: every unit test crashed). */
extern void report(long value);

struct table {
    long first;
    long cells[60];
    long last;
};

/* Leaves nonzero bytes where make's temporary will lie: a fresh stack is zeros and hid the uncleared one. */
static void dirty(void)
{
    volatile long junk[80];
    for (int i = 0; i < 80; i++)
        junk[i] = -1 - i;
}

static void make(struct table *t, long first) { *t = (struct table){.first = first}; }

static long sum(const struct table *t)
{
    long s = t->first + t->last;
    for (int i = 0; i < 60; i++)
        s += t->cells[i];
    return s;
}

int main(void)
{
    struct table t;
    for (int i = 0; i < 60; i++)
        t.cells[i] = i + 1;
    t.last = 1000;
    dirty();
    make(&t, 7);
    report(sum(&t));
    report(t.last);
    return 0;
}
