//! A float result at a call boundary in `%fp0`: m68k Linux with a 68881 or
//! 68882 (clang's `+isa-68881` / `+isa-68882` for `-mcpu=68020` and up)
//! returns `float` and `double` there, as gcc and the platform's C library do.
//! This target's floats travel as integers (`%d0`, `%d1` high word first), so
//! the boundary moves them.
//!
//! # How it works
//! After a call whose result is a float, [`FROM_FP0`] (`FP0_TO_D64`,
//! `FP0_TO_D32`) defines `%d0` (and `%d1`) from `%fp0`; before the return of a
//! function whose result is a float, [`TO_FP0`] reads them into `%fp0`. Both
//! are pseudos, expanded after allocation and frame layout
//! ([`crate::expand`]), where a balanced push and pop moves no stack offset:
//!
//! ```text
//! fmove.d %fp0, -(%sp)      move.l %d1, -(%sp)
//! move.l (%sp)+, %d0        move.l %d0, -(%sp)
//! move.l (%sp)+, %d1        fmove.d (%sp)+, %fp0
//! ```
//!
//! A `long double` is the 12-byte image the 68881 writes (`fmove.x`), popped as
//! the three words `%d0`, `%d1`, `%a0` (`FP0_TO_X96`, `X96_TO_FP0`); gcc's
//! `-m68020` returns one in `%fp0`, so does the C library (`floorl`, `sinl`),
//! and its arguments are on the stack as for a soft-float call.
//!
//! A single is one `fmove.s` between `%fp0` and `%d0`. A C library routine the
//! legalizer calls (`rint`, `fmodf`) returns the same way; the soft-float
//! runtime routines (`__adddf3`) keep `%d0`/`%d1`, libgcc's soft-float ABI.
//!
//! DEVIATE M68K-FP0-RETURN (owner m68k, exit: the pin's M68k gains a 68881
//! return convention): the pin's `RetCC_M68k_C` has no float rule, so its
//! result is in `%d0`/`%d1` with `+isa-68881` too, which the platform's libm
//! does not read or write: `pow(2, 10)` read 0.
//! <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/M68k/M68kCallingConv.td#L26>

use std::sync::LazyLock;

use llrm_codegen::backend::selectiondag::mvt::{EVT, MVT};
use llrm_dagisel::instr::InstrDesc;

use super::asm::AsmOperand;
use super::enc::Piece;
use super::generated::ids::reg as pin;
use super::generated::instrinfo::flag;

pub(crate) const TABLE: super::local::Table =
    super::local::Table { code_of, name_of, desc, text: fpret_asm, bits: fpret_encoding };

/// Codes of the pseudos, above `dbf`'s.
pub const FIRST: u16 = 0xFB00;

/// `%fp0` to `%d0`/`%d1` after a call, by result width.
pub const FROM_FP0: [&str; 3] = ["FP0_TO_D32", "FP0_TO_D64", "FP0_TO_X96"];

/// `%d0`/`%d1` to `%fp0` before a return, by result width.
pub const TO_FP0: [&str; 3] = ["D_TO_FP0_32", "D_TO_FP0_64", "X96_TO_FP0"];

const PSEUDOS: [&str; 6] = [FROM_FP0[0], FROM_FP0[1], FROM_FP0[2], TO_FP0[0], TO_FP0[1], TO_FP0[2]];

/// Whether `attrs` give the function an FPU: clang states `+isa-68881` or
/// `+isa-68882` among its target features (`-msoft-float` removes them).
pub fn has_fpu(attrs: &[llrm_mir::Attribute]) -> bool {
    attrs.iter().any(|one| match one {
        llrm_mir::Attribute::Str(key, Some(value)) if key == "target-features" => {
            value.split(',').any(|feature| feature == "+isa-68881" || feature == "+isa-68882")
        }
        _ => false,
    }) && !llrm_codegen::backend::isel::soft_float(attrs)
}

/// The index into [`FROM_FP0`] and [`TO_FP0`] of a value of type `vt`, when it
/// is a float `%fp0` holds.
pub fn width_of(vt: EVT) -> Option<usize> {
    match vt {
        EVT::Simple(MVT::F32) => Some(0),
        EVT::Simple(MVT::F64) => Some(1),
        EVT::Simple(MVT::F80) => Some(2),
        _ => None,
    }
}

