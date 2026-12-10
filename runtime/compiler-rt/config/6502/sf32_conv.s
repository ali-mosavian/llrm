; Entry shuffle of the binary32 <-> 32-bit integer conversions (sf32_itof.s, sf32_ftoi.s): A:X, rc2:rc3 -> rc2..rc5, through Y.

.setcpu "6502"
.include "sf32.inc"
.export ax2cells

.segment "CODE"

ax2cells:               ; A:X, rc2:rc3 -> rc2..rc5, through Y
    ldy rc3
    sty rc5
    ldy rc2
    sty rc4
    sta rc2
    stx rc3
    rts
