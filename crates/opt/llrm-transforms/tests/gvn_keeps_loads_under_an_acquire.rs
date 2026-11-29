//! A wasm spin loop at -O2: GVN's load PRE took the plain load of `@data`
//! out of the loop past the acquire load of `@flag`, because BasicAA gave an
//! atomic instruction no effect on memory. The reader kept the stale value.
use llrm_mir::passes::PassManager;
use llrm_transforms::gvn::Gvn;

#[test]
fn test_a_load_after_an_acquire_load_is_not_moved_out_of_the_loop() {
    let text = include_str!("fixtures/acquire_spin_rotated.ll");
    let mut module = llrm_mir::parse::module(text).expect("parses");
    let mut manager = PassManager::default();
    manager.add(Gvn::default());
    manager.run_module(&mut module, std::rc::Rc::new(llrm_mir::target::Neutral)).expect("runs");
    let after = llrm_mir::print::module(&module);
    // The block that loads `@data` is the one that branches back to itself.
    let spin = after.split("define i32 @spin").nth(1).expect("spin").split("\n}").next().unwrap();
    let looped = spin
        .split("\n\n")
        .any(
            |block| {
                let label = block.trim_start().split(':').next().unwrap_or("");
                block.contains("load i32, ptr @data") && block.contains(&format!("label %{label},"))
            },
        );
    assert!(looped, "{after}");
}
