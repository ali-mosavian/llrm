/* `run`: three handlers end in one range check and store, on the loop's cycle; the pin shares them (exec_loop m32 -O2: 18,984 B unshared, 17,960 shared, pin 18,384). */
extern void fault(int);
int run(const unsigned char *ip, int *sp)
{
    for (;;) {
        int a = sp[0], b = sp[1], v;
        switch (*ip) {
        case 0: v = a + b; break;
        case 1: v = a - b; break;
        case 2: v = a ^ b; break;
        default: return a;
        }
        if (v < 0 || v > 255) { fault(v); return -1; }
        sp[1] = v; sp += 1; ip += 1;
    }
}
