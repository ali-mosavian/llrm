//! `llvm.scmp`/`llvm.ucmp` had no price on a target that expands them, so the
//! inliner counted a callee that holds one as free: with `foldSelectToCmp` on,
//! a soft-float compare helper was inlined at -O1 into every caller (x86-16,
//! 9 programs, +12,159 B). The pin prices them by
//! `getTypeBasedIntrinsicInstrCost`: two compares, then two extensions and a
//! `sub` (two selects where the target prefers them).

use llrm_mir::datalayout::DataLayout;
use llrm_mir::instructioncost::instruction_cost;
use llrm_mir::module::BlockId;
use llrm_mir::parse;
use llrm_mir::tti::{Basic, Cost, CostKind};

fn priced(name: &str) -> Cost {
    let source = format!(
        "declare i32 @llvm.{name}.i32.i32(i32, i32)\ndefine i32 @f(i32 %x, i32 %y) {{\nb:\n  %r = call i32 @llvm.{name}.i32.i32(i32 %x, i32 %y)\n  ret i32 %r\n}}\n"
    );
    let module = parse::module(&source).expect("parses");
    let (_, _, function) = module.functions().find(|(_, global, _)| global.name.as_deref() == Some("f")).expect("f");
    let call = function.iter_block(BlockId(0)).next().expect("the call");
    instruction_cost(
        &Basic,
        &module.context,
        &DataLayout::default(),
        &module.globals,
        function,
        call,
        CostKind::CodeSize,
    )
}

#[test]
fn a_signed_three_way_compare_is_priced_as_its_expansion() {
    let cost = priced("scmp");
    assert!(cost.valid, "{cost:?}");
    assert_eq!(cost, Cost::of(5));
}

#[test]
fn an_unsigned_three_way_compare_costs_the_same() {
    assert_eq!(priced("ucmp"), priced("scmp"));
}
