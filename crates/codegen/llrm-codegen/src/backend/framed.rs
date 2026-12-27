//! A function's frame laid once it is through the machine phases: its returns
//! take the arguments back, the frame's registers are saved, and what each
//! return takes down is made instructions, whose tails are then merged.
//!
//! All it reads is in [`Unframed`], so the builds of a compile's -Os trials
//! take a function's frame from each other ([`Frames`]) where that is the same.
//!
//! # Used by
//! `assemble::assembled_by`, for each function of a module.
//!
//! # Example
//! `mov eax, [bp-4]; ret` with SI saved becomes `mov eax, [bp-8]; pop esi;
//! leave; ret`.

use std::cell::{OnceCell, RefCell};

use crate::backend::cpu::Profile;
use crate::backend::masm::{self, Procedure};
use crate::backend::reuse::{Inputs, Memo};
use crate::backend::{addressvalues, jumps, returnsplit};
use crate::model::lir::LirBody;
use crate::support::debug::timed;
use crate::support::hash::IndexMap;

/// All that laying a function's frame reads.
#[derive(Clone)]
pub(crate) struct Unframed {
    pub procedure: Procedure,
    /// The argument bytes its returns take back.
    pub popped: i64,
    /// `Target::return_address_bytes`.
    pub return_address: i64,
    pub calls: IndexMap<i64, String>,
    /// The build's settings, the processor's profile among them
    /// (`assemble::Keys`).
    pub settings: String,
}

impl Inputs for Unframed {
    const PARTS: &'static [(&'static str, fn(&Self, &Self) -> bool)] = &[
        ("returns", |a, b| (a.popped, a.return_address) == (b.popped, b.return_address)),
        ("settings", |a, b| a.settings == b.settings),
        ("calls", |a, b| a.calls == b.calls),
        ("procedure", |a, b| a.procedure == b.procedure),
        ("debug", |a, b| a.procedure.body.tagged_as(&b.procedure.body)),
    ];
}

/// The frames a compile has laid, by function. One reads nothing of another
/// function.
pub(crate) type Frames = Memo<Procedure, (), Unframed>;

thread_local! {
    static LAID: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many frames this thread has laid, for a test that an equal function's
/// is taken.
pub fn laid() -> usize {
    LAID.with(std::cell::Cell::get)
}

/// `from` with its frame laid, or what an earlier build in `frames` made of the
/// same.
pub(crate) fn framed(
    from: Unframed,
    cpu: &Profile,
    frames: Option<&Frames>,
) -> Result<Procedure, String> {
    let Some(frames) = frames else { return made(from, cpu) };
    let name = from.procedure.name.clone();
    frames
        .lowered(&name, from.clone(), |()| true, Procedure::eq, || Ok((made(from, cpu)?, Vec::new())))
        .map(|one| one.made)
}

fn made(
    from: Unframed,
    cpu: &Profile,
) -> Result<Procedure, String> {
    LAID.with(|count| count.set(count.get() + 1));
    let Unframed { procedure, popped, return_address, calls, .. } = from;
    let body = timed("masm cleaned returns", || {
        masm::cleaned_returns(&addressvalues::converted(&procedure.body), popped, return_address)
    })?;
    let procedure = Procedure { body, ..procedure };
    // Copies of returns and split tails only make code better: -O0
    // has neither.
    if !cpu.optimized {
        let procedure = Procedure { body: LirBody { unwrapped: true, ..procedure.body }, ..procedure };
        if let Some(why) = masm::realign_refusal(&procedure) {
            return Err(why);
        }
        return Ok(masm::realigned(procedure));
    }
    let procedure = timed("lir split returns", || returnsplit::split(procedure));
    // Asked only by a tail a copy could save a jump for.
    let (overhead, unprintable) = (OnceCell::new(), RefCell::new(None));
    let overhead = || {
        *overhead.get_or_init(|| {
            timed("masm return overhead", || masm::return_overhead_bytes(&procedure)).map_or_else(
                |error| {
                    *unprintable.borrow_mut() = Some(error.to_string());
                    0
                },
                |bytes| bytes as i64,
            )
        })
    };
    let body =
        timed("lir duplicated returns", || jumps::duplicated_returns(jumps::threaded_late(&procedure.body), &overhead));
    if let Some(error) = unprintable.take() {
        return Err(error);
    }
    let procedure = Procedure { body, ..procedure };
    if let Some(why) = masm::realign_refusal(&procedure) {
        return Err(why);
    }
    let procedure = masm::exits_inserted(masm::saved_first(procedure));
    let procedure = if procedure.body.frame_exit.is_some() {
        let body = jumps::tails_merged_after_exits(
            procedure.body.clone(),
            cpu.size,
            Some(&calls),
            cpu.tail_merge_pin_faithful,
        )
        .map_err(|error| error.to_string())?;
        Procedure { body, ..procedure }
    } else {
        procedure
    };
    Ok(masm::tail_calls_folded(procedure))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::registerinfo::test_regs;
    use crate::model::lir::{Block, DebugTags};

    /// Equality leaves out what a debugger is told (`DebugTags`): a frame taken
    /// on it alone would stand among another build's variables.
    #[test]
    fn a_frame_is_laid_again_where_the_debug_tags_differ() {
        let registers = llrm_target::Target::frame_registers(&llrm_x86_m32::M32);
        let from = |note: u32| {
            let mut procedure = masm::routine_procedure("f", vec![0x90], registers.clone(), test_regs());
            for block in &mut procedure.body.blocks {
                let insns = block
                    .insns
                    .iter()
                    .map(|one| one.retagged(DebugTags { before: vec![note], ..DebugTags::default() }))
                    .collect();
                *block = Block::from(crate::model::lir::LirBlock { insns, ..(**block).clone() });
            }
            Unframed { procedure, popped: 0, return_address: 4, calls: IndexMap::default(), settings: String::new() }
        };
        let cpu = crate::backend::cpu::profile("486").expect("a profile");
        let frames = Frames::default();
        let laid_for = |note| {
            let before = laid();
            framed(from(note), cpu, Some(&frames)).expect("a frame");
            laid() - before
        };
        assert_eq!([laid_for(1), laid_for(1), laid_for(2)], [1, 0, 1]);
    }
}
