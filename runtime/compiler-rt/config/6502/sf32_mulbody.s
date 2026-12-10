; IEEE-754 binary32 multiply for the 6502, hand written: the multiply member of sf32_muldiv.s's family (the unpack, the special values and the
; rounding tail are in sf32_muldiv.s). Same ABI and scratch budget as sf32.s: a in rc2..rc5, b in rc6..rc9, result A:X:rc2:rc3.
; Multiply is Woz's shift-add on a 4-byte window (product top byte in A, one multiplier byte below it, which fills with product bits), the add
; carry re-enters through the chain's carry.

.setcpu "6502"
.include "sf32.inc"
.include "sf32_md.inc"
.import sf_round, sf_align, sf_retinf, sf_quiet
.import unp, mdspec, mdtail, mdtail2
.ifdef STACKB
.import unpb, in89, out89
.endif
.export sf_mul_c
.ifdef STACKB
.export __mulsf3
.endif
.ifdef SF_MUL_LUT
.import q1lo, q1hi, q2lo, q2hi, qptr
.endif

.ifdef SF_MUL_LUT
; add (row byte) * M[j] into the sum at cell lo and the cells above it
.macro QPROD j, lo
    ldy rc20+j
    sec
    lda (rc2),y
    sbc (rc6),y
    tax
    lda (rc4),y
    sbc (rc24),y
    tay
    txa
    clc
    adc lo
    sta lo
    tya
    QUP lo
.endmacro
.macro QUP lo                ; A + carry into the cell after lo, carry rippling up to rc19
.if lo = rc23
    adc rc16
    sta rc16
    bcc :+
    inc rc17
    bne :+
    inc rc18
    bne :+
    inc rc19
:
.elseif lo = rc16
    adc rc17
    sta rc17
    bcc :+
    inc rc18
    bne :+
    inc rc19
:
.elseif lo = rc17
    adc rc18
    sta rc18
    bcc :+
    inc rc19
:
.else
    adc rc19
    sta rc19
.endif
.endmacro
.endif

.segment "CODE"

sf_mul_c:
.ifdef STACKB
__mulsf3:
.endif
    MDENTRY 0, mulbody
; ---- multiply: C = rc16..18, M = rc20..22, P = rc19 (high) rc23 rc24 (low)
mulbody:
    tya
    clc
    adc rc25
    adc #127                ; 127 + na + nb
    sta rc4
    lda rc19
    clc
    adc rc23
    ldx #0
    bcc :+
    inx
:   sec
    sbc rc4
    sta e16lo
    txa
    sbc #0
    sta e16hi
