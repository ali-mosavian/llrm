//! The floating-point coprocessor's `fmove` clocks: MC68881/MC68882 User's
//! Manual Section 8, Tables 8-1 to 8-3 (printed pages 8-13 to 8-15), read from
//! their transcription in `m68881/`.
//!
//! # How it works
//! A price is the table's overall time for the direction and the operand
//! format, plus the MPU's effective address time (Table 8-1, cache case) of
//! the other operand, less the footnote's five (source) or two (destination)
//! clocks when that operand is a data register.
//!
//! # Limits
//! 1. The 68020 is priced with a 68881 and the 68030 with a 68882: clang's
//!    default `target-features` for `-mcpu=68020` (`+isa-68881`) and
//!    `-mcpu=68030` (`+isa-68882`). `-mcpu=68020 -m68882` is priced as a 68881.
//! 2. Only `fmove` between `%fpN` and a data register or memory; the 68882's
//!    concurrency (head and tail) is not modelled.

use std::sync::LazyLock;

use super::table::Table;
use super::{Cpu, Mode, Operand, operand, split_operands};

static EA: LazyLock<Table> = LazyLock::new(|| Table::parse(include_str!("m68881/t8-1.csv"), false));
static M68881: LazyLock<Table> = LazyLock::new(|| Table::parse(include_str!("m68881/t8-2.csv"), false));
static M68882: LazyLock<Table> = LazyLock::new(|| Table::parse(include_str!("m68881/t8-3.csv"), false));

/// The coprocessor `cpu` is priced with, and the column label of `format`
/// in its table.
fn overall(
    cpu: Cpu,
    format: &str,
) -> Result<(&'static Table, String), String> {
    match cpu {
        Cpu::M68020 => Ok((&M68881, format!("Memory Source or Destination Operand Format / {format}"))),
        Cpu::M68030 => Ok((&M68882, format!("{format} / Total"))),
        _ => Err(format!("{cpu:?}: no 68881 or 68882 timing (its FPU's tables are not transcribed)")),
    }
}

/// The operand format a size suffix names (Table 8-2's columns).
fn format_of(suffix: Option<&str>) -> Result<&'static str, String> {
    match suffix {
        Some("b" | "w" | "l") => Ok("Integer"),
        Some("s") => Ok("Single"),
        Some("d") => Ok("Double"),
        Some("x") => Ok("Extended"),
        Some("p") => Ok("Packed"),
        other => Err(format!("fmove with size {other:?}")),
    }
}

/// Table 8-1's row of an effective address mode.
fn ea_row(mode: Mode) -> Result<&'static str, String> {
    Ok(match mode {
        Mode::Dn | Mode::An => "Dn or An",
        Mode::Ind => "(An)",
        Mode::Post => "(An)+",
        Mode::Pre => "-(An)",
        Mode::Disp | Mode::PcDisp => "(d16,An) or (d16,PC)",
        Mode::AbsW => "(xxx).W",
        Mode::AbsL => "(xxx).L",
        Mode::Imm => "#<data>",
        other => return Err(format!("{other:?}: not in the transcribed rows of Table 8-1")),
    })
}

/// The clocks of a cell: the number before `/` (clocks/bus cycles).
fn clocks_in(text: Option<&str>) -> Option<u32> {
    text?.split('/').next()?.trim().parse().ok()
}

fn is_fp(text: &str) -> bool {
    text.strip_prefix("%fp").is_some_and(|n| n.len() == 1 && n.as_bytes()[0].is_ascii_digit())
}

/// The clocks of `fmove.SUFFIX REST` on `cpu`.
pub(super) fn clocks(
    cpu: Cpu,
    suffix: Option<&str>,
    rest: &str,
) -> Result<u32, String> {
    let parts = split_operands(rest);
    let [source, destination] = parts[..] else { return Err(format!("fmove {rest}: not two operands")) };
    let (row, other, from_dn) = match (is_fp(source), is_fp(destination)) {
        (true, true) => return Err(format!("fmove {rest}: register to register is not transcribed")),
        (false, true) => ("FMOVE to FPn", source, 5),
        (true, false) => ("FMOVE to memory", destination, 2),
        (false, false) => return Err(format!("fmove {rest}: no floating-point register")),
    };
    let Operand::Mode(mode, _) = operand(other)? else { return Err(format!("fmove {rest}: {other}")) };
    let format = format_of(suffix)?;
    let (table, column) = overall(cpu, format)?;
    let time =
        clocks_in(table.text(row, |_| true, &column)).ok_or_else(|| format!("{cpu:?} {row} {format}: no cell"))?;
    let ea = clocks_in(EA.text(ea_row(mode)?, |_| true, "Cache Case")).ok_or("Table 8-1: no cell")?;
    let less = if mode == Mode::Dn { from_dn } else { 0 };
    Ok(time + ea - less)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The manual's cells by hand: overall time + EA (cache case) - data
    /// register footnote.
    #[test]
    fn fmove_clocks_are_the_manuals() {
        let cases = [
            ("d", "%fp0, -(%sp)", 86 + 6, 44 + 6),
            ("s", "%fp0, -(%sp)", 80 + 6, 38 + 6),
            ("d", "(%sp)+, %fp0", 58 + 6, 40 + 6),
            ("s", "%fp0, %d0", 80 - 2, 38 - 2),
            ("s", "%d0, %fp0", 52 - 5, 34 - 5),
        ];
        for (suffix, rest, m68881, m68882) in cases {
            assert_eq!(clocks(Cpu::M68020, Some(suffix), rest), Ok(m68881), "68881 fmove.{suffix} {rest}");
            assert_eq!(clocks(Cpu::M68030, Some(suffix), rest), Ok(m68882), "68882 fmove.{suffix} {rest}");
        }
        assert!(clocks(Cpu::M68000, Some("s"), "%d0, %fp0").is_err());
    }

    /// objdump writes `fmoved %fp0,%sp@-`: `from_gnu` left the format suffix on
    /// the mnemonic, so the line was not an `fmove` and 16 float programs'
    /// 68020 clocks read "uncovered code in the cycles table".
    #[test]
    fn an_objdump_fmove_is_priced() {
        for (gnu, clocks) in [("fmoved %fp0,%sp@-", 86 + 6), ("fmovex %sp@+,%fp0", 56 + 6)] {
            let text = super::super::from_gnu(gnu).unwrap();
            assert!(text.starts_with("fmove."), "{gnu} -> {text}");
            let cost = super::super::cost_on(Cpu::M68020, &text, 4, false);
            assert_eq!(cost.map(|c| c.clocks), Ok(clocks), "{gnu} -> {text}");
        }
    }
}
