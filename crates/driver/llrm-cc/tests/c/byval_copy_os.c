#include <stdio.h>

struct S { long b[8]; };

__attribute__((noinline)) long take(struct S s)
{
    long t = 0;
    for (int i = 0; i < 8; i++)
        t += s.b[i] * (i + 1);
    return t;
}

__attribute__((noinline)) long pass(struct S *p) { return take(*p); }

int main(void)
{
    struct S x = {{1, 2, 3, 4, 5, 6, 7, 8}};
    printf("%ld\n", pass(&x));
    return 0;
}
