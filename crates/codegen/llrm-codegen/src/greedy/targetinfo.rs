//! `TargetRegisterInfo`: the register-file costs the greedy allocator reads,
//! which differ by target. Translated from
//! llvm/lib/CodeGen/TargetRegisterInfo.h and llvm/lib/Target/X86/
//! X86RegisterInfo.cpp at d1106deb71cc.

use llrm_lir::registers::RegId;

/// What greedy asks of the target's registers beyond the description's file.
pub trait TargetRegisterInfo {
    /// `RC->getCopyCost()`: the cost of one copy in a class.
    fn copy_cost(&self) -> u32;

    /// `getCSRFirstUseCost`: what the first use of a callee-saved register
    /// adds to the function (its save and its restore). `any_saved` is whether
    /// the target has callee-saved registers at all.
    fn csr_first_use_cost(
        &self,
        any_saved: bool,
    ) -> u32;

    /// `getCSRCostScale`: the percentage of that cost the allocator charges
    /// (the default is LLVM's, X86 takes it).
    fn csr_cost_scale(&self) -> u32 {
        30
    }

    /// `getCSRCost`: a callee-saved register's cost against an entry block of
    /// frequency 2^14; nonzero, it replaces the first-use cost and its scale.
    fn csr_cost(&self) -> u32 {
        0
    }

    /// `GreedyEnv::csr_spill_first`.
    fn csr_spill_first(&self) -> bool {
        false
    }

    /// Whether each lane of a callee-saved register is saved on its own, so
    /// using one costs its own first use (X86 saves the whole register).
    fn lanes_saved_apart(&self) -> bool {
        false
    }

    /// DEVIATE CSR5: where code is sized in bytes, what a callee-saved
    /// register and a spill cost in them; none: the pin's frequency rule.
    fn size_bytes(&self) -> Option<&SizeBytes> {
        None
    }

    /// `RegCosts[phys]`, the register's `CostPerUse`.
    fn reg_cost(
        &self,
        _phys: RegId,
    ) -> u8 {
        0
    }
}

/// The bytes of the instructions a callee-saved register and a spill are made
/// of, from the target's sheet (`opcosts.txt`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SizeBytes {
    pub push: u32,
    pub pop: u32,
    /// A reload and a store of a spilled value.
    pub load: u32,
    pub store: u32,
    /// Making a value again from a constant, the most a rematerialized one
    /// costs at each use.
    pub constant: u32,
    /// What a register past the legacy eight adds to an instruction naming it.
    pub extended_prefix: u32,
}

impl SizeBytes {
    /// A push and a pop of `phys`.
    pub fn save_restore(
        &self,
        phys: RegId,
    ) -> u32 {
        let extended = u32::from(is_extended(phys));
        self.push + self.pop + 2 * extended * self.extended_prefix
    }
}

/// `r8`..`r15`: the registers a REX prefix names.
fn is_extended(phys: RegId) -> bool {
    let name = format!("{phys:?}").to_lowercase();
    name.strip_prefix('r').and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| n >= 8)
}

/// `X86RegisterInfo` of a function sized in bytes (`optsize`).
pub struct X86SizeRegisterInfo(pub SizeBytes);

impl TargetRegisterInfo for X86SizeRegisterInfo {
    fn copy_cost(&self) -> u32 {
        X86RegisterInfo.copy_cost()
    }

    fn csr_first_use_cost(
        &self,
        any_saved: bool,
    ) -> u32 {
        X86RegisterInfo.csr_first_use_cost(any_saved)
    }

    fn size_bytes(&self) -> Option<&SizeBytes> {
        Some(&self.0)
    }
}

/// `X86RegisterInfo` with the target's `getCSRCostScale`
/// (`Tuning::csr_cost_scale`) and, where it opts in, CSR5's byte prices.
pub struct X86TunedRegisterInfo(pub u32, pub Option<SizeBytes>);

impl SizeBytes {
    /// x86 with `word` bytes in a register: a one-byte `push`/`pop`, a
    /// `[bp+d8]` load or store of 3 bytes, a `mov r, imm` of one plus a word.
    pub fn x86(word: u32) -> Self {
        Self { push: 1, pop: 1, load: 3, store: 3, constant: 1 + word, extended_prefix: 1 }
    }
}

impl TargetRegisterInfo for X86TunedRegisterInfo {
    fn copy_cost(&self) -> u32 {
        X86RegisterInfo.copy_cost()
    }

    fn csr_first_use_cost(
        &self,
        any_saved: bool,
    ) -> u32 {
        X86RegisterInfo.csr_first_use_cost(any_saved)
    }

    fn csr_cost_scale(&self) -> u32 {
        self.0
    }

    fn size_bytes(&self) -> Option<&SizeBytes> {
        self.1.as_ref()
    }
}

/// `X86RegisterInfo`.
pub struct X86RegisterInfo;

impl TargetRegisterInfo for X86RegisterInfo {
    fn copy_cost(&self) -> u32 {
        1
    }

    /// push + pop (`X86RegisterInfo::getCSRFirstUseCost`).
    fn csr_first_use_cost(
        &self,
        any_saved: bool,
    ) -> u32 {
        if any_saved { 2 } else { 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The raw CSR cost is a target's statement (AArch64's 5): a target that
    /// says nothing keeps the first-use cost and its scale, so the shared
    /// allocator changes nothing for it.
    #[test]
    fn a_target_that_states_no_csr_cost_has_none() {
        assert_eq!(X86RegisterInfo.csr_cost(), 0);
        assert_eq!(
            X86SizeRegisterInfo(SizeBytes { push: 1, pop: 1, load: 3, store: 3, constant: 5, extended_prefix: 1 })
                .csr_cost(),
            0
        );
    }
}
