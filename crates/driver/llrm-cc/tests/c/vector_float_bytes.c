#include <stdio.h>

static unsigned char in[256], out[256];

__attribute__((noinline)) void scale(int n)
{
    int i;
    for (i = 0; i < n; i++) {
        float v = (float)in[i] * 0.75f + 3.5f;
        out[i] = (unsigned char)(int)(v > 200.0f ? 200.0f : v);
    }
}

int main(void)
{
    unsigned long sum = 0;
    int i;
    for (i = 0; i < 256; i++)
        in[i] = (unsigned char)(i * 7);
    scale(251);
    for (i = 0; i < 256; i++)
        sum = sum * 31 + out[i];
    printf("%lu\n", sum);
    return 0;
}
