/* Dynamic arrays (QB rt/dynamic.asm, rt/fhutil.asm). */
#ifndef QB_ARRAY_H
#define QB_ARRAY_H

#include "qb.h"
#include "ad.h"

/* The stack block of B$DDIM and B$RDIM as the frontend pushed it, last argument
   first: the descriptor, the rank (low byte) with the features (high), the
   element size, then each dimension's upper and lower bound, the one nearest
   the front being the first stored. */
typedef struct DimCall {
    AD *ad;
    int rank_and_features; /* each a stack slot, of which the low 16 bits are
                              the INTEGER */
    int element;

    struct {
        int upper;
        int lower;
    } bounds[1];
} DimCall;

enum DimMode { DIM_ALLOCATE, DIM_REALLOCATE, DIM_PRESERVE };

/* B$DDIM, B$RDIM and B$RDMP: the asm entries (blockdim.asm) call this. */
void array_dim(enum DimMode mode, const DimCall *call);

/* B$ERAS */
void B_ERAS(AD *ad);

#endif
