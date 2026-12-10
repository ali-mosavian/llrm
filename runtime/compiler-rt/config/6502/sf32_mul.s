; __mulsf3 for the llrm-6502 convention (A:X first): a in A:X (low word) and rc2:rc3 (high word), b in rc4:rc5 and rc6:rc7; result A:X:rc2:rc3.
; One routine per member, so a program that adds links the add core and not the multiply/divide core (sf32_muldiv.s, 738 B). The operand
; shuffle shared by the four is sf32_abi.s.

.setcpu "6502"
.import sf_mul_c, in89, out89
.export __mulsf3

__mulsf3:
    jsr in89
    jsr sf_mul_c
    jmp out89
