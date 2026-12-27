//! A long `x + 1` or `x - 1` steps the byte above only when the one below
//! wrapped: one run in 256 takes more than the first step and its branch. The
//! estimate priced every line of the ladder, so a stepped counter cost 26
//! clocks a run against the 8 it takes (`div_constants_ulong` -O2: the
//! clocks of a judged trial favoured the carry chain and measured 529,146
//! clocks worse).

use llrm_6502::dagisel::hooks::Cpu;
use llrm_6502::timing::{estimate, estimate_calling};

fn clocks(text: &str) -> u64 {
    estimate(Cpu::Mos6502, text).unwrap_or_else(|e| panic!("{e}")).cycles
}

#[test]
fn an_incrementing_ladder_costs_its_first_step_and_the_branch_over_the_rest() {
    let text = "f:\n  inc rc20\n  bne _pa1\n  inc rc21\n  bne _pa1\n  inc rc22\n  bne _pa1\n  inc rc23\n_pa1:\n  rts\n";
    // inc zp 5, bne taken 3, rts 6
    assert_eq!(clocks(text), 14);
}

#[test]
fn a_decrementing_ladder_costs_its_tests_up_to_the_first_nonzero_byte() {
    let text = "f:\n  lda rc20\n  bne _pa1_0\n  lda rc21\n  bne _pa1_1\n  lda rc22\n  bne _pa1_2\n  dec rc23\n_pa1_2:\n  dec rc22\n_pa1_1:\n  dec rc21\n_pa1_0:\n  dec rc20\n  rts\n";
    // lda zp 3, bne taken 3, dec zp 5, rts 6
    assert_eq!(clocks(text), 17);
}

#[test]
fn a_branch_to_another_label_still_runs_what_it_skips() {
    let text = "f:\n  lda rc20\n  bne skip\n  inc rc21\nskip:\n  rts\n";
    // lda 3, bne not taken 2, inc 5, rts 6
    assert_eq!(clocks(text), 16);
}

/// The page walk's rival for `strcmp` enters its loop at the last step's label
/// (`beq _pa2`): the lines over it, the head of the loop and both steps, were
/// read as a step's rare byte and cost nothing, and the pointer walk priced 246
/// clocks against the page walk's 335. Only a step's own lines are skipped.
#[test]
fn a_branch_into_a_loop_at_a_steps_label_skips_nothing() {
    let entered = |entry: &str| {
        format!(
            "f:\n  ldy #0\n{entry}f_b1:\n  cpx #0\n  beq f_b2\n  inc rc2\n  bne f_pa1\n  inc rc3\nf_pa1:\n  lda (rc2),y\n  bne f_b1\nf_b2:\n  rts\n"
        )
    };
    // a branch down is priced not taken: 2
    assert_eq!(clocks(&entered("  beq f_pa1\n")), clocks(&entered("")) + 2);
}

/// `jmp memset` in the tail runs the routine as `jsr` does: it was priced 3
/// clocks, so a fill by call looked free against any loop.
#[test]
fn a_routine_entered_by_a_jump_costs_its_clocks() {
    let clocks = |text: &str| estimate_calling(Cpu::Mos6502, text, &[("memset", 220)], None).unwrap().cycles;
    assert_eq!(clocks("f:\n  jmp memset\n"), 223);
    assert_eq!(clocks("f:\n  jsr memset\n  rts\n"), 232);
}
