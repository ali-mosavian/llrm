//! `isGuaranteedNotToBeUndefOrPoison` and `canCreateUndefOrPoison` were a
//! hand list (SD213): a load of a defined pointer counted as defined where the
//! pin's table has no `LOAD`; a shift by a masked amount, a rotate, a count of
//! a non-zero value and a disjoint `or` were each answered as the list had
//! them, not as the pin's tables do. Each test is a freeze the pin folds one
//! way and the list the other.

use super::super::dag_combiner::{CombineHooks, CombineLevel, DagCombiner};
use super::super::poison::{self, Assume};
use super::*;
use crate::backend::selectiondag::{MemBase, MemInfo};

struct Pushes;

impl CombineHooks for Pushes {
    fn push_freeze_through_operands(&self) -> bool {
        true
    }
}

struct PushesAndTrustsLoads;

impl CombineHooks for PushesAndTrustsLoads {
    fn push_freeze_through_operands(&self) -> bool {
        true
    }

    fn loads_are_defined(&self) -> bool {
        true
    }
}

/// `x << y` for registers: a poison value when `y` is out of range.
fn maybe_poison(dag: &mut SelectionDAG) -> SDValue {
    let (x, y) = (dag.get_register(EVT::I32, 5), dag.get_register(EVT::I32, 6));
    dag.get_node(ISD::Shl, EVT::I32, &[x, y])
}

fn combine(
    dag: &mut SelectionDAG,
    root: SDValue,
) -> SDValue {
    dag.set_root(root);
    DagCombiner::new(dag, &mut Pushes, CombineLevel::BeforeLegalizeTypes).run();
    dag.get_root()
}

/// The pin's table has no `LOAD`: `freeze (load p)` was `load p` here, so a
/// load of uninitialised memory lost its freeze.
#[test]
fn a_frozen_load_stays_frozen() {
    let mut dag = dag();
    let (ptr, chain) = (dag.get_register(EVT::I32, 7), dag.entry_node());
    let info = MemInfo {
        mem_vt: EVT::I32,
        align: 4,
        volatile: false,
        base: MemBase::Stack(0),
        ext: None,
        space: 0,
        ordering: None,
    };
    let load = dag.get_load(EVT::I32, chain, ptr, info);
    let frozen = dag.get_node(ISD::Freeze, EVT::I32, &[load]);
    let root = combine(&mut dag, frozen);
    assert_eq!(dag.opcode(root), ISD::Freeze, "{}", dag.dump());
    assert!(!poison::guaranteed_not_undef_or_poison(&dag, Assume::default(), load, 0));
}

/// A shift by `y & 7` of a 32-bit value is in range
/// (`getValidMaximumShiftAmount` from the amount's known bits): the shift makes
/// no poison and the freeze is dropped. The list asked for a constant amount,
/// so the freeze stayed.
#[test]
fn a_frozen_shift_by_a_masked_amount_is_the_shift() {
    let mut dag = dag();
    let (x, y) = (dag.get_register(EVT::I32, 5), dag.get_register(EVT::I32, 6));
    let seven = dag.get_constant(7, EVT::I32);
    let amount = dag.get_node(ISD::And, EVT::I32, &[y, seven]);
    let shifted = dag.get_node(ISD::Shl, EVT::I32, &[x, amount]);
    let frozen = dag.get_node(ISD::Freeze, EVT::I32, &[shifted]);
    let root = combine(&mut dag, frozen);
    assert_eq!(dag.opcode(root), ISD::Shl, "{}", dag.dump());
}

/// `freeze (rotl (x << y), 3)`: a rotate makes no poison, so the freeze moves
/// to the one operand that may be. The list did not name `rotl`.
#[test]
fn a_freeze_of_a_rotate_moves_to_its_operand() {
    let mut dag = dag();
    let shifted = maybe_poison(&mut dag);
    let three = dag.get_constant(3, EVT::I32);
    let rotated = dag.get_node(ISD::Rotl, EVT::I32, &[shifted, three]);
    let frozen = dag.get_node(ISD::Freeze, EVT::I32, &[rotated]);
    let root = combine(&mut dag, frozen);
    assert_eq!(dag.opcode(root), ISD::Rotl, "{}", dag.dump());
    assert_eq!(dag.opcode(dag.operand(root, 0)), ISD::Freeze, "{}", dag.dump());
}

/// `freeze (uaddsat (x << y), 1)` likewise (a saturating add is in the pin's
/// table).
#[test]
fn a_freeze_of_a_saturating_add_moves_to_its_operand() {
    let mut dag = dag();
    let shifted = maybe_poison(&mut dag);
    let one = dag.get_constant(1, EVT::I32);
    let sum = dag.get_node(ISD::UAddSat, EVT::I32, &[shifted, one]);
    let frozen = dag.get_node(ISD::Freeze, EVT::I32, &[sum]);
    let root = combine(&mut dag, frozen);
    assert_eq!(dag.opcode(root), ISD::UAddSat, "{}", dag.dump());
    assert_eq!(dag.opcode(dag.operand(root, 0)), ISD::Freeze, "{}", dag.dump());
}

