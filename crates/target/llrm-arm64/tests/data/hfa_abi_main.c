#include <stdio.h>
#include <string.h>
typedef int v4i32 __attribute__((vector_size(16)));
typedef struct { float a, b, c, d; } F4;
typedef struct { double a, b; } D2;
typedef struct { v4i32 a, b; } V2;
typedef struct { long a, b; } L2;
F4 h_f4(F4, F4); F4 call_f4(F4, F4); D2 h_d2(D2, D2); D2 call_d2(D2, D2);
V2 h_v2(V2, V2); V2 call_v2(V2, V2); L2 h_l2(L2, L2); L2 call_l2(L2, L2);
F4 h_f4_late(float, float, float, float, float, float, float, F4, float);
F4 call_f4_late(float, float, float, float, float, float, float, F4, float);
V2 h_v2_late(v4i32, v4i32, v4i32, v4i32, v4i32, v4i32, v4i32, V2, v4i32);
V2 call_v2_late(v4i32, v4i32, v4i32, v4i32, v4i32, v4i32, v4i32, V2, v4i32);
L2 h_l2_late(long, long, long, long, long, long, long, L2, long);
L2 call_l2_late(long, long, long, long, long, long, long, L2, long);
F4 gf4(F4 x, F4 y) { return h_f4(y, x); }
D2 gd2(D2 x, D2 y) { D2 r = { x.a - y.a, x.b - y.b }; return r; }
V2 gv2(V2 x, V2 y) { V2 r = { x.a + y.a, x.b + y.b }; return r; }
L2 gl2(L2 x, L2 y) { L2 r = { x.a + y.a, x.b * y.b }; return r; }
F4 gf4_late(float a, float b, float c, float d, float e, float f, float g, F4 x, float tail) {
    F4 r = { x.a + a, x.b + b + tail, x.c + c + d, x.d + e + f + g };
    return r;
}
V2 gv2_late(v4i32 a, v4i32 b, v4i32 c, v4i32 d, v4i32 e, v4i32 e2, v4i32 e3, V2 x, v4i32 tail) {
    V2 r = { x.a + a + b + tail + e3, x.b + c + d + e + e2 };
    return r;
}
L2 gl2_late(long a, long b, long c, long d, long e, long f, long g, L2 x, long tail) {
    L2 r = { x.a + a + tail, x.b + b + c + d + e + f + g };
    return r;
}
static int bad;
#define SAME(what, x, y) do { __typeof__(x) _x = (x), _y = (y); if (memcmp(&_x, &_y, sizeof _x)) { printf("%s\n", what); bad = 1; } } while (0)
int main(void) {
    F4 f = { 1, 2, 3, 4 }, g = { 10, 20, 30, 40 };
    D2 d = { 1.5, 2.5 }, e = { 0.5, 1 };
    V2 v = { { 1, 2, 3, 4 }, { 5, 6, 7, 8 } }, w = { { 10, 20, 30, 40 }, { 50, 60, 70, 80 } };
    L2 l = { 3, 4 }, m = { 5, 6 };
    SAME("h_f4", h_f4(f, g), gf4(g, f));
    SAME("call_f4", call_f4(f, g), gf4(g, f));
    SAME("h_d2", h_d2(d, e), gd2(d, e));
    SAME("call_d2", call_d2(d, e), gd2(e, d));
    SAME("h_v2", h_v2(v, w), gv2(v, w));
    SAME("call_v2", call_v2(v, w), gv2(w, v));
    SAME("h_l2", h_l2(l, m), gl2(l, m));
    SAME("call_l2", call_l2(l, m), gl2(m, l));
    SAME("h_f4_late", h_f4_late(1, 2, 3, 4, 5, 6, 7, f, 9), gf4_late(1, 2, 3, 4, 5, 6, 7, f, 9));
    SAME("call_f4_late", call_f4_late(1, 2, 3, 4, 5, 6, 7, f, 9), gf4_late(1, 2, 3, 4, 5, 6, 7, f, 9));
    SAME("h_v2_late", h_v2_late(v.a, v.b, w.a, w.b, v.a, w.b, v.b, w, v.b), gv2_late(v.a, v.b, w.a, w.b, v.a, w.b, v.b, w, v.b));
    SAME("call_v2_late", call_v2_late(v.a, v.b, w.a, w.b, v.a, w.b, v.b, w, v.b), gv2_late(v.a, v.b, w.a, w.b, v.a, w.b, v.b, w, v.b));
    SAME("h_l2_late", h_l2_late(1, 2, 3, 4, 5, 6, 7, l, 9), gl2_late(1, 2, 3, 4, 5, 6, 7, l, 9));
    SAME("call_l2_late", call_l2_late(1, 2, 3, 4, 5, 6, 7, l, 9), gl2_late(1, 2, 3, 4, 5, 6, 7, l, 9));
    return bad;
}
