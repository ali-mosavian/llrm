int g(int *p) {
  int s = 1;
  s = s * 3 + p[0];
  s = s * 4 + p[1];
  s = s * 5 + p[2];
  s = s * 6 + p[3];
  s = s * 7 + p[4];
  s = s * 8 + p[5];
  return s;
}
int run(int *p) {
  int acc = 0;
  acc += g(p + 0);
  acc += g(p + 1);
  acc += g(p + 2);
  acc += g(p + 3);
  acc += g(p + 4);
  acc += g(p + 5);
  acc += g(p + 6);
  acc += g(p + 7);
  return acc;
}
