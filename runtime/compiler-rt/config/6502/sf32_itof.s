; 32-bit integer to binary32 for the 6502, hand written; links with sf32.s (rounding). One member, so a program that never converts an integer
; to a float does not link it. ABI as sf32.s: the argument in A:X and rc2:rc3 (moved to rc2..rc5 on entry), the result in A:X:rc2:rc3. Float to int truncates; out of range
; saturates, NaN gives 0 (matches lib/fp/f32/fix_si.c lib/fp/f32/float_si.c).

.setcpu "6502"
.include "sf32.inc"
.import sf_round, ax2cells
.export __floatsisf, __floatunsisf
.export sf_floatsisf_c, sf_floatunsisf_c   ; the cores: the argument already in rc2..rc5

.segment "CODE"

; ---- int to float: the integer becomes the rounding block (byte 0 is the guard byte), normalized to bit 31
__floatunsisf:
    jsr ax2cells
sf_floatunsisf_c:
    lda #0
    beq fcopy
__floatsisf:
    jsr ax2cells
sf_floatsisf_c:
    lda rc5
    and #$80
fcopy:
    sta rc6                 ; sign
    bne fneg
    lda rc2
    sta rc16
    lda rc3
    sta rc17
    lda rc4
    sta rc18
    lda rc5
    sta rc19
    jmp fabs
fneg:
    sec                     ; negate; 0x80000000 stays and is right as a magnitude
    lda #0
    sbc rc2
    sta rc16
    lda #0
    sbc rc3
    sta rc17
    lda #0
    sbc rc4
    sta rc18
    lda #0
    sbc rc5
    sta rc19
fabs:
    lda rc6
    sta rsg
    ldx #158                ; 127 + 31
    lda rc19
    bne fbits
    ora rc18
    ora rc17
    ora rc16
    bne fbyte
    tax                     ; zero
    sta rc2
    sta rc3
    rts
fbyte:                      ; top byte clear: move up a whole byte
    lda rc19
    bne fbits
    lda rc18
    sta rc19
    lda rc17
    sta rc18
    lda rc16
    sta rc17
    lda #0
    sta rc16
    txa
    sec
    sbc #8
    tax
    bne fbyte
fbits:
    lda rc19
    bmi fdone
:   dex
    asl rc16
    rol rc17
    rol rc18
    rol a
    bpl :-
fdone:
    sta rc19
    stx re
    jmp sf_round
