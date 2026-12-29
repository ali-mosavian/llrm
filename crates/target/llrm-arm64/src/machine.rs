//! What the mid-end asks of the arm64 target (`llrm_mir::target::Machine`): its
//! register budget, address forms and what an operation costs. The mid-end
//! reads the `Tti` (`AArch64TargetTransformInfo`, translated in `tti`) first;
//! the prices here are the fallback for what it does not answer.

use std::collections::BTreeSet;
use std::rc::Rc;

use llrm_mir::lowering::Lowering;
use llrm_mir::spaces::Spaces;
use llrm_mir::target::{AddressForm, GlobalMerge, Machine, OperationCosts, Tuning};
use llrm_mir::tti::Tti;

use crate::tti::{AArch64, AArch64Lowering};

/// The OS and ABI arm64 code is built for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Platform {
    /// Apple's arm64 (`arm64-apple-macos`): Mach-O, `x18` reserved, variadic
    /// arguments on the stack.
    Darwin,
    /// AAPCS64 on Linux (`aarch64-unknown-linux-gnu`): ELF.
    Linux,
}

impl Platform {
    /// The LLVM triple a module of this platform states.
    pub fn triple(self) -> &'static str {
        match self {
            Platform::Darwin => "arm64-apple-macosx",
            Platform::Linux => "aarch64-unknown-linux-gnu",
        }
    }

    /// The data layout clang states for the platform (the pin's).
    pub fn datalayout(self) -> &'static str {
        match self {
            Platform::Darwin => "e-m:o-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n32:64-S128-Fn32",
            Platform::Linux => {
                "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
            }
        }
    }

    /// The platform's data layout description (`machines/datalayout*.toml`).
    pub fn layout_description(self) -> &'static str {
        match self {
            Platform::Darwin => include_str!("machines/datalayout-darwin.toml"),
            Platform::Linux => include_str!("machines/datalayout.toml"),
        }
    }

    /// The platform's object format description (`machines/object*.toml`).
    pub fn object_description(self) -> &'static str {
        match self {
            Platform::Darwin => include_str!("machines/object-darwin.toml"),
            Platform::Linux => include_str!("machines/object.toml"),
        }
    }

    /// The `-mcpu` the platform's cost model is for: Apple's M1 on Darwin, the
    /// generic cpu elsewhere.
    pub fn cpu(self) -> &'static str {
        match self {
            Platform::Darwin => "apple-m1",
            Platform::Linux => "generic",
        }
    }

    /// Whether a global's symbol is spelled with a leading underscore.
    pub fn underscore(self) -> bool {
        self == Platform::Darwin
    }
}

/// The arm64 cost model the passes of the mid-end read.
#[derive(Clone, Debug)]
pub struct Arm64Machine {
    pub platform: Platform,
}

/// Whether vector values are taken (DEVIATE VECT-LATE): on unless
/// `LLRM_ARM64_VECTORS=0`, the off-switch (the vectors were deferred until
/// 32-bit parity; oversight lifted the hold 2026-11-12).
pub fn vectors_enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| flag_on(std::env::var_os("LLRM_ARM64_VECTORS").as_deref()))
}

/// Only `0` is off; unset and empty are on.
fn flag_on(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_none_or(|v| v != "0")
}

#[cfg(test)]
mod flag_tests {
    use std::ffi::OsStr;

    use super::flag_on;

    #[test]
    fn only_a_zero_flag_value_turns_the_vectors_off() {
        assert!(flag_on(None));
        assert!(flag_on(Some(OsStr::new(""))));
        assert!(!flag_on(Some(OsStr::new("0"))));
        assert!(flag_on(Some(OsStr::new("1"))));
    }
}

/// The table the middle end reads: the pin's, with the platform's facts.
pub const TUNING: Tuning = Tuning {
    // Every arm64 platform links a C library.
    libc_memcpy: true,
    ..Tuning::PIN
};

impl Machine for Arm64Machine {
    fn tuning(&self) -> Tuning {
        TUNING
    }

    fn has_vector_mir(&self) -> bool {
        vectors_enabled()
    }

    fn foreign_span(
        &self,
        _selectors: (i64, i64),
        _offsets: (i64, i64),
        _width: i64,
    ) -> Option<(i64, i64)> {
        None
    }

    /// Frames keep 16 and nothing realigns them: nothing clamps, more is
    /// refused.
    fn kept_stack_align(&self) -> Option<u64> {
        Some(16)
    }

    fn max_alloca_align(&self) -> Option<u64> {
        None
    }

    /// An object aligned past 16 is kept at its alignment: the frame
    /// realigns the stack pointer for it (`frame::Layout::realign`).
    fn realigned_above(&self) -> Option<u64> {
        Some(16)
    }

    fn tti(&self) -> Option<Rc<dyn Tti>> {
        Some(Rc::new(AArch64::of_cpu(self.platform.cpu()).expect("a cpu the platform names")))
    }

