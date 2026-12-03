//! A long `x + 1` or `x - 1` steps the byte above only when the one below
//! wrapped: one run in 256 takes more than the first step and its branch. The
//! estimate priced every line of the ladder, so a stepped counter cost 26
//! clocks a run against the 8 it takes (`div_constants_ulong` -O2: the
//! clocks of a judged trial favoured the carry chain and measured 529,146
//! clocks worse).

use llrm_6502::dagisel::hooks::Cpu;
use llrm_6502::timing::estimate;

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
