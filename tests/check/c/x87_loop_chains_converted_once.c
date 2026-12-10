// RUN: llrm-cc %s -m32 {-O2 | -Os} -march=i486 --isel=dag -S -o /dev/stdout
// recfloat: a loop's float chains are converted once, in program order, as the pin (the order trials ended, #10887).
// CHECK-LABEL: bench_recfloat_ proc
// CHECK-NOT[-Os]: je
// CHECK: fld st({{.}})
// CHECK: faddp st(2), st(0)
// CHECK: j{{ne|ae}}
// CHECK-NOT[-Os]: je
static double decay(double x, double acc, int n)
{
    if (n == 0) return acc;
    return decay(x * 0.5 + 1.0, acc + x, n - 1);
}

long bench_recfloat(int n)
{
    return (long)(decay(100.0, 0.0, n) * 1000.0 + 0.5);
}