pub fn code_of(name: &str) -> Option<u16> {
    PSEUDOS.iter().position(|one| *one == name).map(|at| FIRST + at as u16)
}

pub fn name_of(code: u32) -> Option<&'static str> {
    code.checked_sub(u32::from(FIRST)).and_then(|at| PSEUDOS.get(at as usize).copied())
}

static DESCS: LazyLock<Vec<InstrDesc>> = LazyLock::new(|| {
    // the stack is pushed and popped back: no other effect a pass must see
    let pseudo = |size: u8, uses: &'static [u16], defs: &'static [u16]| InstrDesc {
        num_operands: 0,
        num_defs: 0,
        size,
        flags: flag::UNMODELED_SIDE_EFFECTS,
        implicit_uses: uses,
        implicit_defs: defs,
        operands: &[],
    };
    vec![
        pseudo(4, &[], &[pin::D0]),
        pseudo(8, &[], &[pin::D0, pin::D1]),
        pseudo(10, &[], &[pin::D0, pin::D1, pin::A0]),
        pseudo(4, &[pin::D0], &[]),
        pseudo(8, &[pin::D0, pin::D1], &[]),
        pseudo(10, &[pin::D0, pin::D1, pin::A0], &[]),
    ]
});

pub fn desc(code: u16) -> Option<&'static InstrDesc> {
    code.checked_sub(FIRST).and_then(|at| DESCS.get(usize::from(at)))
}

/// The machine instructions a pseudo expands to.
pub fn expansion(name: &str) -> Option<&'static [&'static str]> {
    match name {
        "FP0_TO_D32" => Some(&[FMOVE_FP0_D0]),
        "FP0_TO_D64" => Some(&[FMOVE_FP0_PUSH, POP_D0, POP_D1]),
        "D_TO_FP0_32" => Some(&[FMOVE_D0_FP0]),
        "D_TO_FP0_64" => Some(&[PUSH_D1, PUSH_D0, FMOVE_POP_FP0]),
        "FP0_TO_X96" => Some(&[FMOVE_FP0_PUSH_X, POP_D0, POP_D1, POP_A0]),
        "X96_TO_FP0" => Some(&[PUSH_A0, PUSH_D1, PUSH_D0, FMOVE_POP_FP0_X]),
        _ => None,
    }
}

/// The one instruction that pushes a [`FROM_FP0`] pseudo's result as the
/// pushes of its registers would (`%d0`, the high word, at the lower address),
/// and the bytes it pushes: a result that is only an outgoing argument skips
/// the registers ([`crate::callpush`]).
pub fn push_form(name: &str) -> Option<(&'static str, i64)> {
    match name {
        "FP0_TO_D32" => Some((FMOVE_FP0_PUSH32, 4)),
        "FP0_TO_D64" => Some((FMOVE_FP0_PUSH, 8)),
        _ => None,
    }
}

/// The clocks of an `fmove` row on a CPU whose FPU's tables are not
/// transcribed; none on the 68020 and 68030, which [`crate::timing`] prices
/// from the 68881's and 68882's.
///
/// Row M68K-FPU-UNPRICED (owner m68k, exit 2026-12-20): the 68040's and
/// 68060's `fmove`s price 0, so a register and a push destination tie.
pub fn clocks(
    cpu: super::hooks::Cpu,
    opcode: &str,
) -> Option<u32> {
    use super::hooks::Cpu;
    let unpriced = matches!(cpu, Cpu::M68040 | Cpu::M68060);
    (unpriced && ROWS.iter().any(|row| row.0 == opcode && row.0.starts_with("FMOVE"))).then_some(0)
}

const FMOVE_FP0_PUSH: &str = "FMOVE64_fp0_push";
const FMOVE_FP0_PUSH32: &str = "FMOVE32_fp0_push";
const FMOVE_POP_FP0: &str = "FMOVE64_pop_fp0";
const FMOVE_FP0_D0: &str = "FMOVE32_fp0_d0";
const FMOVE_D0_FP0: &str = "FMOVE32_d0_fp0";
const FMOVE_FP0_PUSH_X: &str = "FMOVE80_fp0_push";
const FMOVE_POP_FP0_X: &str = "FMOVE80_pop_fp0";
const PUSH_A0: &str = "MOVE32_a0_push";
const POP_A0: &str = "MOVE32_pop_a0";
const PUSH_D0: &str = "MOVE32_d0_push";
const PUSH_D1: &str = "MOVE32_d1_push";
const POP_D0: &str = "MOVE32_pop_d0";
const POP_D1: &str = "MOVE32_pop_d1";

