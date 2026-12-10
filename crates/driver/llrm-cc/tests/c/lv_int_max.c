/* A loop of an integer max: the pin vectorizes it (VF 4, IC 2). */
int a[1024], b[1024], c[1024];
void f(int n) { for (int i = 0; i < n; ++i) c[i] = a[i] > b[i] ? a[i] : b[i]; }
