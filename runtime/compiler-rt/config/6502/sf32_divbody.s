; IEEE-754 binary32 divide for the 6502, hand written: the divide member of sf32_muldiv.s's family (the unpack, the special values and the
; rounding tail are in sf32_muldiv.s). Same ABI and scratch budget as sf32.s: a in rc2..rc5, b in rc6..rc9, result A:X:rc2:rc3.
; Divide compares first and subtracts only for a 1, R's top byte in A, 24 quotient bits in three sentinel groups (a ratio below 1 steps once
; first), guard and sticky from 2R against D.

.setcpu "6502"
.include "sf32.inc"
.include "sf32_md.inc"
.import sf_round, sf_align, sf_retinf, sf_quiet
.import unp, mdspec, mdtail, mdtail2
.ifdef STACKB
.import unpb, in89, out89
.endif
.export sf_div_c
.ifdef STACKB
.export __divsf3
.endif
.ifdef SF_DIV_LUT
.import q1lo, q1hi, q2lo, q2hi, qptr, rtab
.endif

.ifdef SF_DIV_LUT
; subtract (q) * D[j] from the window at cells lo, hi, the borrow rippling up to rc18
.macro QSUB j, lo, hi
    ldy rc20+j
    sec
    lda (rc2),y
    sbc (rc6),y
    sta rc23
    lda (rc4),y
    sbc (rc24),y
    tax
    sec
    lda lo
    sbc rc23
    sta lo
    stx rc23
    lda hi
    sbc rc23
    sta hi
.if hi = rc16
    bcs :++
    lda rc17
    bne :+
    dec rc18
:   dec rc17
:
.elseif hi = rc17
    bcs :+
    dec rc18
:
.endif
.endmacro
.endif

.segment "CODE"

sf_div_c:
.ifdef STACKB
__divsf3:
.endif
    MDENTRY 1, divbody
; ---- divide: R = rc23, rc24, A (low first), D = rc20..22, quotient rc17..19, guard and sticky rc16 (the rounding block)
divbody:
    tya
    sec
    sbc rc25
    clc
    adc #127                ; 127 + nb - na, always 104..150
    sta rc4
    lda rc19
    clc
    adc rc4
    ldx #0
    bcc :+
    inx
:   sec
    sbc rc23
    sta e16lo
    txa
    sbc #0
    sta e16hi
.ifdef SF_DIV_LUT
; Measured slower than the bit loop (sim65); kept for comparison.
; radix 256: each digit q is estimated low from R's top 16 bits and a reciprocal of D's top byte (rtab, at most 3 low),
; R*256 - q*D comes from quarter-square products, and the estimate is corrected upward
    lda rc18                ; ratio >= 1: integer digit 1 and R - D; else the exponent one down
    cmp rc22
    bne :+
    lda rc17
    cmp rc21
    bne :+
    lda rc16
    cmp rc20
:   php                     ; carry: the integer digit
    bcc :+
    lda rc16
    sbc rc20
    sta rc16
    lda rc17
    sbc rc21
    sta rc17
    lda rc18
    sbc rc22
    sta rc18
    jmp qsave
:   lda e16lo
    bne :+
    dec e16hi
:   dec e16lo
qsave:
    lda rc5                 ; sign and exponent wait on the stack: the pointers reuse their cells
    BHI1_EOR
    and #$80
    pha
    lda e16lo
    pha
    lda e16hi
    pha
    lda #>q1lo
    sta rc3
    lda #>q1hi
    sta rc5
    lda #>q2lo
    sta rc7
    lda #>q2hi
    sta rc25
    lda #3
    sta dcnt
