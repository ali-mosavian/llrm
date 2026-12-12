//! `<2 x i32>` and the other integer vectors narrower than a register had no
//! lane rows: an insert into one returned `None`, so an SLP tree gathering
//! two i32 values was "not priced" and dropped (QB `synth.c` -O3: 528 of them).
//! The pin legalizes the type and prices it (`X86TTIImpl::getVectorInstrCost`).

use llrm_mir::target::Tuning;
use llrm_mir::tti::{CostKind, LaneOp, Tti, Ty, VectorInstrContext, VectorTy};
use llrm_x86::tti::X86;

fn lane(
    op: LaneOp,
    count: u32,
    index: u32,
    into_poison: bool,
) -> Option<i64> {
    let tti = X86::of_cpu("x86-64").unwrap().with_tuning(Tuning { vector_float_costs: true, ..Tuning::PIN });
    let ty = VectorTy { lane: Ty::Int(32), count };
    tti.vector_instr_cost(op, ty, Some(index), into_poison, VectorInstrContext::None, CostKind::RecipThroughput)
        .map(|cost| cost.value)
}

/// The pin's `-passes='print<cost-model>'` on `insertelement <2 x i32> poison`
/// and `extractelement <2 x i32>`: 1 and 3, 1 and 2.
#[test]
fn a_two_lane_i32_vector_prices_its_lanes_as_the_pin() {
    assert_eq!(lane(LaneOp::Insert, 2, 0, true), Some(1));
    assert_eq!(lane(LaneOp::Insert, 2, 1, true), Some(3));
    assert_eq!(lane(LaneOp::Extract, 2, 0, false), Some(1));
    assert_eq!(lane(LaneOp::Extract, 2, 1, false), Some(2));
}

/// `getStoreMinimumVF` at x86-64 (pin: a chain of two `i8` stores is refused
/// "MaxVF (2) < MinVF (4)", pairs of `i16`, `i32`, `i64` are not): the floor a
/// store chain of each lane width starts from.
#[test]
fn a_store_chain_of_bytes_needs_four_lanes_and_wider_lanes_two() {
    let tti = X86::of_cpu("x86-64").unwrap().with_tuning(Tuning { vector_float_costs: true, ..Tuning::PIN });
    assert_eq!(tti.store_minimum_vf(16, Ty::Int(8), Ty::Int(8)), 4);
    assert_eq!(tti.store_minimum_vf(8, Ty::Int(16), Ty::Int(16)), 2);
    assert_eq!(tti.store_minimum_vf(4, Ty::Int(32), Ty::Int(32)), 2);
    assert_eq!(tti.store_minimum_vf(2, Ty::Int(64), Ty::Int(64)), 2);
}
