; zero-page cells and block layout shared by sf32.s and the multiply and divide members (sf32_muldiv.s, sf32_mulbody.s, sf32_divbody.s)
rc0 = $80
rc2 = $82
rc3 = $83
rc4 = $84
rc5 = $85
rc6 = $86
rc7 = $87
rc8 = $88
rc9 = $89
rc16 = $90
rc17 = $91
rc18 = $92
rc19 = $93
rc20 = $94
rc21 = $95
rc22 = $96
rc23 = $97
rc24 = $98
rc25 = $99

; operand blocks: guard, m0, m1, m2 (m2 bit 7 is the implicit one when normal)
blkA = rc16
blkB = rc20
ea   = rc24
eb   = rc25
sa   = rc2              ; sign of a, $80 or 0 (valid once a is unpacked)
sb   = rc3
re   = rc4              ; result exponent
rsg  = rc5              ; result sign
tmp  = rc6
tm2  = rc7
fl   = rc16             ; special path only: blocks are dead there
ca   = rc17
fx   = rc18

; b's high two bytes: in rc8/rc9 (the cores' own convention) or, with STACKB, the caller's stack words at (rc0)+0 and +1
.ifdef STACKB
.macro BHI0
    ldy #0
    lda (rc0),y
.endmacro
.macro BHI1
    ldy #1
    lda (rc0),y
.endmacro
.macro BHI1_EOR
    ldy #1
    eor (rc0),y
.endmacro
.else
.macro BHI0
    lda rc8
.endmacro
.macro BHI1
    lda rc9
.endmacro
.macro BHI1_EOR
    eor rc9
.endmacro
.endif
