/* A byte vector's sum at 4, 8 and 16 lanes: one `psadbw` each. The harness
   compares them with a scalar loop; prints the count of wrong sums. */
typedef unsigned char v4 __attribute__((vector_size(4)));
typedef unsigned char v8 __attribute__((vector_size(8)));
typedef unsigned char v16 __attribute__((vector_size(16)));

unsigned char rsum4(const unsigned char *p)
{
    v4 v;
    __builtin_memcpy(&v, p, 4);
    return __builtin_reduce_add(v);
}

unsigned char rsum8(const unsigned char *p)
{
    v8 v;
    __builtin_memcpy(&v, p, 8);
    return __builtin_reduce_add(v);
}

unsigned char rsum16(const unsigned char *p)
{
    v16 v;
    __builtin_memcpy(&v, p, 16);
    return __builtin_reduce_add(v);
}
