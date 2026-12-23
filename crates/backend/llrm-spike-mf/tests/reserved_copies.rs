//! `fold_reserved_copies`: a copy of a reserved register is read as the
//! register, unless the register is written while the copy is live.

mod common;

use common::{Two, branch, op, v};
use llrm_lir::registers::RegId;
use llrm_spike_mf::regalloc::{Target, fold_reserved_copies, mentions_read};
use llrm_spike_mf::{Block, Inst, Jump, MFunction, Operand, Reg};

/// [`Two`] with a reserved third register.
struct Stack;

const SP: Reg = Reg::Phys(RegId::from_raw(2));

impl Target for Stack {
    type Class = ();

    fn meet(
        _: (),
        _: (),
    ) -> Option<()> {
        Some(())
    }

    fn any() {}

    fn candidates(_: ()) -> Vec<RegId> {
        <Two as Target>::candidates(())
    }

    fn view(
        root: RegId,
        _: (),
    ) -> RegId {
        root
    }

    fn root(register: RegId) -> RegId {
        register
    }

    fn reserved(register: RegId) -> bool {
        Reg::Phys(register) == SP
    }

    fn caller_saved() -> Vec<RegId> {
        vec![]
    }

    fn copy_sets_flags(
        _: RegId,
        _: RegId,
    ) -> bool {
        true
    }
}

fn read(register: Reg) -> Inst {
    op("read", vec![Operand::Use(register)])
}

fn push() -> Inst {
    op("push", vec![Operand::Def(SP)])
}

fn folded(
    values: usize,
    blocks: Vec<Vec<Inst>>,
) -> Vec<Vec<Inst>> {
    let mut function = MFunction::new("f");
    function.classes = vec![(); values];
    for (id, insts) in blocks.into_iter().enumerate() {
        function.blocks.push(Block { id: id as u32, insts, phis: vec![] });
    }
    fold_reserved_copies::<Stack>(&mut function);
    function.blocks.into_iter().map(|block| block.insts).collect()
}

/// Each copy read the whole function again for its uses and the register's
/// writes: 2% of the instructions of a 68000 -O2 compile of 125 C modules.
#[test]
fn the_function_is_read_once_for_all_its_reserved_copies() {
    let insts: Vec<Inst> = (0..50).flat_map(|n| [Inst::copy(v(n), SP), read(v(n)), push()]).collect();
    let (before, count) = (mentions_read(), insts.len());
    let got = folded(50, vec![insts]);
    assert_eq!(got[0].len(), 100, "a copy was kept");
    assert_eq!(mentions_read() - before, count, "instructions read, of {count}");
}

#[test]
fn a_copy_read_after_the_register_changed_stays() {
    let kept = vec![Inst::copy(v(0), SP), push(), read(v(0))];
    assert_eq!(folded(1, vec![kept.clone()]), [kept]);
}

#[test]
fn a_write_after_the_last_read_or_before_the_copy_folds_it() {
    let got = folded(1, vec![vec![push(), Inst::copy(v(0), SP), read(v(0)), push()]]);
    assert_eq!(got, [[push(), read(SP), push()]]);
}

/// The write is below the read, and above it on the next trip.
#[test]
fn a_copy_read_in_a_loop_that_changes_the_register_stays() {
    let entry = vec![Inst::copy(v(0), SP), <Two as Jump>::jump(1)];
    let body = vec![read(v(0)), push(), branch(1), <Two as Jump>::jump(2)];
    let blocks = vec![entry, body, vec![op("return", vec![])]];
    assert_eq!(folded(1, blocks.clone()), blocks);
}

/// The write is in a block between that names neither.
#[test]
fn a_write_in_a_block_the_copy_lives_through_keeps_it() {
    let jump = |to| <Two as Jump>::jump(to);
    let blocks = vec![vec![Inst::copy(v(0), SP), jump(1)], vec![push(), jump(2)], vec![read(v(0))]];
    assert_eq!(folded(1, blocks.clone()), blocks);
}
