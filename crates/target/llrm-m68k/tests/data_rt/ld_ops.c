long double ld_add(long double a, long double b) { return a + b; }
long double ld_sub(long double a, long double b) { return a - b; }
long double ld_mul(long double a, long double b) { return a * b; }
long double ld_div(long double a, long double b) { return a / b; }
long double ld_neg(long double a) { return -a; }
long double ld_abs(long double a) { return __builtin_fabsl(a); }
long double ld_sel(int c, long double a, long double b) { return c ? a : b; }
int ld_lt(long double a, long double b) { return a < b; }
int ld_le(long double a, long double b) { return a <= b; }
int ld_gt(long double a, long double b) { return a > b; }
int ld_ge(long double a, long double b) { return a >= b; }
int ld_eq(long double a, long double b) { return a == b; }
int ld_ne(long double a, long double b) { return a != b; }
int ld_uno(long double a, long double b) { return __builtin_isunordered(a, b); }
int ld_toi(long double a) { return (int)a; }
unsigned ld_tou(long double a) { return (unsigned)a; }
long long ld_tol(long double a) { return (long long)a; }
unsigned long long ld_toul(long double a) { return (unsigned long long)a; }
long double ld_fromi(int a) { return a; }
long double ld_fromu(unsigned a) { return a; }
long double ld_froml(long long a) { return a; }
long double ld_fromul(unsigned long long a) { return a; }
long double ld_fromd(double a) { return a; }
long double ld_fromf(float a) { return a; }
double ld_tod(long double a) { return (double)a; }
float ld_tof(long double a) { return (float)a; }
void ld_copy(long double *to, const long double *from) { *to = *from; }
long double ld_sum(const long double *a, int n)
{
    long double s = 0;
    for (int i = 0; i < n; i++)
        s += a[i];
    return s;
}
int ld_scaled(void) { return (int)(1.5L * 10); }
long double ld_via(long double (*f)(long double, long double), long double a, long double b) { return f(a, b); }
