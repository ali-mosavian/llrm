//! DEVIATE z80-oz-best-of: -Oz keeps the -Os compile of a module when it is
//! smaller.

use llrm_z80::compile::{effective, module_priced, prepare, text_in};
use llrm_z80::driver::{Level, Request};

/// local_initializers: `sum` is called twice and a constant array fills
/// `numbers`. -Os inlines `sum` and folds the array away (215 B); -Oz, whose
/// inline threshold is 5, kept the calls and the array (319 B, +104 B over
/// -Os).
const IR: &str = include_str!("data/oz_larger_than_os.ll");

fn module(request: &Request) -> String {
    let prepared = prepare(IR, request).expect("prepares");
    let mut out = String::new();
    for (number, name) in prepared.names().enumerate() {
        out.push_str(&text_in(&prepared, name, number, request).expect("compiles"));
    }
    out.push_str(&llrm_z80::data::text(IR, request).expect("data"));
    out
}

#[test]
fn oz_is_never_larger_than_os_where_the_module_is_smaller_at_os() {
    let os = module(&Request::new(Level::Os));
    let plain = module(&Request { oz_best_of: false, ..Request::new(Level::Oz) });
    let oz = module(&Request::new(Level::Oz));
    assert!(
        plain.lines().count() > os.lines().count(),
        "the premise: -Oz alone is larger ({} vs {} lines)",
        plain.lines().count(),
        os.lines().count()
    );
    assert_eq!(oz, os, "-Oz kept its own larger compile");
}

const PRICED_BEFORE_ITS_TRIALS: [(&str, &str); 6] = [
    ("bitcount_u64", include_str!("data/oz_bitcount_u64.ll")),
    ("counter_compare_after_step", include_str!("data/oz_counter_compare_after_step.ll")),
    ("extension_chain_fused", include_str!("data/oz_extension_chain_fused.ll")),
    ("long_shift_by_bits", include_str!("data/oz_long_shift_by_bits.ll")),
    ("ssub_sat_i64_loop", include_str!("data/oz_ssub_sat_i64_loop.ll")),
    ("word_sign_zero_guard", include_str!("data/oz_word_sign_zero_guard.ll")),
];

/// The -Os candidate was priced before the LSR trial that its compile keeps,
/// 244 B high on long_shift_by_bits (4510 B, 4266 B as kept), and lost to an
/// -Oz of 4290 B: six programs came out -Oz 2 to 24 B larger than -Os.
fn bytes_at(
    level: Level,
    ir: &str,
) -> u32 {
    let request = effective(ir, &Request::new(level)).expect("chooses");
    module_priced(ir, &request).expect("prices").0
}

#[test]
fn oz_is_never_larger_than_os_where_the_lsr_trial_makes_os_smaller() {
    let larger: Vec<String> = PRICED_BEFORE_ITS_TRIALS
        .iter()
        .map(|(name, ir)| (name, bytes_at(Level::Oz, ir), bytes_at(Level::Os, ir)))
        .filter(|(_, oz, os)| oz > os)
        .map(|(name, oz, os)| format!("{name}: -Oz {oz} B, -Os {os} B"))
        .collect();
    assert!(larger.is_empty(), "{larger:?}");
}
