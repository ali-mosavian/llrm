unsigned long long hot(unsigned long long *v, int n, unsigned long long d) {
  unsigned long long s = 0;
  for (int i = 0; i < n; i++) s += v[i] / d;
  return s;
}
