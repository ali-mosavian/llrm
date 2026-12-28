// Objects asked to be aligned to 2, 4 and 8, an odd-sized one before each, and
// a struct member: a bit for each that is not.
char odd1[3] = {1};
__attribute__((aligned(2))) char data2[3] = {1};
__attribute__((aligned(4))) char data4[3] = {1};
char odd2[3];
__attribute__((aligned(8))) char bss8[5];
__attribute__((aligned(2))) char bss2[3];
struct {
    char odd;
    __attribute__((aligned(4))) char member[3];
} record = {1};
// honouring the member leaves bit-fields packed across bytes, and a zero-width
// one still ends the byte
_Static_assert(sizeof(struct { unsigned a : 5, b : 14, c : 4; }) == 3, "a bit-field was padded");
_Static_assert(sizeof(struct { unsigned a : 3, : 0, b : 3; }) == 2, "a zero-width bit-field was ignored");
const char odd3[3] = {1};
__attribute__((aligned(4))) const char const4[5] = {1};

// volatile: the address as it is, not what the compiler knows of it
static volatile unsigned seen;
static unsigned low(const volatile void *p, unsigned mask)
{
    seen = (unsigned)p;
    return (seen & mask) != 0;
}

__attribute__((noinline)) static unsigned locals(unsigned char depth)
{
    char odd[3];
    __attribute__((aligned(2))) char two[3];
    __attribute__((aligned(4))) char four[5];

    low(odd, 0);
    return low(two, 1) | low(four, 3) | (depth ? locals(depth - 1) : 0);
}

int main(void)
{
    return low(data2, 1) | low(data4, 3) << 1 | low(bss8, 7) << 2 | low(bss2, 1) << 3 | low(const4, 3) << 4 | locals(3) << 5
         | (low(record.member, 3) | (sizeof record != 8)) << 6;
}
