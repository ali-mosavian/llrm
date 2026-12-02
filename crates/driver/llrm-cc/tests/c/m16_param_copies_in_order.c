typedef unsigned short u16;
typedef struct fhd { u16 next, data_seg; } FHD;
extern int place_owned(FHD *owner, u16 paras);
extern void compact(void);
extern void fail(int);

void alloc_owned(FHD *owner, unsigned long bytes)
{
    unsigned long paras = (bytes + 15) >> 4;

    if (paras <= 0xFFFF) {
        if (place_owned(owner, paras))
            return;
        compact();
        if (place_owned(owner, paras))
            return;
    }
    fail(7);
}