    fn library(&self) -> Option<Rc<dyn llrm_mir::libfunc::Library>> {
        use llrm_mir::libfunc::{Darwin, Linux};
        let (int_bits, size_t_bits) = (32, 64);
        Some(match self.platform {
            Platform::Darwin => Rc::new(Darwin { int_bits, size_t_bits }),
            Platform::Linux => Rc::new(Linux { int_bits, size_t_bits }),
        })
    }

    fn lowering(&self) -> Option<Rc<dyn Lowering>> {
        Some(Rc::new(AArch64Lowering))
    }

    fn spaces(&self) -> Spaces {
        Spaces::FLAT
    }

    fn costs(&self) -> OperationCosts {
        OperationCosts::default()
    }

    /// Real bytes for the rate-priced decisions (unroll, inline growth, call
    /// overhead): every instruction is 4 bytes in the fixed-width encoding,
    /// and a store of a constant is a `movz` and the store. DEVIATE
    /// ARM64-BYTE-COSTS (owner arm64, exit 2027-03-31; measured 2026-12-26 in
    /// docs/working/arm64-class-rows.md: 167 of 927 functions with an `ADRP` or
    /// `MOVK` priced under their object, 3188 B; no decision tested):
    /// `ADRP`+`ADD` global addresses and `movz`/`movk` runs of wide
    /// constants are not in the table; `function_bytes` prices them as one
    /// instruction.
    fn byte_costs(&self) -> OperationCosts {
        let units = OperationCosts::default();
        let word = |units: i64| units * 4;
        OperationCosts {
            add: word(units.add),
            multiply: word(units.multiply),
            divide: word(units.divide),
            multiply_long: word(units.multiply_long),
            divide_long: word(units.divide_long),
            multiply_high: word(units.multiply_high),
            shift: word(units.shift),
            address: word(units.address),
            carry: word(units.carry),
            carry_step: word(units.carry_step),
            load: word(units.load),
            store: word(units.store),
            store_immediate: word(units.store_immediate) * 2,
            memory_update: word(units.memory_update),
            branch: word(units.branch),
            r#move: word(units.r#move),
            call: word(units.call),
            return_: word(units.return_),
            argument: word(units.argument.min(1)),
            pop: word(units.pop),
            adjust: word(units.adjust),
            float_add: word(units.float_add),
            float_multiply: word(units.float_multiply),
            float_divide: word(units.float_divide),
            float_load: word(units.float_load),
            float_load_folded: word(units.float_load_folded),
            float_store: word(units.float_store),
            extend: word(units.extend),
            set: word(units.set),
            fill: word(units.fill),
            fill_cell: word(units.fill_cell),
            copy: word(units.copy),
            copy_cell: word(units.copy_cell),
            direction: word(units.direction),
            ..units
        }
    }

    /// `x0`..`x15`, `x19`..`x28`: the allocatable integer registers.
    fn registers(&self) -> i64 {
        26
    }

    /// `x19`..`x28`.
    fn call_registers(&self) -> i64 {
        10
    }

    fn float_registers(&self) -> i64 {
        32
    }

    /// Base plus index, scaled by the access size or not, the index a 64-bit
    /// register or an extended 32-bit one.
    fn address_forms(&self) -> Vec<AddressForm> {
        let scales: BTreeSet<i64> = [1, 2, 4, 8].into_iter().collect();
        vec![AddressForm::new(8, scales, 0, 0, 0, false, None).expect("a well-formed address form")]
    }

    /// `AArch64PassConfig::addIRPasses`: `createGlobalMergePass(TM, 4095,
    /// OnlyOptimizeForSize = below -O3, MergeExternalByDefault = !MachO)`.
    fn global_merge(
        &self,
        aggressive: bool,
    ) -> Option<GlobalMerge> {
        Some(GlobalMerge {
            max_offset: 4095,
            size_only: !aggressive,
            optsize_counts: true,
            keep_data_indexed: true,
            mach_o: self.platform == Platform::Darwin,
            external: self.platform != Platform::Darwin,
        })
    }
}

#[cfg(test)]
mod library_tests {
    use llrm_mir::libfunc::{LibFunc, TargetLibraryInfo};

    use super::*;

    fn has_pattern(platform: Platform) -> bool {
        match (Arm64Machine { platform }).library() {
            Some(library) => TargetLibraryInfo::new(&*library).has(LibFunc::MemsetPattern16),
            None => false,
        }
    }

    /// A Darwin target stated no library, so the pass that forms
    /// `memset_pattern16` (gated on `TLI->has`) never did on arm64-macos.
    #[test]
    fn darwin_has_memset_pattern16_and_linux_does_not() {
        assert!(has_pattern(Platform::Darwin));
        assert!(!has_pattern(Platform::Linux));
    }
}
