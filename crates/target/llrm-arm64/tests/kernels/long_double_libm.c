int printf(const char *, ...);
#define SHOW(x) printf("%.25Lg\n", (long double)(x))
#define E(f) __builtin_elementwise_##f
__attribute__((noinline)) void unary(long double x) {
  SHOW(E(sqrt)(x)); SHOW(E(sin)(x)); SHOW(E(cos)(x)); SHOW(E(tan)(x));
  SHOW(E(asin)(x)); SHOW(E(acos)(x)); SHOW(E(atan)(x));
  SHOW(E(sinh)(x)); SHOW(E(cosh)(x)); SHOW(E(tanh)(x));
  SHOW(E(exp)(x)); SHOW(E(exp2)(x)); SHOW(E(exp10)(x));
  SHOW(E(log)(x)); SHOW(E(log2)(x)); SHOW(E(log10)(x));
}
__attribute__((noinline)) void rounding(long double x) {
  SHOW(E(floor)(x)); SHOW(E(ceil)(x)); SHOW(E(trunc)(x)); SHOW(E(rint)(x));
  SHOW(E(nearbyint)(x)); SHOW(E(round)(x)); SHOW(E(roundeven)(x));
}
__attribute__((noinline)) void more(long double x, long double y, int n) {
  SHOW(E(pow)(x, y)); SHOW(E(atan2)(x, y)); SHOW(E(fma)(x, y, x));
  SHOW(E(minnum)(x, y)); SHOW(E(maxnum)(x, y));
  SHOW(__builtin_powil(x, n));
}
int main(void) {
  unary(0.7L);
  rounding(2.5L);
  rounding(-3.5L);
  more(1.7L, 2.3L, 5);
  return 0;
}
