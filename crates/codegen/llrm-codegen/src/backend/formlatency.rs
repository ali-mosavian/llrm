//! The latency of an instruction from the target description's row for its
//! form (`[latency]` of `machine/tune/`), for the passes that ask a
//! scheduling model: `X86CmovConversion` and the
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

use llrm_lir::registers::RegId;

use crate::backend::cpu::Profile;
use crate::model::ir::{Loc, Operation, Semantics};
use crate::model::lir::Insn;

/// The row that prices the `lea` `what`: one with an index register has its
/// own.
pub fn lea_form(what: &Semantics) -> &'static str {
    let indexed = what
        .sources
        .iter()
        .any(
            |place| match place {
                Loc::Address(address) => address.index_through != RegId::None,
                Loc::Mem(cell) => cell.index.is_some() || cell.index_through != RegId::None,
                _ => false,
            },
        );
    if indexed { "lea_index" } else { "lea" }
}

/// The row of the target's latency table that prices `one`.
pub fn form_of(one: &Insn) -> Option<&'static str> {
    let what = one.what.as_ref()?;
    let (loads, stores) = (one.may_load() || one.names_a_cell(), one.may_store());
    Some(match what.op {
        Operation::Move | Operation::Extend if loads => "mov_rm",
        Operation::Move if stores => "mov_mr",
        Operation::Move if what.sources.iter().any(|place| matches!(place, Loc::Imm(_))) => "mov_ri",
        // A copy of a register is transient.
        Operation::Move if matches!(what.sources.as_slice(), [Loc::Held(_)]) => return None,
        Operation::Move | Operation::Extend => "movzx",
        // `SBCMOVA_CMOVBErr` (X86SchedSandyBridge.td:1221): `cmova`
        // and `cmovbe` read both flags: a uop and a clock more.
        Operation::Select if is_above_or_equal_below(one) => "cmov_ab",
        Operation::Select => "cmov",
        Operation::Multiply if loads => "imul_m32",
        Operation::Multiply => "imul_r32",
        Operation::Divide if loads => "idiv_m32",
        Operation::Divide => "idiv_r32",
        Operation::Address => lea_form(what),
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

fn is_above_or_equal_below(one: &Insn) -> bool {
    let name = one.what.as_ref().and_then(|what| what.name.as_deref()).and_then(|name| name.strip_prefix("cmov"));
    matches!(
        name.and_then(crate::backend::flagscopy::cond),
        Some("a" | "be")
    )
}

/// A register-to-register copy: the pin's `COPY` has a scheduling class
/// (`WriteMove`, X86SchedSandyBridge.td:116), so `computeInstrLatency` is 1,
/// not the transient 0.
fn is_register_copy(one: &Insn) -> bool {
    form_of(one).is_none()
        && one
            .what
            .as_ref()
            .is_some_and(|what| what.op == Operation::Move && matches!(what.sources.as_slice(), [Loc::Held(_)]))
}

/// The latency of `one` from `cpu`'s row for its form: a copy 0, a form with
/// no row 1.
pub fn latency_of(
    one: &Insn,
    cpu: &Profile,
) -> i64 {
    match form_of(one) {
        None => 0,
        Some("cmov_ab") => cpu.latency("cmov_ab").or_else(|_| cpu.latency("cmov")).map_or(1, |clocks| clocks.max(1)),
        Some(form) => match cpu.latency(form) {
            Ok(clocks) => clocks.max(1),
            Err(_) => {
                llrm_support::debug!("latency", "no latency row for {form}");
                1
            }
        },
    }
}

/// `TargetSchedModel::computeInstrLatency` as `X86CmovConversion` asks it:
/// `latency_of`, and a register copy 1.
pub fn model_latency_of(
    one: &Insn,
    cpu: &Profile,
) -> i64 {
    if is_register_copy(one) { 1 } else { latency_of(one, cpu) }
}
