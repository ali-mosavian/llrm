//! What an index register or the flags already hold is not made again.

use llrm_6502::asm::Asm;
use llrm_6502::peephole::{drop_reloads, hoist_loop_constant, restore_from_index};
use llrm_6502::short_jump::jump_to_branch;

fn after(
    pass: fn(&mut Asm),
    text: &str,
) -> String {
    let mut asm = Asm::parse(text);
    pass(&mut asm);
    asm.text()
}

/// `k_strpbrk` -O2: `txa; pha; ...; pla` round a pointer's copy, 9 clocks on
/// each character of the string, while `x` held the byte all along.
#[test]
fn a_save_of_what_an_index_holds_is_a_transfer_back() {
    assert_eq!(
        after(restore_from_index, "  txa\n  pha\n  lda rc4\n  sta rc16\n  pla\n  cmp rc6\n"),
        "  txa\n  lda rc4\n  sta rc16\n  txa\n  cmp rc6\n"
    );
    assert_eq!(
        after(restore_from_index, "  tay\n  sta rc7\n  pha\n  lda rc4\n  sta rc16\n  pla\n  cmp rc6\n"),
        "  tay\n  sta rc7\n  lda rc4\n  sta rc16\n  tya\n  cmp rc6\n"
    );
}

#[test]
fn a_save_stays_where_the_index_or_the_stack_moves() {
    for text in [
        // the index is written, through a call too
        "  txa\n  pha\n  ldx rc4\n  stx rc16\n  pla\n  cmp rc6\n",
        "  txa\n  pha\n  jsr f\n  pla\n  cmp rc6\n",
        // `a` is no longer the index
        "  txa\n  asl a\n  pha\n  lda rc4\n  sta rc16\n  pla\n  cmp rc6\n",
        // another way in, another way out, a second byte on the stack
        "  txa\n  pha\nl:\n  lda rc4\n  pla\n  bne l\n",
        "  txa\n  pha\n  lda rc4\n  beq l\n  pla\n  cmp rc6\n",
        "  txa\n  pha\n  lda rc4\n  pha\n  pla\n  pla\n  cmp rc6\n",
    ] {
        assert_eq!(after(restore_from_index, text), text);
    }
}

/// `k_memmove` -O2: `lda rc6; sta rc16; stx rc7; lda rc16; bne`: the branch
/// reads the flags of the load, which the first load had set.
#[test]
fn a_reload_goes_where_the_flags_are_the_registers_already() {
    assert_eq!(
        after(drop_reloads, "  lda rc6\n  sta rc16\n  stx rc7\n  lda rc16\n  bne l\n"),
        "  lda rc6\n  sta rc16\n  stx rc7\n  bne l\n"
    );
    for text in [
        // the flags are of `x`, of a sum `a` no longer is, or come in by a
        // label
        "  lda rc6\n  ldx rc3\n  sta rc16\n  lda rc16\n  bne l\n",
        "  lda rc6\n  cmp #3\n  sta rc16\n  lda rc16\n  bne l\n",
        "m:\n  sta rc16\n  lda rc16\n  bne l\n",
    ] {
        assert_eq!(after(drop_reloads, text), text);
    }
}

/// `k_memmove` -O2: `ldy #0` on every trip of the backward copy, below the
/// step of the count, in a loop that writes `y` nowhere else.
#[test]
fn a_constant_below_the_top_of_a_loop_leaves_it() {
    assert_eq!(
        after(
            hoist_loop_constant,
            "  sta rc17\nl:\n  lda rc6\n  bne m\n  dex\nm:\n  dec rc6\n  ldy #0\n  lda (rc4),y\n  sta (rc16),y\n  txa\n  bne l\n  rts\n"
        ),
        "  sta rc17\n  ldy #0\nl:\n  lda rc6\n  bne m\n  dex\nm:\n  dec rc6\n  lda (rc4),y\n  sta (rc16),y\n  txa\n  bne l\n  rts\n"
    );
}

#[test]
fn a_constant_stays_where_the_loop_can_see_the_old_value() {
    for text in [
        // read before it is written, on the first trip
        "  sta rc17\nl:\n  sty rc6\n  ldy #0\n  lda (rc4),y\n  bne l\n  rts\n",
        // a way round it, out of the loop and inside it
        "  sta rc17\nl:\n  dec rc6\n  beq e\n  ldy #0\n  lda (rc4),y\n  bne l\ne:\n  rts\n",
        "  sta rc17\nl:\n  dec rc6\n  beq m\n  ldy #0\n  lda (rc4),y\nm:\n  dec rc7\n  bne l\n  rts\n",
        // a way into the middle
        "  beq m\n  sta rc17\nl:\n  dec rc6\n  ldy #0\nm:\n  lda (rc4),y\n  bne l\n  rts\n",
        // its flags are read
        "  sta rc17\nl:\n  dec rc6\n  ldy #0\n  beq l\n  rts\n",
        // read once, by a transfer: `lda #18` where it stands (idioms -O1)
        "  sta rc17\nl:\n  dec rc6\n  ldx #18\n  lda (rc4),y\n  txa\n  sta (rc4),y\n  bne l\n  rts\n",
        // tested at once (known_loads_walks -O2: `ldy #0; cpy #0; bne`)
        "  sta rc17\nl:\n  ldy #0\n  cpy #0\n  bne l\n  tya\n  rts\n",
        // another write
        "  sta rc17\nl:\n  dec rc6\n  ldy #0\n  lda (rc4),y\n  iny\n  cmp (rc4),y\n  bne l\n  rts\n",
    ] {
        assert_eq!(after(hoist_loop_constant, text), text);
    }
}

/// `k_strpbrk` -O2: `cpx #0; beq e; ...; txa; jmp l` is `bne l`, a byte less.
#[test]
fn a_jump_after_a_transfer_of_a_tested_register_is_a_branch() {
    let short = |text: &str| {
        let mut asm = Asm::parse(text);
        jump_to_branch(&mut asm);
        asm.text()
    };
    assert_eq!(
        short("  cpx #0\n  beq e\nb:\n  lda rc4\n  sta rc16\n  txa\n  jmp l\ne:\n  rts\nl:\n  rts\n"),
        "  cpx #0\n  beq e\nb:\n  lda rc4\n  sta rc16\n  txa\n  bne l\ne:\n  rts\nl:\n  rts\n"
    );
    assert_eq!(
        short("  tay\n  bne e\n  lda rc4\n  tya\n  jmp l\ne:\n  rts\nl:\n  rts\n"),
        "  tay\n  bne e\n  lda rc4\n  tya\n  beq l\ne:\n  rts\nl:\n  rts\n"
    );
    for text in [
        // another way in, a write since, a test of something else
        "  cpx #0\n  beq e\nl:\n  txa\n  jmp l\ne:\n  rts\n",
        "  cpx #0\n  beq e\n  dex\n  txa\n  jmp l\ne:\n  rts\nl:\n  rts\n",
        "  cpx #3\n  beq e\n  txa\n  jmp l\ne:\n  rts\nl:\n  rts\n",
        "  tay\n  bne e\n  lda rc4\n  tax\n  jmp l\ne:\n  rts\nl:\n  rts\n",
    ] {
        assert_eq!(short(text), text);
    }
}
