#include <stdio.h>
#define N 4096
int x[N], c[N];
int ra[N], rb[N], rc[N], rd[N];
short s[N];
long long z[N];

/* The same pure op in both arms, joined by a phi. */
__attribute__((noinline)) void both_arms(int n)
{
    for (int i = 0; i < n; ++i) {
        int v;
        if (c[i] > 0)
            v = x[i] * 3 + 1;
        else
            v = x[i] * 3 - 1;
        ra[i] = v;
    }
}

/* Each arm computes the same trunc/zext of one value. */
__attribute__((noinline)) void conv_arms(int n)
{
    for (int i = 0; i < n; ++i) {
        long long v;
        if (c[i] > 0)
            v = (unsigned short)x[i] + 10;
        else
            v = (unsigned short)x[i] * 2;
        z[i] = v;
    }
}

/* An op that only one arm computes, and the same op after the join. */
__attribute__((noinline)) void arm_then_join(int n)
{
    for (int i = 0; i < n; ++i) {
        int v = x[i];
        if (c[i] > 0)
            v = x[i] * 5;
        rb[i] = v + x[i] * 5;
    }
}

/* Three arms. */
__attribute__((noinline)) void three_arms(int n)
{
    for (int i = 0; i < n; ++i) {
        int v;
        if (c[i] > 10)
            v = (x[i] ^ 7) + 1;
        else if (c[i] > 0)
            v = (x[i] ^ 7) + 2;
        else
            v = (x[i] ^ 7) + 3;
        rc[i] = v;
    }
}

int main(void)
{
    unsigned seed = 7;
    for (int i = 0; i < N; ++i) {
        seed = seed * 1664525u + 1013904223u;
        x[i] = (int)(seed >> 7) - 4000000;
        c[i] = (int)((seed >> 3) % 31) - 12;
    }
    long long sum = 0;
    for (int n = 1; n < 70; n += 3) {
        both_arms(n);
        conv_arms(n);
        arm_then_join(n);
        three_arms(n);
        for (int i = 0; i < n; ++i)
            sum = sum * 31 + ra[i] + z[i] * 7 + rb[i] * 13 + rc[i] * 17;
    }
    printf("%lld\n", sum);
    return 0;
}
