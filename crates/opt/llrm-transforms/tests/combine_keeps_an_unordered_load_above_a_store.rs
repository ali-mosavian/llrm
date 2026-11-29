//! InstCombine's sink took an unordered atomic load for one that reads no
//! memory and moved it into its user's block, below a store to the same cell:
//! the load then read the stored 5.
use llrm_mir::passes::PassManager;
use llrm_transforms::combine_pass::Combine;

#[test]
fn test_an_unordered_load_is_not_sunk_past_a_store_to_its_cell() {
    let text = "@g = global i32 0

define i32 @f(i1 %c) {
b0:
  %v = load atomic i32, ptr @g unordered, align 4
  store i32 5, ptr @g
  br i1 %c, label %t, label %e

t:
  ret i32 %v

e:
  ret i32 0
}
";
    let mut module = llrm_mir::parse::module(text).expect("parses");
    let mut manager = PassManager::default();
    manager.add(Combine { enabled: true, phi_constant_users: false });
    manager.run_module(&mut module, std::rc::Rc::new(llrm_mir::target::Neutral)).expect("runs");
    let after = llrm_mir::print::module(&module);
    let entry = after.split("b0:").nth(1).expect("entry").split("\n\n").next().unwrap();
    assert!(entry.contains("load atomic i32, ptr @g unordered"), "{after}");
}
