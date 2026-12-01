target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16"

; The low word of a long shift: the 16-bit xor reads the shift's register
; through a copy from 32 to 16 bits (bit_test.c `flip_bit`).
define zeroext i16 @flip_bit(i32 %n) {
  %bit = shl nuw nsw i32 1, %n
  %low = trunc nuw nsw i32 %bit to i16
  %r = xor i16 %low, 1056
  ret i16 %r
}
