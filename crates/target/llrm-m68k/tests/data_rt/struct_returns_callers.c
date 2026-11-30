#include "struct_returns.h"
int use1(int x) { struct s1 r = mk1(x); return r.c; }
int use2(int x) { struct s2 r = mk2(x); return r.h; }
int use3(int x) { struct s3 r = mk3(x); return r.c[0] + r.c[1] + r.c[2]; }
int use4(int x) { struct s4 r = mk4(x); return r.a; }
int use5(int x) { struct s5 r = mk5(x); return r.c[0] + r.c[1] + r.c[2] + r.c[3] + r.c[4]; }
int use6(int x) { struct s6 r = mk6(x); return r.h[0] + r.h[1] + r.h[2]; }
int use8(int x) { struct s8 r = mk8(x); return r.a + r.b; }
int use12(int x) { struct s12 r = mk12(x); return r.a + r.b + r.c; }
int use16(int x) { struct s16 r = mk16(x); return r.a + r.b + r.c + r.d; }
int usef(int x) { union { float f; int i; } u; u.f = mkf(x).f; return u.i; }
int useu(int x) { union u4 r = mku(x); return r.i; }
int usebig(int x) { struct sbig r = mkbig(x); int s = 0; for (int i = 0; i < 40; i++) s += r.c[i]; return s; }
int usecf(int x) { union { float f; int i; } a, b; _Complex float c = mkcf(x); a.f = __real__ c; b.f = __imag__ c; return a.i + b.i; }
