#include <stdlib.h>
/* llrm-built callers of glibc's own struct results: div (d0:d1), ldiv (d0:d1), lldiv (a1 buffer, a0 back) */
int use_div(int a, int b) { div_t d = div(a, b); return d.quot * 100 + d.rem; }
int use_ldiv(long a, long b) { ldiv_t d = ldiv(a, b); return d.quot * 100 + d.rem; }
int use_lldiv(long long a, long long b) { lldiv_t d = lldiv(a, b); return (int)d.quot * 100 + (int)d.rem; }
