// Objects asked to be aligned, an odd-sized one before each: the low bits of each address, 0 where it is placed.
extern void report(long value);

char odd1[3] = {1};
__attribute__((aligned(2))) char data2[3] = {1};
__attribute__((aligned(4))) char data4[3] = {1};
__attribute__((aligned(4))) char next4[5] = {1};
char odd2[3];
__attribute__((aligned(8))) char bss8[5];
__attribute__((aligned(2))) char bss2[3];
const char odd3[3] = {1};
__attribute__((aligned(256))) const char page[5] = {1};

// asked for on a member, which `-fpack-struct=1` ignored
struct {
    char before;
    __attribute__((aligned(4))) char inside[5];
} member[2];

// volatile: the address as it is, not what the compiler knows of it
static volatile unsigned seen;
__attribute__((noinline)) static unsigned low(const volatile void *p, unsigned mask)
{
    seen = (unsigned)p;
    return seen & mask;
}

__attribute__((noinline)) static unsigned locals(unsigned char depth, char value)
{
    char odd[3];
    __attribute__((aligned(2))) char two[3];
    __attribute__((aligned(8))) char eight[5];
    unsigned wrong;

    low(odd, 0);
    odd[2] = two[2] = eight[4] = value;
    wrong = low(two, 1) | low(eight, 7);
    wrong |= (unsigned)(odd[2] - value) | (unsigned)(two[2] - value) | (unsigned)(eight[4] - value);
    return wrong | (depth ? locals(depth - 1, value + 1) : 0);
}

struct __attribute__((aligned(4))) four {
    char c[5];
};

__attribute__((noinline)) static unsigned by_value(char a, struct four x, char b, struct four y)
{
    return low(&x, 3) | low(&y, 3) | (unsigned)(x.c[4] - a) | (unsigned)(y.c[4] - b);
}

__attribute__((noinline)) static struct four returned(char value)
{
    struct four made;

    made.c[4] = value;
    low(&made, 0);
    return made;
}

int main(void)
{
    struct four one = returned(1), two = returned(2);
    unsigned char i;
    char sum = 0;

    report(low(odd1, 0) | low(odd2, 0) | low(odd3, 0));
    report(low(data2, 1));
    report(low(data4, 3));
    report(low(next4, 3));
    report(low(bss8, 7));
    report(low(bss2, 1));
    report(low(page, 255));
    report(low(member[0].inside, 3) | low(member[1].inside, 3));
    report(locals(3, 1));
    report(by_value(1, one, 2, two));
    // the bytes are where the addresses are, and zeros are cleared
    for (i = 0; i < 5; i++)
        sum += bss8[i] + next4[i] + page[i];
    report(sum);
    return 0;
}
