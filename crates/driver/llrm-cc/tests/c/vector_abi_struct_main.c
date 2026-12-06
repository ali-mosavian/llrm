/* The callers of vector_abi_struct_callee.c, built by the other compiler. */
#include <stdio.h>
typedef int v4i __attribute__((vector_size(16)));
typedef double v2d __attribute__((vector_size(16)));
struct one { v4i a; };
struct two { v4i a, b; };
struct mixed { v4i a; int x; };
struct pair { v2d a; double d; };
typedef struct two (*maker)(v4i, struct two);

struct one f1(struct one s, v4i b);
struct two f2(struct two s, v4i b, int n);
struct mixed f3(v4i a, struct mixed m, v4i b);
struct pair f4(struct pair p, v2d v);
struct two make(v4i a, struct two s);
v4i via(maker f, v4i a, struct two s);

static void show(v4i v)
{
    printf("%d %d %d %d\n", v[0], v[1], v[2], v[3]);
}

int main(void)
{
    v4i a = {1, 2, 3, 4}, b = {10, 20, 30, 40}, c = {5, 6, 7, 8};
    struct one o = {a};
    show(f1(o, b).a);
    struct two t = {a, b};
    struct two r = f2(t, c, 100);
    show(r.a);
    show(r.b);
    struct mixed m = {c, 41};
    struct mixed q = f3(a, m, b);
    show(q.a);
    printf("%d\n", q.x);
    volatile double x = 1.5, y = 2.5, z = 3.5;
    struct pair p = {{x, y}, z};
    v2d v = {2, 4};
    struct pair s = f4(p, v);
    printf("%g %g %g\n", s.a[0], s.a[1], s.d);
    r = make(c, t);
    show(r.a);
    show(r.b);
    show(via(make, c, t));
    return 0;
}
