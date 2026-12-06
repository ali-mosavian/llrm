/* Vectors with aggregates: a struct holding one vector (a vector register), two (memory: sret and byval), a vector and an
   int (memory), and a vector argument beside an sret result. The callers are vector_abi_struct_main.c. */
typedef int v4i __attribute__((vector_size(16)));
typedef double v2d __attribute__((vector_size(16)));
struct one { v4i a; };
struct two { v4i a, b; };
struct mixed { v4i a; int x; };
struct pair { v2d a; double d; };
typedef struct two (*maker)(v4i, struct two);

__attribute__((noinline)) struct one f1(struct one s, v4i b)
{
    struct one r = {s.a * b};
    return r;
}
__attribute__((noinline)) struct two f2(struct two s, v4i b, int n)
{
    struct two r = {s.a + b + n, s.b - b};
    return r;
}
__attribute__((noinline)) struct mixed f3(v4i a, struct mixed m, v4i b)
{
    struct mixed r = {a + b + m.a, m.x + 1};
    return r;
}
__attribute__((noinline)) struct pair f4(struct pair p, v2d v)
{
    struct pair r = {p.a * v, p.d + v[0]};
    return r;
}
__attribute__((noinline)) struct two make(v4i a, struct two s)
{
    struct two r = {a + s.b, a - s.a};
    return r;
}
/* The sret result and the vector arguments through a function pointer. */
__attribute__((noinline)) v4i via(maker f, v4i a, struct two s)
{
    struct two r = f(a, s);
    return r.a + r.b * 2;
}
