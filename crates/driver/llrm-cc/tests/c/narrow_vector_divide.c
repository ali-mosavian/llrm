/* A divide of a vector under a register: the pin widens it and runs the multiply-high ladder four lanes wide. */
typedef int v2 __attribute__((vector_size(8)));
v2 f(v2 a) { return a % 11; }
