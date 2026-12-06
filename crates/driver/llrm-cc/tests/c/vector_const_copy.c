/* A local initialised from a constant is a memcpy of a constant global. The inline copy reads the global's bytes: a
   vector member (or an array of vectors) was read as no bytes at all, so the copy stored zeros for it. */
#include <stdio.h>
typedef double v2d __attribute__((vector_size(16)));
typedef int v4i __attribute__((vector_size(16)));
typedef unsigned char v16b __attribute__((vector_size(16)));
typedef float v4f __attribute__((vector_size(16)));
struct pair { v2d a; double d; };
struct mixed { v4i a; int x; };
struct bytes { v16b a; short s; };
struct floats { v4f a; float f[3]; };
struct nest { struct mixed m; v2d b; };
struct scalars { float f; int i; double d; char c; };
struct __attribute__((packed)) packed { char c; v4i a; short s; double d; };

__attribute__((noinline)) static void sink(void *p, int size)
{
    unsigned char *b = p;
    for (int i = 0; i < size; i++) printf("%02x", b[i]);
    printf("\n");
    b[0] = 0; /* a write: the copy cannot be dropped for the constant itself */
}
__attribute__((noinline)) void pair(void)
{
    struct pair p = {{1.5, 2.5}, 3.5};
    sink(&p, sizeof p);
}
__attribute__((noinline)) void mixed(void)
{
    struct mixed m = {{1, 2, 3, 4}, 5};
    sink(&m, sizeof m);
}
__attribute__((noinline)) void bytes(void)
{
    struct bytes b = {{1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16}, -2};
    sink(&b, sizeof b);
}
__attribute__((noinline)) void floats(void)
{
    struct floats f = {{0.5f, 1.5f, -2.5f, 4.0f}, {8.0f, 16.0f, 32.0f}};
    sink(&f, sizeof f);
}
__attribute__((noinline)) void array_of_vectors(void)
{
    v4i t[3] = {{1, 2, 3, 4}, {5, 6, 7, 8}, {9, 10, 11, 12}};
    sink(t, sizeof t);
}
__attribute__((noinline)) void nested(void)
{
    struct nest n = {{{9, 8, 7, 6}, 5}, {0.25, -0.5}};
    sink(&n, sizeof n);
}
__attribute__((noinline)) void scalars(void)
{
    struct scalars s = {1.25f, -7, 6.5, 'x'};
    sink(&s, sizeof s);
}
__attribute__((noinline)) void packed(void)
{
    struct packed p = {'q', {10, 20, 30, 40}, -3, 0.75};
    sink(&p, sizeof p);
}
int main(void)
{
    pair();
    mixed();
    bytes();
    floats();
    array_of_vectors();
    nested();
    scalars();
    packed();
    return 0;
}