/// `disjoint` is a poison-generating flag: `freeze (or disjoint a, b)` is an
/// `or` without it, not the flagged `or`. Only `nuw`, `nsw` and `exact`
/// counted.
#[test]
fn a_frozen_disjoint_or_loses_the_flag() {
    let mut dag = dag();
    let (a, b) = (dag.get_register(EVT::I32, 5), dag.get_register(EVT::I32, 6));
    let or = dag.get_node_flags(ISD::Or, EVT::I32, &[a, b], SDNodeFlags::DISJOINT);
    let frozen = dag.get_node(ISD::Freeze, EVT::I32, &[or]);
    let root = combine(&mut dag, frozen);
    assert_eq!(dag.opcode(root), ISD::Or, "{}", dag.dump());
    assert_eq!(dag.node(root).flags, SDNodeFlags::default(), "{}", dag.dump());
}

/// `cttz_zero_poison` of a value known to be non-zero (`x | 1`) is defined;
/// of a register it is poison at zero.
#[test]
fn a_count_with_a_zero_poison_is_defined_for_a_known_nonzero_operand() {
    let mut dag = dag();
    let (x, one) = (dag.get_register(EVT::I32, 5), dag.get_constant(1, EVT::I32));
    let nonzero = dag.get_node(ISD::Or, EVT::I32, &[x, one]);
    let counted = dag.get_node(ISD::CtTzZeroPoison, EVT::I32, &[nonzero]);
    let plain = dag.get_node(ISD::CtTzZeroPoison, EVT::I32, &[x]);
    assert!(poison::guaranteed_not_undef_or_poison(&dag, Assume::default(), counted, 0));
    assert!(!poison::guaranteed_not_undef_or_poison(&dag, Assume::default(), plain, 0));
}

/// `extractelt (build_vector a, x << y), 0` reads the lane that is defined:
/// the pin demands one lane of the build vector. Asking every lane called the
/// vector possibly poison.
#[test]
fn an_extract_of_a_defined_lane_is_defined() {
    let mut dag = dag();
    let vt = EVT::vector(MVT::I32, 2);
    let defined = dag.get_register(EVT::I32, 5);
    let poisonous = maybe_poison(&mut dag);
    let vector = dag.get_build_vector(vt, &[defined, poisonous]);
    let (zero, one) = (dag.get_constant(0, EVT::I32), dag.get_constant(1, EVT::I32));
    let first = dag.get_node(ISD::ExtractElement, EVT::I32, &[vector, zero]);
    let second = dag.get_node(ISD::ExtractElement, EVT::I32, &[vector, one]);
    assert!(poison::guaranteed_not_undef_or_poison(&dag, Assume::default(), first, 0));
    assert!(!poison::guaranteed_not_undef_or_poison(&dag, Assume::default(), second, 0));
}

/// An assertion makes poison where it fails; an add without flags makes none.
#[test]
fn an_assertion_can_create_poison_and_a_plain_add_cannot() {
    let mut dag = dag();
    let x = dag.get_register(EVT::I32, 5);
    let ty = dag.get_value_type_node(EVT::I8);
    let asserted = dag.get_node(ISD::AssertSext, EVT::I32, &[x, ty]);
    assert!(poison::can_create_undef_or_poison(&dag, asserted, false, 0));
    let sum = dag.get_node(ISD::Add, EVT::I32, &[x, x]);
    assert!(!poison::can_create_undef_or_poison(&dag, sum, true, 0));
}

/// `ctls`, `fminnum` and `fmaxnum` make no poison of their own (the pin's
/// `canCreateUndefOrPoison`). They were left out of the table, so a freeze of
/// one stayed though its operands were defined.
#[test]
fn a_sign_bit_count_and_a_float_min_or_max_create_no_poison() {
    let mut dag = dag();
    let (x, f) = (dag.get_register(EVT::I32, 5), dag.get_register(EVT::Simple(MVT::F64), 6));
    for (op, vt, operands) in [
        (ISD::CtLs, EVT::I32, vec![x]),
        (ISD::FMinNum, EVT::Simple(MVT::F64), vec![f, f]),
        (ISD::FMaxNum, EVT::Simple(MVT::F64), vec![f, f]),
    ] {
        let node = dag.get_node(op, vt, &operands);
        assert!(poison::guaranteed_not_undef_or_poison(&dag, Assume::default(), node, 0), "{op:?}");
    }
}

/// DEVIATE SD213-OS: a target that trusts loads (x86 at -Os) drops the freeze
/// of a load through a defined pointer, as the list did before the translation;
/// the pin's table, the default, keeps it (`a_frozen_load_stays_frozen`).
#[test]
fn a_target_that_trusts_loads_drops_the_freeze_of_a_load() {
    let mut dag = dag();
    let (ptr, chain) = (dag.get_register(EVT::I32, 7), dag.entry_node());
    let info = MemInfo {
        mem_vt: EVT::I32,
        align: 4,
        volatile: false,
        base: MemBase::Stack(0),
        ext: None,
        space: 0,
        ordering: None,
    };
    let load = dag.get_load(EVT::I32, chain, ptr, info);
    let frozen = dag.get_node(ISD::Freeze, EVT::I32, &[load]);
    dag.set_root(frozen);
    DagCombiner::new(&mut dag, &mut PushesAndTrustsLoads, CombineLevel::BeforeLegalizeTypes).run();
    assert_eq!(dag.get_root(), load, "{}", dag.dump());
}
