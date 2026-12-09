; i64 __ashrdi3c(i64 x, int n): the compact variant of ashrdi3.s, the bit loop alone as llvm-mos writes it, for the levels that count bytes
; (routines.toml `[compact_bytes]`). Same layout: x0:x1 in A:X, x2..x7 in rc2..rc7, n at the caller's stack (rc0:rc1)+0 (read only),
; 0 <= n < 64; result A:X:rc2..rc7. A trip a bit: a count of 63 is 63 trips where ashrdi3.s moves seven whole bytes first.

.setcpu "6502"
.export __ashrdi3c

rc0 = $80
rc2 = $82
rc3 = $83
rc4 = $84
rc5 = $85
rc6 = $86
rc7 = $87
lo = $90                ; rc16: x0
hi = $91                ; rc17: x1

.segment "CODE"

__ashrdi3c:
    sta lo
    stx hi
    ldy #0
    lda (rc0),y
    tay
    beq done
trip:
    lda rc7
    cmp #$80                ; the sign into the carry
    ror rc7
    ror rc6
    ror rc5
    ror rc4
    ror rc3
    ror rc2
    ror hi
    ror lo
    dey
    bne trip
done:
    lda lo
    ldx hi
    rts
