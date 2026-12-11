/* A select's arm is made on its own path only where it operates on the other
   operand: `x - 65521` of `x > 65520 ? x - 65521 : x` saves the pin's copy of x;
   the flag's zero-extension of `mode == 4 ? 2 : 1` chains saves none. */
unsigned reduce(unsigned x)
{
    return x > 65520 ? x - 65521 : x;
}

unsigned bits_of(unsigned mode, unsigned w)
{
    unsigned bits = mode == 0x13 ? 8 : mode == 4 ? 2 : 1;
    return (w * bits + 7) / 8;
}
