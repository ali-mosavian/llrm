; u64 __ashldi3c(u64 x, int n): the compact variant of ashldi3.s, the bit loop alone as llvm-mos writes it, for the levels that count bytes
; (routines.toml `[compact_bytes]`). Same layout: x0:x1 in A:X, x2..x7 in rc2..rc7, n at the caller's stack (rc0:rc1)+0 (read only),
; 0 <= n < 64; result A:X:rc2..rc7. A trip a bit: a count of 63 is 63 trips where ashldi3.s moves seven whole bytes first.

.setcpu "6502"
.export __ashldi3c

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

__ashldi3c:
    sta lo
    stx hi
    ldy #0
    lda (rc0),y
    tay
    beq done
trip:
    asl lo
    rol hi
    rol rc2
    rol rc3
    rol rc4
    rol rc5
    rol rc6
    rol rc7
    dey
    bne trip
done:
    lda lo
    ldx hi
    rts
