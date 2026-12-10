; Cells and the entry sequence shared by the multiply and divide members (sf32_mulbody.s, sf32_divbody.s); needs sf32.inc first.
; cells (rc16.. are free scratch in both routines)
e16lo = rc2             ; result exponent, signed 16 bit
e16hi = rc3
opf   = rc24            ; 0 multiply, 1 divide; special-value path only

; Unpack a and b, then fall into the special-value path when either is zero, inf or NaN; else branch to BODY. Each member carries its own copy
; (about 25 bytes) so that a program that multiplies does not link the divide, and the reverse.
.macro MDENTRY opn, body
    lda #opn
    sta opf
    ldx #0
    jsr unp
    beq mdsp
    sty rc25                ; normalization shift of a
    ldx #4
.ifdef STACKB
    jsr unpb
.else
    jsr unp
.endif
    bne body
mdsp:
.ifdef STACKB
    jsr in89
    jsr mdspec
    jmp out89
.else
    jmp mdspec
.endif
.endmacro
