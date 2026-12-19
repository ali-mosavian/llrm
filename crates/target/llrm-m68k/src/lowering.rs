//! What CodeGenPrepare asks of m68k's `TargetLowering`.
//!
//! The pin's M68k registers `i8`, `i16` and `i32` as register types
//! ([M68kISelLowering.cpp#L62-L64](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/M68k/M68kISelLowering.cpp#L62-L64))
//! and overrides none of the hooks the steps read, so every other answer is
//! the base class's ([`llrm_mir::lowering::Lowering`]'s defaults).
//!
//! The pin runs every step. [`runs`] names the one that does not, with its
//! measured cost.

use llrm_mir::lowering::{CgpStep, Lowering};

/// m68k's answers to the CodeGenPrepare steps.
#[derive(Clone, Copy, Debug, Default)]
pub struct M68kLowering;

/// Whether `step` runs on m68k.
///
/// DEVIATE M68K-CGP-STAGED (owner m68k, exit 2026-12-31: `OverflowMath` not
/// worse on `bench/grep` and `bench/recfloat` at O2 clocks): `OverflowMath`
/// does not run. At ef12348a7f with it, `grep` 68020 O2 costs +2079 clk
/// (+1.65%), `grep` 68000 O2 +224 (+0.09%), `recfloat` 68000 O2 +8002 (+0.09%),
/// bytes -4/+4; the 126 QB modules gain 152 B at 68020 O2 (one module +146 B)
/// and lose 60 B at 68000 O2; the other 37 bench programs are identical. The
/// carry of an overflow node feeding a branch is materialised. The other steps
/// run: with them on, no bench object changes; 12 QB modules do at 68020 O2
/// (+24 B net), 11 at 68000 Os (0 B).
pub fn runs(step: CgpStep) -> bool {
    !matches!(step, CgpStep::OverflowMath)
}

impl Lowering for M68kLowering {
    fn runs_cgp_step(
        &self,
        step: CgpStep,
    ) -> bool {
        runs(step)
    }

    fn is_type_legal(
        &self,
        bits: u32,
    ) -> bool {
        matches!(bits, 8 | 16 | 32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pin runs every CodeGenPrepare step; the staging held back five that
    /// change no bench object. Only `OverflowMath` is withheld
    /// (M68K-CGP-STAGED).
    #[test]
    fn only_overflow_math_is_withheld() {
        for step in [
            CgpStep::Branches,
            CgpStep::SwitchType,
            CgpStep::Compares,
            CgpStep::MaskSinking,
            CgpStep::SplitStores,
            CgpStep::CastSinking,
            CgpStep::ExtPromotion,
        ] {
            assert!(runs(step), "{step:?} does not run");
        }
        assert!(!runs(CgpStep::OverflowMath));
    }
}
