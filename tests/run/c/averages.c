// flags: -O2 | -Os
/* The average of two values, rounded down and up, signed and not, at each width: a sum one bit wider than its operands, halved. Every pair of the edge values, against the difference halved. */
extern void report(long value);

typedef signed char s8;
typedef unsigned char u8;
typedef short s16;
typedef unsigned short u16;
typedef __INT32_TYPE__ s32;
typedef __UINT32_TYPE__ u32;
typedef long long s64;

#define EDGES 9
static const u32 edges[EDGES] = {0, 1, 2, 0x7ffffffeUL, 0x7fffffffUL, 0x80000000UL, 0x80000001UL, 0xfffffffeUL, 0xffffffffUL};

#define AVERAGES(T, WIDE) \
    __attribute__((noinline)) static T floor_##T(T a, T b) { return (T)(((WIDE)a + b) >> 1); } \
    __attribute__((noinline)) static T ceil_##T(T a, T b) { return (T)(((WIDE)a + b + 1) >> 1); } \
    static unsigned check_##T(void) \
    { \
        unsigned sum = 0, wrong = 0; \
        int i, j; \
        for (i = 0; i < EDGES; i++) \
            for (j = 0; j < EDGES; j++) { \
                /* The top bits of an edge and its low ones: the edges of T. */ \
                T a = (T)(edges[i] >> (32 - 8 * sizeof(T)) | (edges[i] & 3)); \
                T b = (T)(edges[j] >> (32 - 8 * sizeof(T)) | (edges[j] & 3)); \
                T low = a < b ? a : b, high = a < b ? b : a; \
                u32 apart = (u32)high - (u32)low; \
                T down = (T)((u32)low + (apart >> 1)), up = (T)((u32)low + (apart >> 1) + (apart & 1)); \
                wrong += floor_##T(a, b) != down; \
                wrong += ceil_##T(a, b) != up; \
                sum = (sum * 3 + (u8)floor_##T(a, b) + (u8)ceil_##T(a, b)) & 0x3fff; \
            } \
        report(wrong); \
        return sum; \
    }

AVERAGES(s8, s16)
AVERAGES(u8, u16)
AVERAGES(s16, s32)
AVERAGES(u16, u32)
AVERAGES(s32, s64)
AVERAGES(u32, unsigned long long)

int main(void)
{
    report(check_s8());
    report(check_u8());
    report(check_s16());
    report(check_u16());
    report(check_s32());
    report(check_u32());
    return 0;
}
