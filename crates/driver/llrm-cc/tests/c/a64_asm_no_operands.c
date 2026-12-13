/* A block with no operands and no clobbers: on aarch64 its constraint string is empty. */
#include <stdio.h>

static int count(int n) {
    int sum = 0;
    for (int i = 0; i < n; i++) {
        __asm__ volatile("nop");
        sum += i;
    }
    return sum;
}

int main(void) {
    __asm__ volatile("nop\n\tnop");
    printf("%d\n", count(10));
    return 0;
}
