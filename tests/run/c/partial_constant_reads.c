// flags: -O1 | -O2 | -Os
// Bytes and halves of constants read through a narrower pointer. The constant folder reads them in the layout's byte order;
// BYTE and HALF count from the most significant end, so every target reports the same.
extern void report(long value);

typedef unsigned char byte;
typedef __UINT16_TYPE__ __attribute__((may_alias)) half;
typedef __UINT32_TYPE__ word;
typedef word __attribute__((may_alias)) any_word;
#define BIG (__BYTE_ORDER__ == __ORDER_BIG_ENDIAN__)
#define BYTE(n) (BIG ? (n) : 3 - (n))
#define HALF(n) (BIG ? (n) : 1 - (n))

static const word table[2] = {0x11223344u, 0x55667788u};
static const struct { byte tag; word value; } record = {1, 0xa1b2c3d4u};
static const byte bytes[4] = {1, 2, 3, 4};

__attribute__((noinline)) int second_byte(void) { return ((const byte *)table)[BYTE(1)]; }
__attribute__((noinline)) int second_word_high(void) { return ((const half *)&table[1])[HALF(0)]; }
__attribute__((noinline)) int first_of_record(void) { return ((const byte *)&record.value)[BYTE(0)]; }
__attribute__((noinline)) word joined(void) { return *(const any_word *)bytes; }
__attribute__((noinline)) static int last(const byte *p) { return p[BYTE(3)]; }

int main(void) {
    report(second_byte());
    report(second_word_high());
    report(first_of_record());
    report((long)(BIG ? joined() : __builtin_bswap32(joined())));
    report(last((const byte *)table));
    return 0;
}
