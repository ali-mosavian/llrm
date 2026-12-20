// flags: -O0 -march=i486 -m32 | -O2 -march=i486 -m32 | -O2
// targets: !freestanding
// bar: not comparable (SDCC long double is 32 bits)
/* A strict long double to float conversion passed to a call: the argument store follows callseq_start, which follows the conversion; fusing
   them into one truncating store made a chain cycle and the scheduler panicked at m32 ("the scheduling graph has a dependence cycle"). */
#include <stdio.h>

#pragma STDC FENV_ACCESS ON

__attribute__((noinline)) static int twice(float f) {
    return (int)(f * 2.0f);
}

int main(void) {
    volatile long double x = 1.25L;
    printf("%d\n", twice((float)x));
    return 0;
}
