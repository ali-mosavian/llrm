/* An unsigned int to double conversion beside a 64-bit update: the pin vectorizes it. */
long long a[1024]; unsigned g[1024]; double h[1024];
void f(int n) { for (int i = 0; i < n; ++i) { a[i] += 1; h[i] = (double)g[i]; } }
