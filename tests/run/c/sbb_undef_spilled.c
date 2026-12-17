// flags: -O1 | -O2 | -Os
// targets: x86-m16 x86-m32 x86-m64
/* `invert ? -1 : 0` is `sbb r, r` with both reads undef. In a function that spills, the spiller folded it into `sbb [slot], reg`: the slot was never
   written and the source was any register, so the flip mask was stack garbage (QB's PUT PRESET/OR/XOR drew garbage in SCREEN 13 at m32). Each width. */
extern void report(long value);

typedef unsigned char u8;
typedef unsigned short u16;
typedef unsigned int u32;
typedef unsigned long long u64;

static u8 buf[64];
int kind = 1;
unsigned pitch = 8;
u8 *screen = buf;

__attribute__((noinline)) void move(u8 *to, const u8 *from, unsigned count)
{
    for (unsigned i = 0; i < count; i++)
        to[i] = from[i];
}
__attribute__((noinline)) void other(unsigned a, unsigned b, unsigned c, unsigned d, unsigned e)
{
    report(a + b + c + d + e);
}

#define SHAPE(T, NAME)                                                                                                                              \
    __attribute__((noinline)) void run_##NAME(u8 *to, const u8 *from, unsigned count, T flip)                                                       \
    {                                                                                                                                               \
        for (unsigned i = 0; i < count; i++)                                                                                                        \
            to[i] = from[i] ^ (u8)flip;                                                                                                             \
    }                                                                                                                                               \
    __attribute__((noinline)) void put_##NAME(unsigned x, unsigned y, unsigned width, unsigned rows, const u8 *in, unsigned operation,             \
                                              unsigned invert)                                                                                      \
    {                                                                                                                                               \
        unsigned row;                                                                                                                               \
        if (kind == 1) {                                                                                                                            \
            for (row = 0; row < rows; row++, in += width) {                                                                                         \
                if (operation == 0 && !invert)                                                                                                      \
                    move(screen + pitch * (y + row) + x, in, width);                                                                                \
                else                                                                                                                                \
                    run_##NAME(screen + pitch * (y + row) + x, in, width, invert ? (T) - 1 : 0);                                                    \
            }                                                                                                                                       \
        } else {                                                                                                                                    \
            unsigned bits = kind == 2 ? 2 : 1, total = width * bits, bytes = (total + 7) >> 3, shift = x * bits & 7;                              \
            other(rows, bytes, shift, kind != 0, invert ? 4 : operation);                                                                           \
        }                                                                                                                                           \
    }

SHAPE(u8, 8)
SHAPE(u16, 16)
SHAPE(u32, 32)
SHAPE(u64, 64)

static const u8 in[8] = {1, 2, 3, 4, 5, 6, 7, 8};

static void show(void)
{
    long sum = 0;
    for (unsigned i = 0; i < 64; i++) {
        sum += buf[i];
        buf[i] = 0;
    }
    report(sum);
}

#define TRY(NAME)                                                                                                                                   \
    put_##NAME(2, 1, 4, 2, in, 1, 1);                                                                                                               \
    report(buf[10]);                                                                                                                                \
    report(buf[21]);                                                                                                                                \
    show();                                                                                                                                         \
    put_##NAME(2, 1, 4, 2, in, 1, 0);                                                                                                               \
    show();

int main(void)
{
    TRY(8)
    TRY(16)
    TRY(32)
    TRY(64)
    return 0;
}
