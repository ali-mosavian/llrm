//! The latency of an instruction from the target description's row for its
//! form (`[latency]` of `machine/tune/`), for the passes that ask a
//! scheduling model: `X86CmovConversion` (DEVIATE CMC1) and the
//! `MachineCombiner` of a CPU whose pin model states latencies.
//!
//! # Example
//! On x86-64 (SandyBridge rows) a register `imul` is `imul_r32`, 3 clocks; a
//! load into a register is `mov_rm`, 5; a register copy has no row and is 0.
//!
//! ```text
//! imul v3, v1, v2    -> imul_r32 -> 3
//! mov  v4, [v5]      -> mov_rm   -> 5
//! mov  v6, v3        -> (copy)   -> 0
//! ```

use crate::backend::cpu::Profile;
use crate::model::ir::{Loc, Operation};
use crate::model::lir::Insn;

/// The row of the target's latency table that prices `one`.
pub fn form_of(one: &Insn) -> Option<&'static str> {
    let what = one.what.as_ref()?;
    let (loads, stores) = (
        what.sources.iter().any(|place| matches!(place, Loc::Mem(_))),
        what.dests.iter().any(|place| matches!(place, Loc::Mem(_))),
    );
    Some(match what.op {
        Operation::Move | Operation::Extend if loads => "mov_rm",
        Operation::Move if stores => "mov_mr",
        Operation::Move if what.sources.iter().any(|place| matches!(place, Loc::Imm(_))) => "mov_ri",
        // A copy of a register is transient.
        Operation::Move if matches!(what.sources.as_slice(), [Loc::Held(_)]) => return None,
        Operation::Move | Operation::Extend => "movzx",
        Operation::Select => "cmov",
        Operation::Multiply if loads => "imul_m32",
        Operation::Multiply => "imul_r32",
        Operation::Divide if loads => "idiv_m32",
        Operation::Divide => "idiv_r32",
        Operation::Address => "lea",
        Operation::Funnel => "shift_ri",
        Operation::Push => "push_r",
        Operation::Pop => "pop_r",
        Operation::Call => "call_near",
        Operation::Branch => "jcc",
        Operation::Jump => "jmp_short",
        Operation::Return => "ret_near",
        _ if loads => "alu_rm",
        _ if stores => "alu_mr",
        _ => "alu_rr",
    })
}

/// The latency of `one` from `cpu`'s row for its form: a copy 0, a form with
/// no row 1.
pub fn latency_of(
    one: &Insn,
    cpu: &Profile,
) -> i64 {
    match form_of(one) {
        None => 0,
        Some(form) => match cpu.latency(form) {
            Ok(clocks) => clocks.max(1),
            Err(_) => {
                llrm_support::debug!("latency", "no latency row for {form}");
                1
            }
        },
    }
}
