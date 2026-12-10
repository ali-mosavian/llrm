; The shared part of the binary32 multiply and divide for the 6502, hand written: operand unpack, special values, the rounding tail and the
; lookup tables (sf32_mulbody.s and sf32_divbody.s hold the two bodies and link only where a program multiplies or divides).
; Links with sf32.s (rounding, packing, shifts).
; Same ABI and scratch budget as sf32.s: a in rc2..rc5, b in rc6..rc9, result A:X:rc2:rc3.
;
; The tricks: mantissas are normalized once (denormals too) so both loops see 24-bit values with bit 23 set;
; multiply is Woz's shift-add on a 4-byte window (product top byte in A, one multiplier byte below it, which fills
; with product bits), the add carry re-enters through the chain's carry; divide compares first and subtracts only
; for a 1, R's top byte in A, 24 quotient bits in three sentinel groups (a ratio below 1 steps once first), guard and
; sticky from 2R against D; the exponent is a signed 16-bit sum that is range-checked once, in the shared tail.

.setcpu "6502"

.setcpu "6502"
.include "sf32.inc"
.include "sf32_md.inc"
.import sf_round, sf_align, sf_retinf, sf_quiet
.export unp, mdspec, mdtail, mdtail2
.ifdef STACKB
.export unpb
.endif
.if .defined(SF_MUL_LUT) .or .defined(SF_DIV_LUT)
.export q1lo, q1hi, q2lo, q2hi, qptr
.endif
.ifdef SF_DIV_LUT
.export rtab
.endif

.segment "CODE"

; ---- shared tail: block rc16..19 normalized, e16 = biased exponent of its top bit, sign from rc5/rc9
mdtail:
    lda rc5
    BHI1_EOR
    and #$80
    sta rsg
mdtail2:
    lda e16hi
    bmi mden
    bne mdinf
    lda e16lo
    beq mden
    cmp #255
    bcs mdinf
    sta re
    jmp sf_round
mdinf:
    jmp sf_retinf
mden:                       ; exponent <= 0: shift right by 1 - e, into the denormal range
    sec
    lda #1
    sbc e16lo
    tay
    lda #0
    sbc e16hi
    beq :+
    ldy #255
:   tya
    ldx #0
    jsr sf_align
    lda #1
    sta re
    jmp sf_round

.ifdef STACKB
; b without rc8/rc9: its low bytes in rc6:rc7, its high bytes in the caller's stack words; same results as unp at X = 4
unpb:
    ldy #0
    lda (rc0),y
    asl a
    iny
    lda (rc0),y
    rol a
    beq ubn
    cmp #$ff
    beq ubret
    sta rc23
    dey
    lda (rc0),y
    ora #$80
    sta rc22
    lda rc7
    sta rc21
    lda rc6
    sta rc20
    lda rc23
ubret:
    rts
ubn:
    dey
    lda (rc0),y
    and #$7f
    sta rc22
    ora rc7
    ora rc6
    beq ubret
    lda rc7
    sta rc21
    lda rc6
    sta rc20
    lda #1
    sta rc23
    jmp unw                 ; X = 4: unp's normalization
.endif

; ---- unpack operand at offset X (0 a, 4 b): mantissa rc16+X.., exponent rc19+X, Y = normalization shift
; returns Z set for zero, inf or NaN (the special path), else A = exponent
unp:
    ldy #0
    lda rc4,x
    asl a
    lda rc5,x
    rol a
    beq undn
    cmp #$ff
    beq unret
    sta rc19,x
    lda rc4,x
    ora #$80
    sta rc18,x
    lda rc3,x
    sta rc17,x
    lda rc2,x
    sta rc16,x
    lda rc19,x
unret:
    rts
undn:
    lda rc4,x
    and #$7f
    sta rc18,x
    ora rc3,x
    ora rc2,x
    beq unret               ; zero
    lda rc3,x
    sta rc17,x
    lda rc2,x
    sta rc16,x
    lda #1
    sta rc19,x
unw:
    lda rc18,x              ; a zero top byte moves up whole
    bne unl
    lda rc17,x
    sta rc18,x
    lda rc16,x
    sta rc17,x
    lda #0
    sta rc16,x
    tya
    clc
    adc #8
    tay
    bne unw
unl:
    lda rc18,x
    bmi unok
    asl rc16,x
    rol rc17,x
    rol rc18,x
    iny
    bne unl
unok:
    lda #1
    rts

; ---- zero, inf and NaN operands
; class of the operand at offset X in Y: 0 finite nonzero, 1 zero, 2 inf, 3 nan
mcls:
    ldy #0
    lda rc4,x
    asl a
    lda rc5,x
    rol a
    beq mzero
    cmp #$ff
    bne mcx
    ldy #2
    bne mman
mzero:
    ldy #1
mman:
    lda rc4,x
    and #$7f
    ora rc3,x
    ora rc2,x
    beq mcx
    cpy #1
    beq mden2
    ldy #3
    rts
mden2:
    ldy #0
mcx:
    rts
mdspec:
    ldx #0
    jsr mcls
    sty rc17
    ldx #4
    jsr mcls
    sty rc18
    lda rc17
    cmp #3
    bne :+
    ldx #0
    beq mq
:   lda rc18
    cmp #3
    bne :+
    ldx #4
mq: jmp sf_quiet
:   lda rc5
    eor rc9
    and #$80
    sta rc19
    lda opf
    bne dvsp
    lda rc17                ; multiply: zero times inf is invalid, any other inf gives inf, else zero
    clc
    adc rc18
    cmp #3
    beq inval
    lda rc17
    cmp #2
    beq rinf
    lda rc18
    cmp #2
    beq rinf
    bne rzero
dvsp:                       ; divide: 0/0 and inf/inf invalid, inf/x and x/0 inf, else zero
    lda rc17
    beq :+
    cmp rc18
    beq inval
:   lda rc17
    cmp #2
    beq rinf
    lda rc18
    cmp #2
    beq rzero
    cmp #1
    beq rinf
rzero:
    lda #0
    sta rc2
    lda rc19
    sta rc3
    lda #0
    tax
    rts
rinf:
    lda rc19
    sta rc5
    jmp sf_retinf
inval:
    lda #$c0
    sta rc2
    lda #$7f
    sta rc3
    lda #0
    tax
    rts
.if .defined(SF_MUL_LUT) .or .defined(SF_DIV_LUT)
qptr:
    sta rc2
    sta rc4
    eor #$ff
    sta rc6
    sta rc24
    rts
.pushseg
.segment "SFLUT"         ; page aligned (linker config)
q1lo: .repeat 512, n
    .byte <(n * n / 4)
.endrepeat
q1hi: .repeat 512, n
    .byte >(n * n / 4)
.endrepeat
q2lo: .repeat 512, n
    .byte <((n - 255) * (n - 255) / 4)
.endrepeat
q2hi: .repeat 512, n
    .byte >((n - 255) * (n - 255) / 4)
.endrepeat

.ifdef SF_DIV_LUT
rtab:                       ; 2^15 / (d + 1) for the divisor's top byte d = 128..255
.repeat 128, n
    .byte 32768 / (n + 129)
.endrepeat
.endif
.popseg
.endif
