int a[1024], b[1024];
unsigned u[1024], v[1024];
unsigned short us[1024], ut[1024];
void div_ten(void) { for (int i = 0; i < 1024; ++i) a[i] = b[i] / 10; }
void udiv_ten(void) { for (int i = 0; i < 1024; ++i) u[i] = v[i] / 10; }
void rem_ten(void) { for (int i = 0; i < 1024; ++i) a[i] = b[i] % 10; }
void div_eight(void) { for (int i = 0; i < 1024; ++i) a[i] = b[i] / 8; }
void udiv16_ten(void) { for (int i = 0; i < 1024; ++i) us[i] = ut[i] / 10; }
void div_variable(void) { for (int i = 0; i < 1024; ++i) a[i] = b[i] / a[(i + 1) & 1023]; }
