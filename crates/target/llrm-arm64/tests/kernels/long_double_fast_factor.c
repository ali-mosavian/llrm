int printf(const char *, ...);
#pragma float_control(precise, off)
__attribute__((noinline)) long double thrice(long double x) { return x + x + x; }
int main(void) {
  printf("%d\n", (int)thrice(7.0L));
  return 0;
}
