extern void code_int(void *c, unsigned v);
extern void __attribute__((regparm(3))) code_byte(void *c, unsigned v);
unsigned short field_off(void *c, unsigned off)
{
    if (off <= 65535) return (unsigned short)off;
    code_int(c, off);
    code_byte(c, 5);
    return 0;
}
