/* An empty template with a tied operand: an optimisation barrier, no instruction (a QB module). */
#include <stdio.h>

static char *hide(char *p) {
    __asm__("" : "+r"(p));
    return p;
}

int main(void) {
    char text[] = "barrier";
    printf("%s\n", hide(text) + 3);
    return 0;
}
