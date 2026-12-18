//! A `select` of vectors had no price on any target: `select_cost` took the
//! type through `Ty::of`, which is `None` for a vector, so a loop holding
//! `select <16 x i1>, <16 x i8>` was "not computed" to the unroller and was
//! never unrolled where the pin unrolls it (size 38 < 300, trip count 4). The
//! pin asks `getCmpSelInstrCost` of the vector type.

use llrm_mir::datalayout::DataLayout;
use llrm_mir::instructioncost::instruction_cost;
use llrm_mir::module::BlockId;
use llrm_mir::opcode::Opcode;
use llrm_mir::parse;
use llrm_mir::tti::{Cost, CostKind, Tti};

fn priced(tti: &dyn Tti) -> Cost {
    let module = parse::module("define <16 x i8> @f(<16 x i8> %a, <16 x i8> %b) {\nb:\n  %c = icmp eq <16 x i8> %a, %b\n  %s = select <16 x i1> %c, <16 x i8> %a, <16 x i8> %b\n  ret <16 x i8> %s\n}\n").expect("parses");
    let (_, _, function) = module.functions().next().expect("f");
    let select = function
        .iter_block(BlockId(0))
        .find(|&instruction| matches!(function.instruction(instruction).opcode, Opcode::Select))
        .expect("the select");
    instruction_cost(
        tti,
        &module.context,
        &DataLayout::default(),
        &module.globals,
        function,
        select,
        CostKind::CodeSize,
    )
}

#[test]
fn a_byte_vector_select_costs_its_xmm_registers_where_the_target_has_vectors() {
    let x86 = llrm_x86::tti::X86::of_cpu("x86-64").unwrap();
    assert_eq!(priced(&x86), Cost::of(3));
}

#[test]
fn a_vector_select_stays_invalid_where_the_target_takes_no_vectors() {
    let x86 = llrm_x86::tti::X86::of_cpu("i486").unwrap();
    assert_eq!(priced(&x86), Cost::INVALID);
}
