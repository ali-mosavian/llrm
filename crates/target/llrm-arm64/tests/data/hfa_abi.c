/* Homogeneous aggregates of floats, doubles and vectors, and the integer pairs
   that travel as [2 x i64]: `h_*` are ours for gcc to call, `call_*` call gcc's. */
typedef int v4i32 __attribute__((vector_size(16)));
typedef struct { float a, b, c, d; } F4;
typedef struct { double a, b; } D2;
typedef struct { v4i32 a, b; } V2;
typedef struct { long a, b; } L2;
F4 gf4(F4 x, F4 y); D2 gd2(D2 x, D2 y); V2 gv2(V2 x, V2 y); L2 gl2(L2 x, L2 y);
F4 gf4_late(float, float, float, float, float, float, float, F4 x, float tail);
V2 gv2_late(v4i32, v4i32, v4i32, v4i32, v4i32, v4i32, v4i32, V2 x, v4i32 tail);
L2 gl2_late(long, long, long, long, long, long, long, L2 x, long tail);
F4 h_f4(F4 x, F4 y) { F4 r = { x.a + y.a, x.b + y.b, x.c + y.c, x.d + y.d }; return r; }
F4 call_f4(F4 x, F4 y) { return gf4(y, x); }
D2 h_d2(D2 x, D2 y) { D2 r = { x.a - y.a, x.b - y.b }; return r; }
D2 call_d2(D2 x, D2 y) { return gd2(y, x); }
V2 h_v2(V2 x, V2 y) { V2 r = { x.a + y.a, x.b + y.b }; return r; }
V2 call_v2(V2 x, V2 y) { return gv2(y, x); }
L2 h_l2(L2 x, L2 y) { L2 r = { x.a + y.a, x.b * y.b }; return r; }
L2 call_l2(L2 x, L2 y) { return gl2(y, x); }
F4 h_f4_late(float a, float b, float c, float d, float e, float f, float g, F4 x, float tail) {
    F4 r = { x.a + a, x.b + b + tail, x.c + c + d, x.d + e + f + g };
    return r;
}
F4 call_f4_late(float a, float b, float c, float d, float e, float f, float g, F4 x, float tail) {
    return gf4_late(a, b, c, d, e, f, g, x, tail);
}
V2 h_v2_late(v4i32 a, v4i32 b, v4i32 c, v4i32 d, v4i32 e, v4i32 e2, v4i32 e3, V2 x, v4i32 tail) {
    V2 r = { x.a + a + b + tail + e3, x.b + c + d + e + e2 };
    return r;
}
V2 call_v2_late(v4i32 a, v4i32 b, v4i32 c, v4i32 d, v4i32 e, v4i32 e2, v4i32 e3, V2 x, v4i32 tail) {
    return gv2_late(a, b, c, d, e, e2, e3, x, tail);
}
L2 h_l2_late(long a, long b, long c, long d, long e, long f, long g, L2 x, long tail) {
    L2 r = { x.a + a + tail, x.b + b + c + d + e + f + g };
    return r;
}
L2 call_l2_late(long a, long b, long c, long d, long e, long f, long g, L2 x, long tail) {
    return gl2_late(a, b, c, d, e, f, g, x, tail);
}
