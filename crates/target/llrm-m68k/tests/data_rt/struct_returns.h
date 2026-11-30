/* Struct results as gcc's m68k-linux ABI has them: 1, 2, 4 and 8 bytes in d0 (d0:d1), a lone float in d0, the rest
   through a buffer whose address is in a1 and comes back in a0. Each mkN fills its fields from x; useN sums them. */
struct s1 { char c; };
struct s2 { short h; };
struct s3 { char c[3]; };
struct s4 { int a; };
struct s5 { char c[5]; };
struct s6 { short h[3]; };
struct s8 { int a, b; };
struct s12 { int a, b, c; };
struct s16 { int a, b, c, d; };
struct sf { float f; };
union u4 { int i; float f; };
struct sbig { char c[40]; };
_Complex float mkcf(int x);

#define EACH(M) M(1) M(2) M(3) M(4) M(5) M(6) M(8) M(12) M(16)
#define DECLARE(n) struct s##n mk##n(int); int use##n(int);
EACH(DECLARE)
struct sf mkf(int); int usef(int);
union u4 mku(int); int useu(int);
struct sbig mkbig(int); int usebig(int);
int usecf(int);
