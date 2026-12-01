static const char shifted[] = "~!@#$%^&*()_+{}|:\"<>?";
static const char unshifted[] = "`1234567890-=[]\;',./";

unsigned key_of(unsigned char ch, _Bool *shift)
{
    *shift = 0;
    for (unsigned i = 0; shifted[i]; i++)
        if (shifted[i] == (char)ch) {
            *shift = 1;
            return (unsigned char)unshifted[i];
        }
    return ch;
}

unsigned char shift_of(unsigned key)
{
    for (unsigned i = 0; unshifted[i]; i++)
        if (unshifted[i] == (char)key)
            return (unsigned char)shifted[i];
    return (unsigned char)key;
}
