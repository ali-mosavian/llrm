// flags: -O1 -ffixed-point | -O2 -ffixed-point | -Os -ffixed-point
// bar: none (SDCC syntax error at _Sat)
// 3b-1 regression: z80 with lane lowering on (the pin's form) read p[0]*p[1] of a `_Sat _Accum` array as -110464 (want -110592)
// once a second `_Sat long _Accum` product followed in `main`; the lanes stay off (DEVIATE 3b-1) until the split editor copies by lane.
extern void report(long value);

#define MUL(T, U, ARR)                                       \
    do {                                                     \
        volatile T *p = ARR;                                 \
        int i, j;                                            \
        for (i = 0; i < 3; i++)                              \
            for (j = 0; j < 3; j++) {                        \
                T r = p[i] * p[j];                           \
                union { T f; U i; } u;                       \
                u.f = r;                                     \
                report((__INT32_TYPE__)u.i);                           \
            }                                                \
    } while (0)

_Sat _Accum a[3] = {1.5k, -2.25k, 100.0k};
_Sat long _Accum la[3] = {1.5lk, -2.25lk, 30000.0lk};

int main(void)
{
    MUL(_Sat _Accum, __UINT32_TYPE__, a);
    MUL(_Sat long _Accum, unsigned long long, la);
    return 0;
}
