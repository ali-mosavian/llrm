unsigned f(unsigned x, unsigned a, unsigned b) { unsigned v; unsigned o = __builtin_sub_overflow(a, b, &v); return x + o + v; }
