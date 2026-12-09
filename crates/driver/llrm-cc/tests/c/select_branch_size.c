#include <stdint.h>

/* An arm on the other value: a byte `sub` under a `jcc`, no `cmov`. */
uint8_t cap(uint8_t c)
{
    return (uint8_t)(c >= 'a' && c <= 'z' ? c - 32 : c);
}

/* Two plain values: the `cmov` is the smaller form. */
int32_t pick(int32_t c, int32_t a, int32_t b)
{
    return c < 0 ? a : b;
}

/* An arm on neither value: a copy would be needed either way. */
int32_t other(int32_t c, int32_t x, int32_t y)
{
    return c < 0 ? x + 1 : y;
}
