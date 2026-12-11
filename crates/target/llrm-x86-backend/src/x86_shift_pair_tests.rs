//! m16 `-Os` kept the pin's `srl (shl x, c1), c2` -> `and`: a 32-bit `shl 16;
//! shr 12` (8 B) became `shl 4` and a 32-bit `and` (11 B), +3 B in the
//! runtime's `ad` and +2 B in `far`: +16 B in every bench EXE (#11585).

use super::mask_form_is_no_larger;

#[test]
fn a_32_bit_pair_stays_two_shifts_where_the_mask_is_dearer() {
    assert!(!mask_form_is_no_larger(true, 16, 12, 32, 16), "shl 16; shr 12: 8 B against shl 4 + and imm32: 11 B");
}

#[test]
fn a_16_bit_pair_stays_two_shifts_where_the_mask_is_dearer() {
    assert!(!mask_form_is_no_larger(true, 4, 1, 16, 16), "shl 4; shr 1: 5 B against shl 3 + and 0x7ff8: 7 B");
}

#[test]
fn a_pair_of_equal_amounts_is_one_mask() {
    assert!(mask_form_is_no_larger(true, 16, 16, 32, 16), "shl 16; shr 16 is one movzx");
    assert!(mask_form_is_no_larger(true, 8, 8, 16, 16), "shl 8; shr 8 is one and with 0xff");
}

#[test]
fn a_narrow_mask_is_a_shift_and_a_byte_immediate() {
    assert!(mask_form_is_no_larger(true, 12, 14, 16, 16), "shr 2 + and 3: 6 B, the pair is 6 B");
}
