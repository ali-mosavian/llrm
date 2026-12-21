// flags: -O1 | -O2 | -Os
// A static read by halves is split into one variable per half. On m68k the halves of its initializer, and of a constant stored
// whole, came out swapped: the split cut them little-endian.
extern void report(long value);

typedef __UINT32_TYPE__ word;
typedef __UINT16_TYPE__ __attribute__((may_alias)) half;
#define HIGH (__BYTE_ORDER__ == __ORDER_BIG_ENDIAN__ ? 0 : 1)
#define LOW (1 - HIGH)

static word counter = 0x11223344u;
static word state = 0x55667788u;

__attribute__((noinline)) void bump(void) {
    ((half *)&counter)[HIGH] += 1;
    ((half *)&counter)[LOW] += 2;
    ((half *)&state)[HIGH] += 1;
    ((half *)&state)[LOW] += 3;
}

__attribute__((noinline)) void reset(void) { state = 0x01020304u; }

__attribute__((noinline)) void show(void) {
    report(((half *)&counter)[HIGH]);
    report(((half *)&counter)[LOW]);
    report(((half *)&state)[HIGH]);
    report(((half *)&state)[LOW]);
}

int main(void) {
    show();
    bump();
    show();
    reset();
    show();
    return 0;
}
