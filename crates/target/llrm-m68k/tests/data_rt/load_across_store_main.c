/* exit 0 when each load after a store through the same cell reads what the store left; else the bit of the first wrong one */
extern int ptr_reload(int **, int **, int *), int_reload(int *, int *, int);
static long sys1(long n, long a) {
    register long d0 __asm__("d0") = n, d1 __asm__("d1") = a;
    __asm__ volatile("trap #0" : "+d"(d0) : "d"(d1) : "memory");
    return d0;
}
int main(void) {
    static int one = 1, ten = 10, *cell;
    static int word;
    int bad = 0;
    cell = &one;
    if (ptr_reload(&cell, &cell, &ten) != 11) bad |= 1;
    word = 5;
    if (int_reload(&word, &word, 12) != (5 ^ 12)) bad |= 2;
    return bad;
}
void _start(void) { sys1(1, main()); for (;;) ; }
