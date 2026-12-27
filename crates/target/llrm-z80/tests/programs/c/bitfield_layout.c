// SDCC keeps a bit-field inside its unit: `b` starts a byte where `a` leaves it too few bits. The .out is SDCC's.
extern void report(long value);

struct bytes {
    unsigned char a : 5;
    unsigned char b : 5;
    unsigned char c : 3;
};

struct words {
    unsigned a : 7;
    unsigned b : 15;
    char last;
};

int main(void)
{
    static struct bytes one;
    static struct words two;
    const unsigned char *at = (const unsigned char *)&one;

    one.b = 31;
    report(sizeof(struct bytes));
    report(at[0]);
    report(at[1]);
    two.b = 0x7fff;
    at = (const unsigned char *)&two;
    report(sizeof(struct words));
    report(at[0]);
    report(at[2]);
    report(at[3]);
    return 0;
}
