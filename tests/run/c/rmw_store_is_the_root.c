// flags: -O0 | -O0 -march=i486 -m32
// targets: !freestanding
/* A block that falls through has its last store as the DAG root; folded into `sbb [p], -1` the new root was deleted as dead with the compare
   making its carry, and -O0 refused the file ("flags overwritten between their producer and a consumer"). */
#include <stdio.h>

static int hits;

static void count(int *flags, int n) {
    for (int i = 0; i < n; i++) {
        hits += flags[i] ? 1 : 0;
    }
}

int main(void) {
    int flags[6] = {1, 0, 3, 0, 0, 7};
    count(flags, 6);
    printf("%d\n", hits);
    return 0;
}