qdig:                       ; R = rc18:rc17:rc16 < D
    ldx rc22
    lda rtab-128,x
    jsr qptr
    ldy rc17                ; q = (R's top 16 bits * rt) >> 15: hi(rt*r1) + rt*r2*256
    lda (rc2),y
    cmp (rc6),y
    lda (rc4),y
    sbc (rc24),y
    sta rc23
    ldy rc18
    sec
    lda (rc2),y
    sbc (rc6),y
    tax
    lda (rc4),y
    sbc (rc24),y
    tay
    txa
    clc
    adc rc23
    sta rc23
    tya
    adc #0
    asl rc23
    rol a
    sta qv
    jsr qptr
    lda #0                  ; window rc18:rc17:rc16:rc19 = R * 256, minus q * D
    sta rc19
    QSUB 0, rc19, rc16
    QSUB 1, rc16, rc17
    QSUB 2, rc17, rc18
qcor:                       ; while the window >= D: subtract, q up
    lda rc18
    bne :+
    lda rc17
    cmp rc22
    bne qc2
    lda rc16
    cmp rc21
    bne qc2
    lda rc19
    cmp rc20
qc2:
    bcc qnext
:   sec
    lda rc19
    sbc rc20
    sta rc19
    lda rc16
    sbc rc21
    sta rc16
    lda rc17
    sbc rc22
    sta rc17
    bcs :+
    dec rc18
:   inc qv
    jmp qcor
qnext:
    lda rc17
    sta rc18
    lda rc16
    sta rc17
    lda rc19
    sta rc16
    lda qv
    pha
    dec dcnt
    beq :+
    jmp qdig
:   asl rc16                ; guard and sticky from 2R against D; X = 2 when R != 0
    rol rc17
    rol rc18
    ldx #0
    bcs qabove
    lda rc18
    ora rc17
    ora rc16
    beq qgs
    ldx #2                  ; R != 0
    lda rc18
    cmp rc22
    bne :+
    lda rc17
    cmp rc21
    bne :+
    lda rc16
    cmp rc20
:   bcc qbelow
qabove:
    ldx #2
    lda #$81
    bne qgs
qbelow:
    lda #1
qgs:
    sta rc16
    pla
    sta rc17
    pla
    sta rc18
    pla
    sta rc19
    pla
    sta e16hi
    pla
    sta e16lo
    pla
    sta rsg
    plp
    bcc :+                  ; integer digit 1: the block is 1:q1:q2:q3, one place right; guard = q3's last bit
    stx rc16
    ror rc19
    ror rc18
    ror rc17
    ror rc16
:   jmp mdtail2
.else
    lda rc16                ; R = rc23, rc24 and A (top byte); D = rc20..22
    sta rc23
    lda rc17
    sta rc24
    ldy #1                  ; three 8-bit quotient groups, each collected in rc4 behind a sentinel bit, go to rc16+X
    sty rc4
    ldx #3
    lda rc18
    cmp rc22                ; ratio < 1: one step down, so the first quotient bit is always 1
    bne :+
    ldy rc24
    cpy rc21
    bne :+
    ldy rc23
    cpy rc20
:   bcs dsub
    ldy e16lo
    bne :+
    dec e16hi
:   dec e16lo
    jmp dnext
dloop:
    cmp rc22                ; compare first: the top byte nearly always decides, and only a quotient bit of 1 pays for the subtract
    bne dcmp
    ldy rc24
    cpy rc21
    bne dcmp
    ldy rc23
    cpy rc20
dcmp:
    bcc dno                 ; R < D: quotient bit 0 (carry clear)
dsub:
    tay                     ; carry is set: R - D, and the quotient bit 1 is the carry left by the last sbc
    lda rc23
    sbc rc20
    sta rc23
    lda rc24
    sbc rc21
    sta rc24
    tya
    sbc rc22
dno:
    rol rc4
    bcs dgroup
dnext:
    asl rc23
    rol rc24
    rol a
    bcc dloop
    tay                     ; R overflowed 24 bits: the next bit is 1 and R - D is exact modulo 2^24
    lda rc23
    sbc rc20
    sta rc23
    lda rc24
    sbc rc21
    sta rc24
    tya
    sbc rc22
    sec
    bcs dno
dgroup:                     ; the sentinel fell out: rc4 holds the group
    ldy rc4
    sty rc16,x
    ldy #1
    sty rc4
    dex
    bne dnext
    asl rc23                ; guard and sticky from 2R against D
    rol rc24
    rol a
    bcs dabove
    cmp rc22                ; 2R = D cannot happen: the quotient's odd part would divide ma's
    bne :+
    ldy rc24
    cpy rc21
    bne :+
    ldy rc23
    cpy rc20
:   bcc dbelow
dabove:
    lda #$81
    bne dst
dbelow:
    ora rc24
    ora rc23
    beq dst
    lda #1
dst:
    sta rc16
    jmp mdtail              ; the tail was the next block when this and the multiply were one file
.endif
.ifdef SF_DIV_LUT
.pushseg
.bss
qv:  .res 1
dcnt: .res 1
.popseg
.endif
