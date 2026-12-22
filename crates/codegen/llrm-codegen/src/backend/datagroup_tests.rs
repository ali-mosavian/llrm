//! The data group's constant read from the register that holds it.

use std::sync::Arc;

use llrm_lir::registers::RegId;

use super::GroupFromRegister;
use crate::model::ir::{Imm, Loc, Operation, Reg, Semantics};
use crate::model::lir::{Insn, LirBlock, LirBody};
use crate::model::passes::LIRTransform;
use crate::objectfile::module::{Addr, Space};
use crate::support::hash::IndexMap;

fn word(register: RegId) -> Loc {
    Loc::Reg(Reg { register, width: 2 })
}

/// The selector of segment group `index`: 0 is DGROUP, the others are a far
/// global's own.
fn group(index: i64) -> Loc {
    Loc::Imm(Imm { value: 0, width: 2, address: Some(Addr { index, ..Addr::new(Space::Group, 0) }) })
}

fn insn(
    at: i64,
    op: Operation,
    name: &str,
    dests: Vec<Loc>,
    source: Loc,
) -> Arc<Insn> {
    let what = Semantics { name: Some(name.into()), dests, sources: vec![source], ..Semantics::new(op) };
    Arc::new(Insn::new(at, Some((at, at + 3)), Some(what), vec![], vec![]))
}

/// The source of each instruction after the phase.
fn sources(
    insns: Vec<Arc<Insn>>,
    size: bool,
) -> Vec<Loc> {
    let body =
        LirBody::new("datagroup", 0, vec![LirBlock::new(0, insns).into()], IndexMap::default(), IndexMap::default());
    let made = GroupFromRegister { data: Some(RegId::DS), size }.transform(body).unwrap();
    made.blocks[0].insns.iter().map(|one| one.what.as_ref().unwrap().sources[0].clone()).collect()
}

fn load_es(at: i64) -> Arc<Insn> {
    insn(at, Operation::Move, "mov", vec![word(RegId::ES)], group(0))
}

/// ES was loaded by `push DGROUP; pop es`, 4 bytes and a relocation, before
/// every string move of near data at -Os; DS holds the same selector and
/// `push ds; pop es` is 2 bytes. A far pointer's push was 3 bytes for 1.
#[test]
fn at_size_the_group_is_read_from_the_register_that_holds_it() {
    let push = insn(3, Operation::Push, "push", vec![], group(0));
    let ax = insn(6, Operation::Move, "mov", vec![word(RegId::AX)], group(0));
    assert_eq!(sources(vec![load_es(0), push, ax], true), [word(RegId::DS), word(RegId::DS), word(RegId::DS)]);
}

/// A push of a segment register is 3 clocks on a 486, of a constant 1.
#[test]
fn at_speed_the_constant_stays() {
    assert_eq!(sources(vec![load_es(0)], false), [group(0)]);
}

/// DS holds no other group's selector, and none at all once the body used it
/// for one of its own.
#[test]
fn a_far_segment_and_a_body_that_writes_the_register_keep_the_constant() {
    let far = insn(0, Operation::Move, "mov", vec![word(RegId::ES)], group(3));
    assert_eq!(sources(vec![far], true), [group(3)]);
    let taken = insn(3, Operation::Move, "mov", vec![word(RegId::DS)], word(RegId::BX));
    assert_eq!(sources(vec![load_es(0), taken], true), [group(0), word(RegId::BX)]);
}
