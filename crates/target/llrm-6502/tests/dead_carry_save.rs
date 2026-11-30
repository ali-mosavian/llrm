//! A dead carry save is dropped after allocation, not before: dropped before,
//! the free `a` made the allocator pick differently at each site of a repeated
//! sum chain and the outliner stopped sharing them (wide_shift_by_one -O2 843
//! -> 916 B, `jsr __outl_N` five times to none).

mod common;

use llrm_6502::driver::{Level, Request, assembly};

#[test]
fn a_repeated_sum_chain_allocates_alike_at_every_site() {
    // Outlined on bytes alone: the sites are in a loop, which the judge's rate
    // gives up at -O2 (`6502-OUTLINE-RATE`); what is tested is that they match.
    let mut request = Request::new(Level::O2);
    request.passes.push("-fno-outline".into());
    let text = assembly(include_str!("data/shared_sum_chain.ll"), &request).unwrap();
    let text = llrm_6502::outline::run_at(&text, None);
    assert!(text.matches("jsr __outl_").count() >= 3, "{text}");
}

/// The trial that decides where a dead carry save goes keeps the smaller
/// module: fixed_point -O2 is 7,905 B with the saves dropped after allocation,
/// 7,906 before; wide_shift_by_one 843 B after, 916 before. A trial that keeps
/// the larger one, or never the second, gives those bytes back.
#[test]
fn the_save_drop_trial_keeps_the_smaller_module_and_a_tie_the_first() {
    use llrm_6502::driver::save_drop_keeps_other;
    assert!(save_drop_keeps_other(7906, 7905), "after allocation is smaller: it is kept");
    assert!(!save_drop_keeps_other(7905, 7906), "before allocation is smaller: it is kept");
    assert!(!save_drop_keeps_other(7905, 7905), "a tie keeps the first");
}
