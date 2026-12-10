/* Vector divides by constants that differ by lane and of bytes: the pin multiplies; no `div` runs. */
typedef int v4 __attribute__((vector_size(16)));
typedef unsigned u4 __attribute__((vector_size(16)));
typedef short v8 __attribute__((vector_size(16)));
typedef signed char v16 __attribute__((vector_size(16)));
typedef unsigned char u16 __attribute__((vector_size(16)));

u4 udiv_lanes(u4 a) { return a / (u4){3, 5, 7, 9}; }
v4 sdiv_lanes(v4 a) { return a / (v4){3, 5, -7, 9}; }
u4 urem_lanes(u4 a) { return a % (u4){3, 5, 7, 9}; }
v8 sdiv_words(v8 a) { return a / (v8){3, 5, 7, 9, 11, 13, 15, 17}; }
u16 udiv_bytes(u16 a) { return a / (u16){3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3}; }
v16 sdiv_bytes(v16 a) { return a / (v16){7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7}; }
