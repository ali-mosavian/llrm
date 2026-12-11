extern unsigned char sub8(unsigned);
unsigned long f(unsigned v, unsigned long s) { return s + (unsigned long)sub8(v) * 11; }
