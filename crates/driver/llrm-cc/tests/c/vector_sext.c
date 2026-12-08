/* Every signed widening of a 16-byte vector, printed lane by lane (read as an array: the lanes by address). */
int printf(const char *, ...);

#define VEC(name, type, bytes) typedef type name __attribute__((vector_size(bytes)))
VEC(c16, signed char, 16);
VEC(s8, short, 16);
VEC(i4, int, 16);
VEC(c16s, short, 32);
VEC(c16i, int, 64);
VEC(c16l, long, 128);
VEC(s8i, int, 32);
VEC(s8l, long, 64);
VEC(i4l, long, 32);

#define WIDEN(fn, from, to) \
    __attribute__((noinline)) void fn(const from *in, to *out) { *out = __builtin_convertvector(*in, to); }
WIDEN(c_to_s, c16, c16s)
WIDEN(c_to_i, c16, c16i)
WIDEN(c_to_l, c16, c16l)
WIDEN(s_to_i, s8, s8i)
WIDEN(s_to_l, s8, s8l)
WIDEN(i_to_l, i4, i4l)

#define SHOW(fn, to, elem, in, lanes) \
    do { static to out; fn(&in, &out); const elem *e = (const elem *)&out; \
         for (int k = 0; k < lanes; ++k) printf("%ld ", (long)e[k]); printf("\n"); } while (0)

int main(void)
{
    c16 c = {-128, 127, -1, 0, 1, -2, 2, -64, 64, -3, 3, -100, 100, -5, 5, -7};
    s8 s = {-32768, 32767, -1, 0, 1, -256, 255, -2};
    i4 i = {-2147483647 - 1, 2147483647, -1, 5};
    SHOW(c_to_s, c16s, short, c, 16);
    SHOW(c_to_i, c16i, int, c, 16);
    SHOW(c_to_l, c16l, long, c, 16);
    SHOW(s_to_i, s8i, int, s, 8);
    SHOW(s_to_l, s8l, long, s, 8);
    SHOW(i_to_l, i4l, long, i, 4);
    return 0;
}
