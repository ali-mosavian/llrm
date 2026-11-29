//! An acquire load had no memory effects (`memory::of`), so LICM took the
//! plain load of `@data` that follows it out of the spin loop: the reader
//! saw `@data` from before the flag was published.
use llrm_transforms::licm::Licm;

#[test]
fn test_a_load_after_an_acquire_load_stays_in_the_loop() {
    let text = include_str!("fixtures/acquire_spin_loop.ll");
    let mut module = llrm_mir::parse::module(text).expect("parses");
    let mut passes = llrm_mir::passes::PassManager::default();
    passes.add(Licm { apply: true, speculate: true });
    passes.run_module(&mut module, std::rc::Rc::new(llrm_mir::target::Neutral)).expect("licm");
    let after = llrm_mir::print::module(&module);
    let spin = after.split("h:").nth(1).expect("the loop").split("exit:").next().unwrap();
    assert!(spin.contains("load atomic i32, ptr @flag acquire"), "{after}");
    assert!(spin.contains("load i32, ptr @data"), "{after}");
}
