int use_div(int, int); int use_ldiv(long, long); int use_lldiv(long long, long long);
int main(void) { return use_div(17, 5) == 302 && use_ldiv(-17, 5) == -302 && use_lldiv(1000000000007LL, 1000000LL) == 1000000 * 100 + 7 ? 0 : 1; }
