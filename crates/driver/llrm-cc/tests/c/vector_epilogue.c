/* 700 = 21 x 32 + 28: the main loop is VF 16, IC 2; the pin widens the 28 left over (7 x VF 4). */
void xor_bytes(unsigned char *restrict out, const unsigned char *restrict in)
{
    for (int i = 0; i < 700; i++)
        out[i] = in[i] ^ 0x5a;
}
