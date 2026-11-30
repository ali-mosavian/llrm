//! A dead carry save is dropped after allocation, not before: dropped before,
//! the free `a` made the allocator pick differently at each site of a repeated
//! sum chain and the outliner stopped sharing them (wide_shift_by_one -O2 843
//! -> 916 B, `jsr __outl_N` five times to none).

mod common;

use llrm_6502::driver::{Level, Request, assembly};

#[test]
fn a_repeated_sum_chain_is_still_one_outlined_routine() {
    // Outlined on bytes alone: the sites are in a loop, which the judge's rate
    // gives up at -O2 (`6502-OUTLINE-RATE`); what is tested is that they match.
    let mut request = Request::new(Level::O2);
    request.passes.push("-fno-outline".into());
    let text = assembly(include_str!("data/shared_sum_chain.ll"), &request).unwrap();
    let text = llrm_6502::outline::run_at(&text, None);
    assert!(text.matches("jsr __outl_").count() >= 3, "{text}");
}
