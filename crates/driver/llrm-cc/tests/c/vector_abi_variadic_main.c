/* The callers of vector_abi_variadic_callee.c, built by the other compiler. */
#include <stdio.h>
typedef int v4i __attribute__((vector_size(16)));
typedef double v2d __attribute__((vector_size(16)));

v4i vsum(int n, ...);
v2d vmany(int n, ...);
v4i via_vsum(v4i (*f)(int, ...), v4i a, v4i b);

int main(void)
{
    v4i a = {1, 2, 3, 4}, b = {10, 20, 30, 40}, c = {100, 200, 300, 400};
    v4i s = vsum(3, a, b, c, 2.5, 7);
    printf("%d %d %d %d\n", s[0], s[1], s[2], s[3]);
    s = vsum(0, 1.5, 9);
    printf("%d %d %d %d\n", s[0], s[1], s[2], s[3]);
    v2d d1 = {1, 2}, d2 = {3, 4}, d3 = {5, 6}, d4 = {7, 8}, d5 = {9, 10}, d6 = {11, 12}, d7 = {13, 14}, d8 = {15, 16},
        d9 = {17, 18}, d10 = {19, 20};
    v2d r = vmany(10, d1, d2, d3, d4, d5, d6, d7, d8, d9, d10);
    printf("%g %g\n", r[0], r[1]);
    r = vmany(2, d1, d2);
    printf("%g %g\n", r[0], r[1]);
    s = via_vsum(vsum, a, c);
    printf("%d %d %d %d\n", s[0], s[1], s[2], s[3]);
    return 0;
}
