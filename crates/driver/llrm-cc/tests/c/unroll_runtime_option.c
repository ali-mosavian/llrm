enum { STATES = 64, ROW = 128 };

extern const unsigned first[STATES + 1];
extern const unsigned char chars[];
extern const unsigned short next[];
unsigned short table[STATES][ROW];

void dense(void)
{
    for (unsigned st = 0; st < STATES; st++)
        for (unsigned i = first[st]; i < first[st + 1]; i++)
            table[st][chars[i]] = next[i];
}
