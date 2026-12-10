#include <stdint.h>
#include <stdio.h>

static uint16_t a[3 * 256];
static int32_t b[256];

__attribute__((noinline)) void fold(int n)
{
    int i;
    for (i = 0; i < n; i++)
        b[i] = (int32_t)(a[3 * i] + a[3 * i + 1] * 2 + a[3 * i + 2] * 3);
}

int main(void)
{
    unsigned long sum = 0;
    int i;
    for (i = 0; i < 3 * 256; i++)
        a[i] = (uint16_t)(i * 91 + 7);
    fold(251);
    for (i = 0; i < 256; i++)
        sum = sum * 31 + (uint32_t)b[i];
    printf("%lu\n", sum);
    return 0;
}
