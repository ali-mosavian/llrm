#include "struct_returns.h"
struct s1 mk1(int x) { struct s1 r = {x}; return r; }
struct s2 mk2(int x) { struct s2 r = {x}; return r; }
struct s3 mk3(int x) { struct s3 r = {{x, x + 1, x + 2}}; return r; }
struct s4 mk4(int x) { struct s4 r = {x}; return r; }
struct s5 mk5(int x) { struct s5 r = {{x, x + 1, x + 2, x + 3, x + 4}}; return r; }
struct s6 mk6(int x) { struct s6 r = {{x, x + 1, x + 2}}; return r; }
struct s8 mk8(int x) { struct s8 r = {x, x + 1}; return r; }
struct s12 mk12(int x) { struct s12 r = {x, x + 1, x + 2}; return r; }
struct s16 mk16(int x) { struct s16 r = {x, x + 1, x + 2, x + 3}; return r; }
struct sf mkf(int x) { union { int i; float f; } u = {x}; struct sf r = {u.f}; return r; }
union u4 mku(int x) { union u4 r; r.i = x; return r; }
struct sbig mkbig(int x) { struct sbig r; for (int i = 0; i < 40; i++) r.c[i] = x + i; return r; }
_Complex float mkcf(int x) { union { int i; float f; } a = {x}, b = {x + 1}; return __builtin_complex(a.f, b.f); }
