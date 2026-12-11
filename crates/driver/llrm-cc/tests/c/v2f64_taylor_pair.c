void sc(int degrees, double *sine, double *cosine) {
    double x = degrees * 0.017453292519943295, squared = x * x, term, sum;
    int k;
    term = sum = x;
    for (k = 1; k < 12; k++) { term = -term * squared / ((2 * k) * (2 * k + 1)); sum += term; }
    *sine = sum;
    term = sum = 1;
    for (k = 1; k < 12; k++) { term = -term * squared / ((2 * k - 1) * (2 * k)); sum += term; }
    *cosine = sum;
}