/// Each instruction: its text, its words as written (first word high), and its
/// width (the 68881's general form: `F200` with the effective address, then
/// the command word).
static ROWS: [(&str, &str, u32, u16); 13] = [
    (FMOVE_FP0_PUSH, "fmove.d\t%fp0, -(%sp)", 0xF227_7400, 32),
    (FMOVE_FP0_PUSH32, "fmove.s\t%fp0, -(%sp)", 0xF227_6400, 32),
    (FMOVE_POP_FP0, "fmove.d\t(%sp)+, %fp0", 0xF21F_5400, 32),
    (FMOVE_FP0_D0, "fmove.s\t%fp0, %d0", 0xF200_6400, 32),
    (FMOVE_D0_FP0, "fmove.s\t%d0, %fp0", 0xF200_4400, 32),
    (FMOVE_FP0_PUSH_X, "fmove.x\t%fp0, -(%sp)", 0xF227_6800, 32),
    (FMOVE_POP_FP0_X, "fmove.x\t(%sp)+, %fp0", 0xF21F_4800, 32),
    (PUSH_A0, "move.l\t%a0, -(%sp)", 0x2F08, 16),
    (POP_A0, "movea.l\t(%sp)+, %a0", 0x205F, 16),
    (PUSH_D0, "move.l\t%d0, -(%sp)", 0x2F00, 16),
    (PUSH_D1, "move.l\t%d1, -(%sp)", 0x2F01, 16),
    (POP_D0, "move.l\t(%sp)+, %d0", 0x201F, 16),
    (POP_D1, "move.l\t(%sp)+, %d1", 0x221F, 16),
];

static TEXTS: LazyLock<Vec<(&'static str, &'static str, &'static [AsmOperand])>> =
    LazyLock::new(|| ROWS.iter().map(|&(name, text, _, _)| (name, text, &[][..])).collect());

/// One constant piece per row; a piece's bit 0 is the first word's, so a
/// two-word row's first word is its low half.
static PIECES: LazyLock<Vec<[Piece; 1]>> = LazyLock::new(|| {
    ROWS.iter()
        .map(|&(_, _, words, width)| {
            let value = if width == 32 { (words >> 16) | ((words & 0xFFFF) << 16) } else { words };
            [Piece::Const { lo: 0, width: width as u8, value: u64::from(value) }]
        })
        .collect()
});

pub fn fpret_asm(name: &str) -> Option<&'static (&'static str, &'static str, &'static [AsmOperand])> {
    TEXTS.iter().find(|row| row.0 == name)
}

pub fn fpret_encoding(name: &str) -> Option<(u16, &'static [Piece])> {
    let at = ROWS.iter().position(|row| row.0 == name)?;
    Some((ROWS[at].3, &PIECES[at][..]))
}

#[cfg(test)]
mod tests {
    use super::super::hooks::Cpu;
    use super::*;

    /// The rows are priced from the 68881's and 68882's tables: at 0 a push of
    /// a single tied the move to `%d0` (78 clocks on a 68881) and won every
    /// choice.
    #[test]
    fn fmove_rows_are_priced_from_the_coprocessor_tables() {
        let price = |cpu, opcode| {
            crate::instprice::clocks_of(cpu, &crate::mc::Inst { opcode, operands: vec![] }, 4).expect("priced")
        };
        let rows = [
            (FMOVE_FP0_PUSH, 92, 50),
            (FMOVE_FP0_PUSH32, 86, 44),
            (FMOVE_POP_FP0, 64, 46),
            (FMOVE_FP0_D0, 78, 36),
            (FMOVE_D0_FP0, 47, 29),
        ];
        for (opcode, m68881, m68882) in rows {
            assert_eq!(price(Cpu::M68020, opcode), m68881, "68020 + 68881 {opcode}");
            assert_eq!(price(Cpu::M68030, opcode), m68882, "68030 + 68882 {opcode}");
        }
    }
}
