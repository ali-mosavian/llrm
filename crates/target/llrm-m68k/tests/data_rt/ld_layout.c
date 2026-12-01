struct S { short s; long double x; };
struct T { char c; long double x; };
int layout(int what) {
    switch (what) {
    case 0: return sizeof(long double);
    case 1: return _Alignof(long double);
    case 2: return __builtin_offsetof(struct S, x);
    case 3: return sizeof(struct S);
    case 4: return __builtin_offsetof(struct T, x);
    case 5: return sizeof(struct T);
    case 6: return _Alignof(struct S);
    }
    return -1;
}
