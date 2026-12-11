/* Constrained (FENV_ACCESS) f32 and f64 add, sub, mul and div: each one fp instruction, run. */
#pragma STDC FENV_ACCESS ON
#pragma STDC FP_CONTRACT OFF
#include <stdio.h>

static float __attribute__((noinline)) f32(float a, float b) { return (a * b + a) / b - (a - b); }
static double __attribute__((noinline)) f64(double a, double b) { return (a * b + a) / b - (a - b); }

int main(void)
{
    printf("%d %d\n", (int)(f32(6.0f, 4.0f) * 4.0f), (int)(f64(6.0, 4.0) * 4.0));
    return 0;
}
