typedef double v2d __attribute__((vector_size(16)));
v2d two_args(double a, double b) { return (v2d){a, b}; }
v2d load_and_arg(const double *p, double b) { return (v2d){*p, b}; }
void two_loads(double *restrict o, const double *restrict a, const double *restrict b) { o[0] = a[1] + b[0]; o[1] = a[0] + b[1]; }
