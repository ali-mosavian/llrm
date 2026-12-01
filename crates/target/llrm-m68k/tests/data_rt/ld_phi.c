long double ld_phi_sum(const long double *a, int n)
{
    long double s = 0;
    for (int i = 0; i < n; i++)
        s += a[i];
    return s;
}
