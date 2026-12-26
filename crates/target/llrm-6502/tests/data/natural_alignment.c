// What the compiler folds an address's low bits to against the address, for
// objects none asked to be aligned: two of each type with a byte between, so
// that one of them is at an odd address wherever the first is.
#define TWO(kind, name, value)                                                                                         \
    kind name##1 = value;                                                                                              \
    char name##_gap = 1;                                                                                               \
    kind name##2 = value

TWO(int, word, 1);
TWO(long, wide, 1);
TWO(void *, pointer, &word1);
TWO(double, real, 1);
TWO(const float, half, 0.5f);

// volatile: the address as it is, not what the compiler knows of it
static volatile unsigned seen;
static unsigned at(const volatile void *p)
{
    seen = (unsigned)p;
    return seen;
}

#define WRONG(object, mask) ((((unsigned)&(object)) & (mask)) != (at(&(object)) & (mask)))
#define EITHER(name, mask) (at(&name##_gap), WRONG(name##1, mask) | WRONG(name##2, mask))

struct mixed {
    char tag;
    long value;
};

int main(void)
{
    TWO(int, local, 1);

    return EITHER(word, 1) | EITHER(wide, 3) << 1 | EITHER(pointer, 1) << 2 | EITHER(real, 7) << 3 | EITHER(half, 3) << 4
        | EITHER(local, 1) << 5 | (sizeof(struct mixed) != 5) << 6;
}
