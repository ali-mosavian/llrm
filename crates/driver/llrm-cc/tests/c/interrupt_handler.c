int out;
void __attribute__((interrupt)) handler(void *frame) { out = 1; }
