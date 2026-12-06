/* By-value 128-bit vectors in, out and between functions (SysV: xmm0-7, then 16 aligned bytes of stack). The callers are vector_abi_main.c. */
typedef unsigned char v16b __attribute__((vector_size(16)));
typedef unsigned short v8h __attribute__((vector_size(16)));
typedef int v4i __attribute__((vector_size(16)));
typedef long long v2l __attribute__((vector_size(16)));
typedef float v4f __attribute__((vector_size(16)));
typedef double v2d __attribute__((vector_size(16)));
typedef v4i (*binop)(v4i, v4i);

__attribute__((noinline)) v4i add4(v4i a, v4i b)
{
    return a + b;
}
/* Integers and a double between the vectors take their own registers. */
__attribute__((noinline)) v16b mix(int x, v16b a, double d, v16b b, int y)
{
    v16b r = a + b;
    return r + (unsigned char)(x + y + (int)d);
}
__attribute__((noinline)) v4f scale(v4f v, float s)
{
    return v * s;
}
/* Ten vectors: eight in xmm0-7, two on the stack. */
__attribute__((noinline)) v2l many(v2l a, v2l b, v2l c, v2l d, v2l e, v2l f, v2l g, v2l h, v2l i, v2l j)
{
    return a + b * c - d + e * f - g + h * i - j;
}
__attribute__((noinline)) v8h halves(v8h a, int k, v8h b)
{
    return a - b + (unsigned short)k;
}
__attribute__((noinline)) v2d dbl(v2d a, double s)
{
    return a * s;
}
__attribute__((noinline)) double lane1(v2d a)
{
    return a[1];
}
/* Vector arguments and a vector result through a function pointer. */
__attribute__((noinline)) v4i apply(binop f, v4i a, v4i b)
{
    return f(f(a, b), b);
}
/* Vectors passed to and returned from a call in the same file. */
__attribute__((noinline)) v4i twice(v4i a)
{
    return add4(add4(a, a), a);
}
__attribute__((noinline)) v2l pick(int c, v2l a, v2l b)
{
    return c ? many(a, b, a, b, a, b, a, b, a, b) : b;
}
