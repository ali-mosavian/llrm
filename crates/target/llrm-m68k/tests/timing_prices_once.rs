//! `cost_on_counted` parsed the instruction text and walked the timing table on
//! every ask: `extension_cost` 72 times (2.2 M), `switchprice::one` 328 times
//! (1.5 M) of grep's 126 M compile instructions at -O2 68020, the same answer
//! each time.

use llrm_m68k::compile::{Options, items_bytes, items_with};
use llrm_m68k::isa::Cpu;
use llrm_m68k::timing::{cost_on, priced_texts};

#[test]
fn an_instruction_text_is_priced_once_however_often_it_is_asked_for() {
    let before = priced_texts();
    for _ in 0..50 {
        let _ = cost_on(Cpu::M68020, "moveq #0, %d0", 2, false);
        let _ = cost_on(Cpu::M68020, "move.w %d1, %d0", 2, false);
    }
    let priced = priced_texts() - before;
    assert!(priced <= 2, "{priced} prices for 2 distinct texts asked 100 times");
}

/// Each trial encoded both its builds again to size them, and five passes
/// kept their own copy of the pricing: 3% of the instructions of a 68000 -Os
/// compile of 125 C modules. A second build of the same function meets only
/// instructions already sized.
#[test]
fn an_instruction_sized_once_is_not_encoded_again_by_a_trial() {
    let mut module = llrm_mir::parse::module(include_str!("sext_acc_ir.ll")).expect("parses");
    llrm_mir::parse::upgrade_lifetimes(&mut module);
    let encodings = || {
        let before = llrm_m68k::encode::encodings();
        let options = Options { size: true, ..Options::default() };
        items_bytes(&items_with(&module, "f", llrm_m68k::dagisel::hooks::Cpu::M68000, options).expect("compiles"));
        llrm_m68k::encode::encodings() - before
    };
    assert!(encodings() > 0, "premise: the first build sizes its instructions");
    assert_eq!(encodings(), 0, "the second build encoded instructions the first had sized");
}
