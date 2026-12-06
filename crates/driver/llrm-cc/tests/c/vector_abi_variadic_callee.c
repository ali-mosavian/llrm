/* Vectors in `...` (SysV: xmm registers counted by %al, a register save area of 16 bytes each, then 16-aligned stack).
   The callers are vector_abi_variadic_main.c. */
#include <stdarg.h>
typedef int v4i __attribute__((vector_size(16)));
typedef double v2d __attribute__((vector_size(16)));

/* The vectors, then a double and an int, from the variable part. */
__attribute__((noinline)) v4i vsum(int n, ...)
{
    va_list ap;
    va_start(ap, n);
    v4i acc = {0, 0, 0, 0};
    for (int i = 0; i < n; i++) acc += va_arg(ap, v4i);
    double d = va_arg(ap, double);
    int k = va_arg(ap, int);
    va_end(ap);
    return acc + (int)d + k;
}
/* More vectors than xmm registers: the rest come from the stack, 16-aligned. */
__attribute__((noinline)) v2d vmany(int n, ...)
{
    va_list ap;
    va_start(ap, n);
    v2d acc = {0, 0};
    for (int i = 0; i < n; i++) acc = acc * 2 + va_arg(ap, v2d);
    va_end(ap);
    return acc;
}
/* A variadic call through a function pointer sets %al for the vectors too. */
__attribute__((noinline)) v4i via_vsum(v4i (*f)(int, ...), v4i a, v4i b)
{
    return f(2, a, b, 1.0, 1);
}
