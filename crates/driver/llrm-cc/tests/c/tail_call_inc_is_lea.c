extern int ext(int);

int step(unsigned char **pp) {
    unsigned char *p = *pp;
    *pp = p + 1;
    return ext(*p);
}
