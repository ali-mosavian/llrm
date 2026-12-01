/* a 68020 with a 68881: a long double result is in %fp0, the arguments on the stack, as gcc -m68020 and glibc have them */
long double floorl(long double);
long double sinl(long double);
long double ld_fp_use(long double x) { return floorl(x) + sinl(x); }
long double ld_fp_via(long double (*f)(long double), long double x) { return f(x); }
long double ld_fp_pass(long double x) { return x; }