.ifdef SF_MUL_NIB
; nibble products: x*y = nibt[x << 4 | y] (symmetric, so (c & $f0) | n indexes c's high nibble times n without shifts);
; n*c = lo + 16*hi per byte, so every term lands byte aligned in E (weight 1) or O (weight 16); P = E + 16*O
; E = rc2..rc7 (P0..P5), O = nibo (bss), nibble cells rc16..rc19
    lda rc5
    BHI1_EOR
    and #$80
    pha
    lda e16lo
    pha
    lda e16hi
    pha
    ldx #2
:   lda rc16,x              ; multiplicand nibbles: low ones in place, high ones masked
    and #$0f
    sta nibcl,x
    lda rc16,x
    and #$f0
    sta nibch,x
    dex
    bpl :-
    lda #0
    ldx #5
:   sta rc2,x
    sta nibo,x
    dex
    bpl :-
    inx
nrow:                       ; multiplier byte X: a = low nibble, h = high nibble
    lda rc20,x
    and #$0f
    sta rc16
    asl a
    asl a
    asl a
    asl a
    sta rc17                ; a << 4
    lda rc20,x
    and #$f0
    sta rc18                ; h << 4
    lsr a
    lsr a
    lsr a
    lsr a
    sta rc19
; E[x+i] += a * lo(c_i)
    clc
    lda rc17
    ora nibcl+0
    tay
    lda rc2+0,x
    adc nibt,y
    sta rc2+0,x
    lda rc17
    ora nibcl+1
    tay
    lda rc2+1,x
    adc nibt,y
    sta rc2+1,x
    lda rc17
    ora nibcl+2
    tay
    lda rc2+2,x
    adc nibt,y
    sta rc2+2,x
    bcc :+
    inc rc2+3,x
    bne :+
    inc rc2+4,x
    bne :+
    inc rc2+5,x
:
; O[x+i] += a * hi(c_i)
    clc
    lda nibch+0
    ora rc16
    tay
    lda nibo+0,x
    adc nibt,y
    sta nibo+0,x
    lda nibch+1
    ora rc16
    tay
    lda nibo+1,x
    adc nibt,y
    sta nibo+1,x
    lda nibch+2
    ora rc16
    tay
    lda nibo+2,x
    adc nibt,y
    sta nibo+2,x
    bcc :+
    inc nibo+3,x
    bne :+
    inc nibo+4,x
    bne :+
    inc nibo+5,x
:
; O[x+i] += h * lo(c_i)
    clc
    lda rc18
    ora nibcl+0
    tay
    lda nibo+0,x
    adc nibt,y
    sta nibo+0,x
    lda rc18
    ora nibcl+1
    tay
    lda nibo+1,x
    adc nibt,y
    sta nibo+1,x
    lda rc18
    ora nibcl+2
    tay
    lda nibo+2,x
    adc nibt,y
    sta nibo+2,x
    bcc :+
    inc nibo+3,x
    bne :+
    inc nibo+4,x
    bne :+
    inc nibo+5,x
:
; E[x+i+1] += h * hi(c_i)
    clc
    lda nibch+0
    ora rc19
    tay
    lda rc2+1,x
    adc nibt,y
    sta rc2+1,x
    lda nibch+1
    ora rc19
    tay
    lda rc2+2,x
    adc nibt,y
    sta rc2+2,x
    lda nibch+2
    ora rc19
    tay
    lda rc2+3,x
    adc nibt,y
    sta rc2+3,x
    bcc :+
    inc rc2+4,x
    bne :+
    inc rc2+5,x
    bne :+
    inc rc2+6,x
:
    inx
    cpx #3
    beq :+
    jmp nrow
:   ldy #4                  ; E += 16 * O
:   asl nibo
    rol nibo+1
    rol nibo+2
    rol nibo+3
    rol nibo+4
    rol nibo+5
    dey
    bne :-
    clc
    ldx #0
:   lda rc2,x
    adc nibo,x
    sta rc2,x
    inx
    txa
    eor #6
    bne :-
    lda rc7                 ; block P5..P2, sticky P1 | P0
    sta rc19
    lda rc6
    sta rc18
    lda rc5
    sta rc17
    lda rc4
    sta rc16
    ldx #1
    lda rc19
    bmi :+                  ; product >= 2: exponent up (X = 1)
    dex
    asl rc3                 ; else one place left, as the shift-add leaves it
    rol rc16
    rol rc17
    rol rc18
    rol rc19
:   lda rc3                 ; sticky before e16 takes rc2/rc3 back
    ora rc2
    beq :+
    lda #1
    ora rc16
    sta rc16
:   pla
    sta e16hi
    pla
    sta e16lo
    txa
    beq :+
    inc e16lo
    bne :+
    inc e16hi
:   pla
    sta rsg
    jmp mdtail2
.pushseg
.bss
nibcl: .res 3
nibch: .res 3
nibo:  .res 6
.segment "SFLUT"
nibt: .repeat 256, i
    .byte (i >> 4) * (i & 15)
.endrepeat
.popseg
.else
.ifdef SF_MUL_LUT
; quarter squares: x*y = q1[x+y] - q2[255-x+y], q1[n] = n*n/4, q2[n] = (n-255)^2/4; nine 8x8 products, 6-byte sum
; pointers (zero page, lo byte = the row's byte of a): rc2 q1 lo, rc4 q1 hi, rc6 q2 lo, rc24 q2 hi
; sum P0 = mp0 (bss), P1 = rc23, P2..P5 = rc16..rc19
    lda rc5                 ; sign, exponent, a's upper bytes: the pointers reuse their cells
    BHI1_EOR
    and #$80
    pha
    lda e16lo
    pha
    lda e16hi
    pha
    lda rc18
    pha
    lda rc17
    pha
    lda #>q1lo
    sta rc3
    lda #>q1hi
    sta rc5
    lda #>q2lo
    sta rc7
    lda #>q2hi
    sta rc25
    lda rc16
    ldx #0
    stx rc16
    stx rc17
    stx rc18
    stx rc19
    jsr qrow0
    pla
    jsr qptr
    QPROD 0, rc23
    QPROD 1, rc16
    QPROD 2, rc17
    pla
    jsr qptr
    QPROD 0, rc16
    QPROD 1, rc17
    QPROD 2, rc18
    pla
    sta e16hi
    pla
    sta e16lo
    lda rc19
    bmi :+                  ; product >= 2: exponent up
    asl rc23                ; else one place left, as the shift-add leaves it
    rol rc16
    rol rc17
    rol rc18
    rol rc19
    jmp :++
:   inc e16lo
    bne :+
    inc e16hi
:   lda rc23
    ora mp0
    beq :+
    lda #1
    ora rc16
    sta rc16
:   pla
    sta rsg
    jmp mdtail2
qrow0:                      ; row 0 into the zeroed sum: its first product is stored, not added
    jsr qptr
    ldy rc20
    sec
    lda (rc2),y
    sbc (rc6),y
    sta mp0
    lda (rc4),y
    sbc (rc24),y
    sta rc23
    QPROD 1, rc23
    QPROD 2, rc16
    rts
.else
    lda rc16                ; C - 1: each add enters with the multiplier bit (1) as its carry
    bne :++
    lda rc17
    bne :+
    dec rc18
:   dec rc17
:   dec rc16
    lda #0                  ; P2 lives in A
    sta rc23
    sta rc24
    ldx #$fd                ; rc23,x walks the multiplier bytes rc20..rc22 (zero-page wrap)
    clc
mbyte:
    ldy #2                  ; two passes of four bits per byte; nothing here touches the carry
    sty rc25
mloop:
.repeat 4
    ror a
    ror rc23
    ror rc24
    ror rc23,x              ; carry = multiplier bit; product bits fill the byte from the top
    bcc :+
    tay
    lda rc24
    adc rc16
    sta rc24
    lda rc23
    adc rc17
    sta rc23
    tya
    adc rc18
:
.endrepeat
    dec rc25
    bne mloop
    inx
    bne mbyte
    bcc mfin                ; the adds came one place early: V' = 2V; no carry out means V' < 2^48 and P is the mantissa
    ror a                   ; product >= 2: shift once more, exponent up
    ror rc23
    ror rc24
    ror rc22
    ror rc21
    inc e16lo
    bne mfin
    inc e16hi
mfin:
    sta rc19
    lda rc23
    sta rc18
    lda rc24
    sta rc17
    lda rc21
    ora rc20
    beq :+
    lda #1
:   ora rc22
    sta rc16                ; guard byte with the sticky bit
    jmp mdtail
.endif
.endif
.ifdef SF_MUL_LUT
.pushseg
.bss
mp0: .res 1
.popseg
.endif
