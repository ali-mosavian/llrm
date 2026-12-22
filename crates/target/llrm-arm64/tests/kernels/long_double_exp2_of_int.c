int printf(const char *, ...);
__attribute__((noinline)) long double power(int n) { return __builtin_exp2l(n); }
int main(void) {
  printf("%Lg\n", power(10));
  printf("%Lg\n", power(-3));
  return 0;
}
