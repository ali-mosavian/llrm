/* A 64-bit mask over a zero-extended 32-bit value: `(n + 15) & 0x1fffffff0` is `and -16`, not a movabs. */
void *and_imm_shrink(unsigned n) { return (void *)(((unsigned long)n + 15) & 0x1fffffff0UL); }
