/* Shuffles that keep every 2nd, 4th or 8th lane of 128-bit integer vectors, by
 * the input's known bits (pack) or not (mask, then pack). Each result lane is
 * compared with the scalar pick; prints "ok" or the first wrong case. */
#include <stdio.h>
typedef signed char s8x16 __attribute__((vector_size(16)));
typedef short s16x8 __attribute__((vector_size(16)));
typedef int s32x4 __attribute__((vector_size(16)));
typedef float f32x4 __attribute__((vector_size(16)));

static unsigned seed = 12345;
static unsigned next(void)
{
    seed = seed * 1664525u + 1013904223u;
    return seed >> 8;
}
static int bad;
static void fail(const char *what, int lane)
{
    if (!bad)
        printf("%s lane %d\n", what, lane);
    bad = 1;
}

#define CHECK(name, got, want, lanes, ...)                                                                       \
    do {                                                                                                         \
        static const int pick[] = {__VA_ARGS__};                                                                 \
        for (int i = 0; i < lanes; ++i)                                                                          \
            if (pick[i] >= 0 && (got)[i] != (want)[pick[i]])                                                     \
                fail(name, i);                                                                                   \
    } while (0)

#define BYTES(name, ...)                                                                                         \
    __attribute__((noinline)) static void name(s8x16 *r, const s8x16 *a, const s8x16 *b)                         \
    {                                                                                                            \
        *r = __builtin_shufflevector(*a, *b, __VA_ARGS__);                                                       \
    }
#define WORDS(name, ...)                                                                                         \
    __attribute__((noinline)) static void name(s16x8 *r, const s16x8 *a, const s16x8 *b)                         \
    {                                                                                                            \
        *r = __builtin_shufflevector(*a, *b, __VA_ARGS__);                                                       \
    }

BYTES(even2, 0, 2, 4, 6, 8, 10, 12, 14, -1, -1, -1, -1, -1, -1, -1, -1)
BYTES(even4, 0, 4, 8, 12, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1)
BYTES(even8, 0, 8, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1)
BYTES(odd2, 1, 3, 5, 7, 9, 11, 13, 15, -1, -1, -1, -1, -1, -1, -1, -1)
BYTES(even2_two, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30)
BYTES(odd2_two, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31)
WORDS(words_even, 0, 2, 4, 6, -1, -1, -1, -1)
WORDS(words_even_two, 0, 2, 4, 6, 8, 10, 12, 14)

/* The high byte of every word is known zero: the bytes are packed as they are. */
__attribute__((noinline)) static void masked_bytes(s8x16 *r, const s16x8 *a)
{
    s16x8 low = *a & (s16x8){0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff};
    s8x16 bytes = (s8x16)low;
    *r = __builtin_shufflevector(bytes, bytes, 0, 2, 4, 6, 8, 10, 12, 14, -1, -1, -1, -1, -1, -1, -1, -1);
}

/* Every lane is all ones or all zeros (a compare): the words and bytes are packed signed. */
__attribute__((noinline)) static void mask_bytes(s8x16 *r, const f32x4 *a)
{
    s32x4 lanes = *a > (f32x4){0, 0, 0, 0};
    s8x16 bytes = (s8x16)lanes;
    *r = __builtin_shufflevector(bytes, bytes, 0, 4, 8, 12, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1);
}

__attribute__((noinline)) static void sign_words(s16x8 *r, const s32x4 *a)
{
    s32x4 narrow = *a >> 16;
    s16x8 words = (s16x8)narrow;
    *r = __builtin_shufflevector(words, words, 0, 2, 4, 6, -1, -1, -1, -1);
}

static void fill(void *p)
{
    unsigned char *bytes = p;
    for (int i = 0; i < 16; ++i)
        bytes[i] = (unsigned char)next();
}

int main(void)
{
    for (int round = 0; round < 50; ++round) {
        s8x16 a, b, r;
        s16x8 wa, wb, wr;
        fill(&a), fill(&b), fill(&wa), fill(&wb);
        s8x16 two[2] = {a, b};
        s16x8 wtwo[2] = {wa, wb};
        const signed char *both = (const signed char *)two;
        const short *wboth = (const short *)wtwo;
        even2(&r, &a, &b); CHECK("even2", (signed char *)&r, both, 8, 0, 2, 4, 6, 8, 10, 12, 14);
        even4(&r, &a, &b); CHECK("even4", (signed char *)&r, both, 4, 0, 4, 8, 12);
        even8(&r, &a, &b); CHECK("even8", (signed char *)&r, both, 2, 0, 8);
        odd2(&r, &a, &b); CHECK("odd2", (signed char *)&r, both, 8, 1, 3, 5, 7, 9, 11, 13, 15);
        even2_two(&r, &a, &b);
            CHECK("even2_two", (signed char *)&r, both, 16, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30);
        odd2_two(&r, &a, &b);
            CHECK("odd2_two", (signed char *)&r, both, 16, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31);
        words_even(&wr, &wa, &wb); CHECK("words_even", (short *)&wr, wboth, 4, 0, 2, 4, 6);
        words_even_two(&wr, &wa, &wb); CHECK("words_even_two", (short *)&wr, wboth, 8, 0, 2, 4, 6, 8, 10, 12, 14);

        masked_bytes(&r, &wa);
        for (int i = 0; i < 8; ++i)
            if (((const unsigned char *)&r)[i] != ((const unsigned char *)&wa)[2 * i])
                fail("masked_bytes", i);

        f32x4 f = {(float)(int)next() - 4000000, (float)(int)next() - 4000000, 1.0f, -1.0f};
        mask_bytes(&r, &f);
        for (int i = 0; i < 4; ++i)
            if (((const signed char *)&r)[i] != (((const float *)&f)[i] > 0 ? -1 : 0))
                fail("mask_bytes", i);

        s32x4 w = {(int)next() << 8, (int)next() << 8, (int)next() << 8, (int)next() << 8};
        sign_words(&wr, &w);
        for (int i = 0; i < 4; ++i)
            if (((const short *)&wr)[i] != (short)(((const int *)&w)[i] >> 16))
                fail("sign_words", i);
    }
    puts(bad ? "bad" : "ok");
    return bad;
}
