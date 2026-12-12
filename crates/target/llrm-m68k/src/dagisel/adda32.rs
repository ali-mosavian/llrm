//! `adda.l` of a register, `(d16,An)` or `(d16,PC)` to an address register:
//! the pin's `ADD32ar`, `ADD32ap` and `ADD32aq`, which its generated tables
//! describe in text and encoding only.
//!
//! # How it works
//! Three rows named as the pin's text and encoding rows, with the description
//! of the data-register forms (`ADD32dr`, `ADD32dp`, `ADD32dq`) but an address
//! register for the destination and its tied source, and no codes written.
//! [`crate::addrarith`] makes them before allocation, from a sum of an address
//! and a loaded or register value that only addresses read.
//!
//! The pin's M68k selects no `ADDA` (`M68kInstrArithmetic.td`: "ADDA [~]");
//! the deviation is M68K-AN-WEB, in [`crate::addrarith`].

use std::sync::LazyLock;

use llrm_dagisel::instr::InstrDesc;

use super::generated::ids::reg as pin;
use super::generated::instrinfo::{self, flag};

pub(crate) const TABLE: super::local::Table =
    super::local::Table { code_of, name_of, desc, text: |_| None, bits: |_| None };

/// Codes of the rows, above the `fpret` ones.
pub const FIRST: u16 = 0xFC00;

/// A row and the data-register row it takes its description from.
const ROWS: [(&str, &str); 3] = [("ADD32ar", "ADD32dr"), ("ADD32ap", "ADD32dp"), ("ADD32aq", "ADD32dq")];

pub fn code_of(name: &str) -> Option<u16> {
    ROWS.iter().position(|row| row.0 == name).map(|at| FIRST + at as u16)
}

pub fn name_of(code: u32) -> Option<&'static str> {
    let at = u16::try_from(code).ok()?.checked_sub(FIRST)?;
    ROWS.get(usize::from(at)).map(|row| row.0)
}

static DESCS: LazyLock<Vec<&'static InstrDesc>> = LazyLock::new(|| {
    ROWS.iter()
        .map(|&(_, from)| {
            let code = super::opcodes::code_of(from).expect("a pin row");
            let base = instrinfo::desc(code).expect("a described row");
            let mut operands = base.operands.to_vec();
            operands[0].reg_class = pin::AR32RegClassID as i16;
            operands[1].reg_class = pin::AR32RegClassID as i16;
            let flags = base.flags & !(flag::COMMUTABLE | flag::CONVERTIBLE_TO3_ADDR);
            &*Box::leak(Box::new(InstrDesc {
                operands: Box::leak(operands.into_boxed_slice()),
                implicit_defs: &[],
                flags,
                ..*base
            }))
        })
        .collect()
});

pub fn desc(code: u16) -> Option<&'static InstrDesc> {
    DESCS.get(usize::from(code.checked_sub(FIRST)?)).copied()
}
