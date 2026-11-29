//! headless.c's `push` at wasm -O2: InstCombine erased its `store atomic ...
//! release` as dead (atomics had no memory effects), so `key_tail` never
//! moved and the QB key-wait loop never saw a key.
use llrm_mir::passes::PassManager;
use llrm_transforms::combine_pass::Combine;

#[test]
fn test_a_release_store_with_no_reader_in_its_function_stays() {
    let text = include_str!("fixtures/release_store_of_a_global.ll");
    let mut module = llrm_mir::parse::module(text).expect("parses");
    let mut manager = PassManager::default();
    manager.add(Combine { enabled: true, phi_constant_users: false });
    manager.run_module(&mut module, std::rc::Rc::new(llrm_mir::target::Neutral)).expect("runs");
    let after = llrm_mir::print::module(&module);
    assert!(after.contains("store atomic i32 %2, ptr @g release"), "{after}");
}
