//! `X86TargetLowering`'s custom lowerings of conditions: `setcc`, `select`
//! and `brcond` become `X86ISD::CMP`, `SETCC`, `CMOV` and `BRCOND` on EFLAGS.
//!
//! # How it works
//! A comparison is an `X86ISD::SUB` (or `CMP` against zero) whose second
//! result is the `i32` flags value. `SETCC` reads a condition code (a target
//! constant, the pin's `X86::CondCode`) and the flags; `CMOV` and `BRCOND`
//! read the same. `select` and `brcond` on an `i1`/`i8` that is not a compare
//! test it against zero. A CPU with no CMOV gets the same DAG: the matcher
//! picks the `CMOV_GR*` pseudos and the emitter expands them to a branch
//! (`EmitLoweredSelect`).
//!
//! # Runs
//! As `Hooks::lower_operation` of
//! [`llrm_codegen::backend::selectiondag::legalize_dag::DagLegalizer`] for
//! the nodes the action table makes Custom (integer types only here; floats
//! are B1d). A global address is the static, non-PIC form (`Wrapper` of the
//! target address); the GOT, PIC, DLL-import and TLS forms are not here, and
//! the action table makes it Custom at `i32` only (m16's `i16` is B0e's).
//!
//! DEVIATE SD200: not translated yet, so the nodes are the plain forms: the
//! reassociated and immediate forms of `LowerAndToBT`, the `SUB 0, x` and `XOR`
//! forms of `EmitCmp` (`EmitTest` does reuse an arithmetic result's flags), the
//! `SETCC_CARRY` and `CTTZ`-select folds of `LowerSELECT`, overflow
//! intrinsics, and the 16-bit immediate widening in `EmitCmp`. Reason: each
//! needs known-bits or use queries the DAG lacks. Exit: with the combiner
//! (B2). Owner llrm-target-x86-m64-c. Review 2026-11-24.
//!
//! # See also
//! LLVM's `LowerSETCC`
//! ([L25293](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L25293)),
//! `LowerSELECT`
//! ([L25834](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L25834)),
//! `LowerConditionalBranch`
//! ([L26550](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L26550)),
//! `EmitCmp`
//! ([L24085](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L24085)).

use llrm_codegen::backend::selectiondag::actions::TargetLowering;
use llrm_codegen::backend::selectiondag::dag::{MemBase, MemInfo, NodeData, SDNodeFlags, SDValue, SelectionDAG};
use llrm_codegen::backend::selectiondag::dag_combiner::{CombineHooks, CombineLevel};
use llrm_codegen::backend::selectiondag::isd::{CondCode, ISD};
use llrm_codegen::backend::selectiondag::known_bits::{
    known_bits, masked_value_is_zero, max_significant_bits, num_sign_bits,
};
use llrm_codegen::backend::selectiondag::legalize_dag::Hooks;
use llrm_codegen::backend::selectiondag::mvt::{EVT, MVT};

use super::x86_vshift::{constant_lanes, constant_vector};

/// The pin's `X86ISD` numbers, as the matcher table (`llrm-dagisel`) names
/// them.
pub mod x86isd {
    use llrm_codegen::backend::selectiondag::ISD;

    pub const ADC: ISD = ISD::Target(477);
    pub const FSHL: ISD = ISD::Target(625);
    pub const FSHR: ISD = ISD::Target(626);
    pub const SMUL: ISD = ISD::Target(744);
    pub const UMUL: ISD = ISD::Target(776);
    pub const ADD: ISD = ISD::Target(478);
    pub const AND: ISD = ISD::Target(485);
    pub const BRCOND: ISD = ISD::Target(493);
    /// `X86ISD::BT`: the carry flag is bit `n` of `x`.
    pub const BT: ISD = ISD::Target(497);
    /// `X86ISD::SETCC_CARRY`: `-1` if the condition holds in the carry flag
    /// (`sbb r, r`), else `0`.
    pub const SETCC_CARRY: ISD = ISD::Target(740);
    pub const BSF: ISD = ISD::Target(495);
    pub const BSR: ISD = ISD::Target(496);
    pub const CMOV: ISD = ISD::Target(507);
    pub const CMP: ISD = ISD::Target(508);
    /// `X86ISD::LLRM_PACK` (`crate::x86isd`): a dword from two words.
    pub const LLRM_PACK: ISD = ISD::Target(24597);
    /// `X86ISD::LLRM_FSCALE` (`crate::x86isd`): `x * 2**n` on the x87.
    pub const LLRM_FSCALE: ISD = ISD::Target(24598);
    /// `X86ISD::MUL_IMM`: a multiply by 3, 5 or 9 that is one `lea`.
    pub const MUL_IMM: ISD = ISD::Target(694);
    /// `X86ISD::VSHLI`, `VSRAI`, `VSRLI`: a vector shifted by an `i8` target
    /// constant (`PSLL*ri`, `PSRA*ri`, `PSRL*ri`).
    /// `X86ISD::PSHUFD`: `v4i32` lanes by an `i8` target constant (two bits a
    /// lane).
    pub const PSHUFD: ISD = ISD::Target(714);
    /// `X86ISD::PSADBW`: the sums of the absolute byte differences of two
    /// `v16i8` into the two `i64` lanes (`psadbw`).
    pub const PSADBW: ISD = ISD::Target(712);
    /// `X86ISD::MOVMSK`: the sign bit of each lane gathered into the low bits
    /// of an `i32` (`pmovmskb`, `movmskps`).
    pub const MOVMSK: ISD = ISD::Target(684);
    /// `X86ISD::PCMPEQ`, `PCMPGT`: the lanes of two vectors equal (signed
    /// greater), all ones or zero (`pcmpeq*`, `pcmpgt*`).
    pub const PCMPEQ: ISD = ISD::Target(702);
    pub const PCMPGT: ISD = ISD::Target(703);
    /// `X86ISD::CMPP`: the lanes of two float vectors compared by an `i8`
    /// predicate (`cmpps`, `cmppd`), all ones or zero.
    pub const CMPP: ISD = ISD::Target(513);
    /// `X86ISD::UNPCKL`: the low lanes of two vectors interleaved (`punpckl*`).
    pub const UNPCKL: ISD = ISD::Target(779);
    /// `X86ISD::CVTSI2P`: the low lanes of a `v4i32` as floating point
    /// (`cvtdq2pd`).
    pub const CVTSI2P: ISD = ISD::Target(537);
    /// `X86ISD::CVTTP2SI`: a vector of floats as signed words, truncated
    /// (`cvttps2dq`).
    pub const CVTTP2SI: ISD = ISD::Target(542);
    /// `X86ISD::VZEXT_MOVL`: lane 0 kept, the other lanes zeroed (`movd`/`movq`
    /// from a register).
    pub const VZEXT_MOVL: ISD = ISD::Target(951);
    /// `X86ISD::UNPCKH`: the high lanes of two vectors interleaved
    /// (`punpckh*`).
    pub const UNPCKH: ISD = ISD::Target(778);
    /// `X86ISD::PACKSS`: the lanes of two vectors narrowed by half with signed
    /// saturation (`packss*`).
    pub const PACKSS: ISD = ISD::Target(698);
    /// `X86ISD::PACKUS`: the lanes of two vectors narrowed by half with
    /// unsigned saturation (`packus*`).
    pub const PACKUS: ISD = ISD::Target(699);
    /// `X86ISD::PMULUDQ`: the unsigned products of the even `i32` lanes, as
    /// `v2i64`.
    pub const PMULUDQ: ISD = ISD::Target(710);
    /// `X86ISD::VSHL`, `VSRL`, `VSRA`: a vector shifted by the low quadword of
    /// a register (`psll*`, `psrl*`, `psra*` with an xmm count).
    pub const VSHL: ISD = ISD::Target(930);
    pub const VSRA: ISD = ISD::Target(936);
    pub const VSRL: ISD = ISD::Target(939);
    /// `X86ISD::SHUFP`: two lanes of the first vector and two of the second,
    /// by an `i8` target constant (`shufps`).
    pub const SHUFP: ISD = ISD::Target(742);
    /// `X86ISD::MOVSS`, `MOVSD`: the first operand with lane 0 of the second.
    pub const MOVSD: ISD = ISD::Target(686);
    pub const MOVSS: ISD = ISD::Target(690);
    /// `X86ISD::PSHUFHW`: the high four words by an `i8` target constant.
    pub const PSHUFHW: ISD = ISD::Target(715);
    /// `X86ISD::PEXTRW`: the word at an `i8` target constant, zero extended.
    pub const PEXTRW: ISD = ISD::Target(705);
    /// `X86ISD::PSHUFLW`: the low four words by an `i8` target constant.
    pub const PSHUFLW: ISD = ISD::Target(716);
    /// `X86ISD::ANDNP`: `~a & b` (`pandn`).
    pub const ANDNP: ISD = ISD::Target(486);
    pub const VSHLI: ISD = ISD::Target(933);
    pub const VSRAI: ISD = ISD::Target(937);
    pub const VSRLI: ISD = ISD::Target(941);
    /// Real mode's `les`/`lds` (`tools/dagisel/own_ids.txt`): the offset, a
    /// chain; the segment is read back from `ES`/`DS`.
    pub const LES: ISD = ISD::Target(24576);
    pub const LDS: ISD = ISD::Target(24577);
    /// A huge pointer plus an `i32` byte delta (a GEP the builder cannot
    /// prove stays in its segment): `(far, i32) -> far`. Expanded by the
    /// type legalizer, never selected.
    pub const HUGE_ADD: ISD = ISD::Target(24590);
    /// `llrm.ia16.window.p1.p3` as a node: a huge pointer with whole selector
    /// steps of its offset moved into the selector, `far -> far`. Expanded by
    /// the type legalizer, never selected (24578..24580 are the asm
    /// pass-through nodes).
    pub const LLRM_WINDOW: ISD = ISD::Target(24581);
    /// `llrm.ia16.ptrdiff`: the bytes between two carried huge pointers,
    /// `(far, far) -> i32`. Expanded by the type legalizer, never selected.
    pub const LLRM_PTRDIFF: ISD = ISD::Target(24583);
    pub const OR: ISD = ISD::Target(697);
    /// `X86ISD::LADD`, `LSUB`, `LAND`, `LOR`, `LXOR`: the `lock`ed
    /// read-modify-write of a cell whose old value nothing reads: `chain,
    /// pointer, value`, giving `i32` flags and the chain.
    pub const LADD: ISD = ISD::Target(651);
    pub const LAND: ISD = ISD::Target(652);
    pub const LOR: ISD = ISD::Target(662);
    pub const LSUB: ISD = ISD::Target(663);
    pub const LXOR: ISD = ISD::Target(665);
    /// `X86ISD::LCMPXCHG_DAG`: `chain, pointer, new value, size, glue`, the
    /// expected value in the accumulator the glue carries; giving the chain
    /// and the glue (the flags the compare left).
    pub const LCMPXCHG_DAG: ISD = ISD::Target(661);
    pub const SETCC: ISD = ISD::Target(739);
    pub const SBB: ISD = ISD::Target(728);
    pub const SUB: ISD = ISD::Target(762);
    pub const WRAPPER: ISD = ISD::Target(953);
    /// `X86ISD::WrapperRIP`: a symbol addressed from `%rip`.
    pub const WRAPPER_RIP: ISD = ISD::Target(954);
    /// `X86ISD::FP_TO_INT_IN_MEM`: `fist` of an x87 value to a stack slot.
    pub const FP_TO_INT_IN_MEM: ISD = ISD::Target(617);
    /// `X86ISD::FILD`: `fild` of an integer in memory to an x87 value.
    pub const FILD: ISD = ISD::Target(586);
    /// `X86ISD::FIST`: `fist` of an x87 value in the current rounding mode.
    pub const FIST: ISD = ISD::Target(587);
    /// `X86ISD::FCMP`: the flags of an x87 compare (`fucom`, `fnstsw`,
    /// `sahf` on a 486).
    pub const FCMP: ISD = ISD::Target(576);
    /// `X86ISD::STRICT_FCMP`: (chain, lhs, rhs) to (flags, chain), a quiet
    /// compare.
    pub const STRICT_FCMP: ISD = ISD::Target(753);
    /// `X86ISD::STRICT_FCMPS`: the signaling compare.
    pub const STRICT_FCMPS: ISD = ISD::Target(754);
    /// `X86ISD::FSETCC`: `cmpss`/`cmpsd` with an immediate predicate, all
    /// ones or all zeros in the scalar.
    pub const FSETCC: ISD = ISD::Target(622);
    pub const XOR: ISD = ISD::Target(955);
    /// `X86ISD::FAND`/`FOR`/`FXOR`: `andps`/`orps`/`xorps` on a scalar float
    /// and a 16-byte pool mask.
    pub const FAND: ISD = ISD::Target(574);
    pub const FOR: ISD = ISD::Target(615);
    pub const FXOR: ISD = ISD::Target(634);
}

/// `X86::ES`, the segment `les` loads.
pub const ES: u32 = 31;

/// `X86::CondCode`.
pub mod cond {
    pub const O: u128 = 0;
    pub const NO: u128 = 1;
    pub const B: u128 = 2;
    pub const AE: u128 = 3;
    pub const E: u128 = 4;
    pub const NE: u128 = 5;
    pub const BE: u128 = 6;
    pub const A: u128 = 7;
    pub const S: u128 = 8;
    pub const NS: u128 = 9;
    pub const P: u128 = 10;
    pub const NP: u128 = 11;
    pub const L: u128 = 12;
    pub const GE: u128 = 13;
    pub const LE: u128 = 14;
    pub const G: u128 = 15;
}

/// The custom lowerings, for a CPU with or without CMOV.
pub struct X86Lowering<'a> {
    pub cmov: bool,
    /// DEVIATE X87-SHARE ([`combine_shared_product`]): x87 floats only.
    pub share_products: bool,
    /// Scalar floats live in xmm registers (`isScalarFPTypeInSSEReg`).
    pub sse2: bool,
    /// `hasMinSize`: llrm's `-Os` as well as `-Oz`.
    pub min_size: bool,
    /// `-Os` on a target that keeps `imul` only where it is strictly smaller
    /// than the pin's chain (DEVIATE MUL-OS): `min_size` then holds for the
    /// other rules, not for `combineMul`.
    pub imul_if_smaller: bool,
    /// The build is for size (`-Os`, `-Oz`): `hasOptSize`, whatever `min_size`
    /// says.
    pub for_size: bool,
    /// MUL-HOT (no target sets it since 2026-12-01): the block runs more
    /// than once per run of the program (its frequency over the function's
    /// entry times how often its direct callers run it) at
    /// `-Os`, so `combineMul` decomposes as the pin does at `-Os` (`hasMinSize`
    /// is `-Oz`'s): the chain is bytes the module pays once and clocks it
    /// saves on every run.
    pub hot_chains: bool,
    /// The target adds three-address (`lea`) and the build is for speed: flat
    /// 32-bit and 64-bit, not `-Os`. DEVIATE SD448
    /// ([`combine_masked_xor_difference`]) is made there only.
    pub three_address_adds: bool,
    /// The pin chains an `i16` multiply by a constant: it promotes it to `i32`
    /// ([L64277][promote]) and `combineMul` builds the `lea`/shift chain there.
    /// Where `i16` is not promoted (m16, `is_desirable_to_promote_op`) the same
    /// chain is built at `i16`, without the promotion's `66h`/`67h` prefixes.
    /// Consequence of DEVIATE SD441, which holds the exit.
    ///
    /// [promote]:
    /// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L64277
    pub i16_mul_chains: bool,
    /// DEVIATE PACK-PUSH: a size build's word joins are `LLRM_PACK`
    /// (`Tti::packs_words_by_push_at_size`).
    pub packs_by_push: bool,
    /// `visitSIGN_EXTEND_INREG`'s `(sext_inreg (extload x))` is `(sextload x)`
    /// (`movsx r, [m]`, not a load, `movsx`, `movsxd`). On for the x86 targets
    /// (the 2026-11-03 A/B at m16, m32 and m64 has no larger cell from it).
    pub sext_load: bool,
    /// `X86TargetLowering::isZExtFree(i32, i64)`: `Subtarget.is64Bit()`.
    pub zext_free: bool,
    /// DEVIATE X87-STATUS: an x87 compare's conditions test its status word
    /// (`LLRM_FSTATUS`, `LLRM_STATUS_TEST`) where the pin `sahf`s it.
    pub status_word_tests: bool,
    /// `Tti::imul_over_chains` (DEVIATE SD447).
    pub imul_over_chains: bool,
    /// What prices a constant multiply that `combineMul` leaves an `imul`
    /// (DEVIATE SD446-MUL-M16, m16 only); none keeps the pin's `imul`.
    pub profile: Option<MulPricing<'a>>,
    /// The target's `mul` reads the length of its r/m operand (the 486's
    /// early-out): `Some(flat)`, `flat` for the 32- and 64-bit address modes.
    /// DEVIATE SD444 ([`CombineHooks::multiply_high_magic_first`]).
    pub multiply_early_out: Option<bool>,
    /// What a seq_cst fence is lowered to.
    pub locked_stack_op: LockedStackOp,
}

/// `emitLockedStackOp`'s `lock or dword [sp + disp], 0`.
#[derive(Clone, Copy, Default)]
pub struct LockedStackOp {
    /// `X86::LOCK_OR32mi8`, by name from the target's table.
    pub opcode: u16,
    /// The base: `rsp` at 64 bits, else `esp` (m16 too, as the pin's `code16`).
    pub stack_pointer: llrm_lir::registers::RegId,
    /// `has128ByteRedZone`: `disp` is -64.
    pub red_zone: bool,
}

/// The sheet, the target and the block a constant multiply is priced against.
#[derive(Clone, Copy)]
pub struct MulPricing<'a> {
    pub cpu: &'a llrm_codegen::backend::cpu::Profile,
    pub arch: &'a dyn llrm_target::Target,
    /// The block's frequency over the entry's.
    pub freq: f64,
    /// `Tti::speed_milliclocks_per_byte`.
    pub milliclocks_per_byte: i64,
}

impl CombineHooks for X86Lowering<'_> {
    /// `BuildUDIV` widens an `i32` divide to `i64` where a wide multiply is
    /// legal ([L7031]): x86-64, whose `isZExtFree(i32, i64)` is true.
    fn widened_unsigned_divide_type(
        &self,
        vt: EVT,
    ) -> Option<EVT> {
        (self.zext_free && vt == EVT::I32).then_some(EVT::I64)
    }

    fn zero_extend_i32_to_i64_free(&self) -> bool {
        self.zext_free
    }

    /// `X86TargetLowering::isVectorClearMaskLegal` is `isShuffleMaskLegal`, a
    /// legal type that is not 64 bits wide. DEVIATE X86V3 (owner x86-m64,
    /// exit 2027-03-31 or when the port of `lowerVECTOR_SHUFFLE` lands):
    /// refused, so the `and` stays a `pand`; a shuffle here goes through the
    /// stack (`VECTOR_SHUFFLE` is Expand).
    fn is_vector_clear_mask_legal(
        &self,
        _mask: &[i32],
        _vt: EVT,
        _type_legal: bool,
    ) -> bool {
        false
    }

    /// The masks `x86_shuffle` lowers (DEVIATE X86V3, narrowed).
    fn lowers_shuffle_in_registers(
        &self,
        mask: &[i32],
        vt: EVT,
    ) -> bool {
        super::x86_shuffle::lowers_in_registers(vt, mask)
    }

    /// `X86TargetLowering::shouldNormalizeToSelectSequence` is true unless CCMP
    /// (APX) keeps the `and`/`or` tree.
    ///
    /// DEVIATE SQ1 (owner greedy-subreg, exit 2027-03-24, checked 2026-12-24):
    /// only where there is a `cmov`. Without one the split is two branches
    /// where the merged condition was one `sete`/`or`/branch; the pin's
    /// `EmitLoweredSelect` shares the compare of back-to-back selects, ours
    /// does not: the 126 host BASIC modules grow 9 B at m32 -Os and 125 B
    /// at -O2. Exit: the select expansion shares the flags.
    fn normalize_to_select_sequence(
        &self,
        _vt: EVT,
        _cond_vt: EVT,
    ) -> bool {
        self.cmov
    }

    /// `X86TargetLowering::shouldFoldConstantShiftPairToMask` is the default
    /// (true) unless the target has fast shift masks. DEVIATE X86-SHIFTPAIR-OS
    /// (owner x86-m16, exit 2027-03-31): at `-Os` on m16 the pair stays where
    /// the mask is dearer in bytes than the second shift: a 32-bit `shl 16;
    /// shr 12` is 8 B, `shl 4` and a 32-bit `and` 11 B (the runtime's `ad`,
    /// `far`). Measured 2026-12-24, the pin's fold: +200 B over 16 of 244
    /// programs, none smaller. Exit: the pin's fold priced by bytes
    /// at every x86 size build.
    fn should_fold_constant_shift_pair_to_mask(
        &self,
        dag: &SelectionDAG,
        shift: SDValue,
    ) -> bool {
        if !(self.for_size && self.i16_mul_chains) {
            return true;
        }
        let inner = dag.operand(shift, 0);
        let (Some(first), Some(second)) = (dag.constant(dag.operand(inner, 1)), dag.constant(dag.operand(shift, 1)))
        else {
            return true;
        };
        let bits = dag.value_type(shift).size_in_bits();
        let (Ok(first), Ok(second)) = (u32::try_from(first), u32::try_from(second)) else { return true };
        mask_form_is_no_larger(dag.opcode(inner) == ISD::Shl, first, second, bits, 16)
    }

    /// DEVIATE: off at m16 (`i16_mul_chains`), see the trait.
    fn select_cc_to_shift_and(&self) -> bool {
        !self.i16_mul_chains
    }

    /// `tryStoreMergeOfLoads`' vector arm: the vector types the target holds
    /// are the 128-bit ones of `x86_64_vectors`, empty elsewhere.
    fn merge_stores_to_vectors(&self) -> bool {
        true
    }

    /// `X86TargetLowering::mergeStoresAfterLegalization`: `!MemVT.isVector()`.
    /// The only vector a store here holds is the opaque 16 bytes of an SSE
    /// move (`I128`).
    fn merge_stores_after_legalization(
        &self,
        mem: EVT,
    ) -> bool {
        mem != EVT::Simple(MVT::I128)
    }

    /// `foldBinOpIntoSelect`, `visitXOR`'s `(xor (and x, y), y)` and
    /// `SimplifySetCC`'s GE/LE canonicalization: the pin runs them on x86.
    /// Judged on `bintree`, `jpeg_*` and `particle` (m16 and C,
    /// `-Os`/`-O2`): fewer bytes or clocks, none worse. The
    /// other default-off combines either changed nothing there or cost a byte
    /// (`rebuild_brcond_condition`) and stay off.
    /// DEVIATE: the remaining pin combines stay off for x86. Exit 2026-12-01.
    fn fold_bin_op_into_select(&self) -> bool {
        true
    }

    /// `X86TargetLowering::isLegalAddImmediate`: `isInt<32>`. Without it
    /// `add(mul(add(A, CA), CM), CB)` folded the LCG chain of mul_constants
    /// into 64-bit constants (+875 B at -O2/-O3).
    fn legal_add_immediate(
        &self,
        imm: i64,
    ) -> bool {
        i32::try_from(imm).is_ok()
    }

    /// `visitMUL`'s `(mul (add x, c1), c2)` is `(add (mul x, c2), c1*c2)` when
    /// the other multiply of `x` by `c2` is in the DAG: the pin's x86 runs
    /// it (`isMulAddWithConstProfitable` has no X86 override). Judged on
    /// the whole corpus: 16 cells smaller (-1795 B), m16 -Os lru +1 B (a
    /// 6-byte real-mode `lea`). DEVIATE: off at m16 outside `-Os`: the
    /// constant leaves a 3-part `lea` for a trailing `add`,
    /// regparm3_matrix_4/_22 -40..-62 B but +62..+84 instructions,
    /// +38 and +32 clk-eq at 1 clk = 2 B (the pin splits too). Exit 2026-12-01.
    fn fold_mul_of_add_with_constant(&self) -> bool {
        !self.i16_mul_chains || self.min_size
    }

    /// `X86TargetLowering::decomposeMulByConstant` ([L3636][pin]), a vector: a
    /// multiply by `2^n + 1`, `2^n - 1`, `1 - 2^n` or `-(2^n + 1)` is a
    /// shift and an add or subtract unless the multiply is legal and fast
    /// (`pmullw`). A scalar is `combineMul`'s (DEVIATE SD446-MUL-M16).
    ///
    /// [pin]:
    /// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L3636
    fn decompose_mul_by_constant(
        &self,
        vt: EVT,
        c: u128,
    ) -> bool {
        if !vt.is_vector() || vt == EVT::Simple(MVT::V8I16) {
            return false;
        }
        let bits = vt.element().size_in_bits();
        let mask = if bits >= 128 { u128::MAX } else { (1u128 << bits) - 1 };
        let power_of_two = |value: u128| (value & mask).is_power_of_two();
        let product = c & mask;
        power_of_two(product.wrapping_add(1))
            || power_of_two(product.wrapping_sub(1))
            || power_of_two(1u128.wrapping_sub(product))
            || power_of_two(product.wrapping_add(1).wrapping_neg())
    }

    /// `replaceStoreOfFPConstant`: a `double` constant is stored as an `i64`
    /// (m64) or two `i32` (m32). The pin runs it on x86 (`isFPImmLegal` keeps
    /// only +-0.0, +-1.0). Judged by all allocated bytes: m64 smaller in 9 of
    /// 9 cells (the pool entry goes).
    fn store_fp_constant_as_i64(&self) -> bool {
        true
    }

    /// `visitORCommutative`'s `(or (and x, y), x)` is `x`: the pin runs it on
    /// x86. No corpus cell reaches it (the mid-end absorbs first).
    fn fold_or_absorption(&self) -> bool {
        true
    }

    /// `reduceLoadWidth` through a `freeze` between the mask and the load: the
    /// pin runs it on x86. No corpus cell reaches it.
    fn reduce_load_width_through_freeze(&self) -> bool {
        true
    }

    /// `visitBRCOND`'s `rebuildSetCC`: `!bad` on an `i1` global is `cmp byte
    /// [bad], 1; jne`, not `mov al; not al; test al, 1; jne` (jpeg_fixed
    /// `-Os` m64, 2 sites, 8 B). The m16 judging cost a byte, so m16 stays off;
    /// m32 asks too (x_hash `-Os`: `not dl; test dl, 1; je`, +5 B on the pin).
    /// DEVIATE: off at m16. Exit 2026-12-01.
    fn rebuild_brcond_condition(&self) -> bool {
        self.zext_free || !self.i16_mul_chains
    }

    /// `visitAND`'s `(and (extload i1), 1)` is a `zextload`, so the branch
    /// above compares the loaded byte without `and al, 1`. DEVIATE: off
    /// at m16, with it.
    fn fold_and_of_extload(&self) -> bool {
        self.zext_free || !self.i16_mul_chains
    }

    fn fold_xor_of_and_with_mask(&self) -> bool {
        true
    }

    fn sub_without_borrow_is_xor(&self) -> bool {
        true
    }

    /// The pin's `SimplifySetCC` zext narrowing (no x86 hook gates it): `cmp
    /// dl, 40`, not `and esi, 255; cmp esi, 40`, for a switch on a loop-carried
    /// byte (`x86_narrow_zext_compare` test).
    fn narrow_zext_setcc(&self) -> bool {
        true
    }

    /// `BuildSDIV`/`BuildUDIV` widen to a legal `i64` multiply for an `i32`
    /// divisor too (`imul rax, rcx, 0xCCCCCCCD; shr rax, 35`), where ours kept
    /// the `div` (an `i32` has no `MULHS` here). Where `i64` is not legal
    /// (m16, m32) `can_do(Mul, i64)` refuses it.
    fn widen_multiply_high_any_width(&self) -> bool {
        true
    }

    /// DEVIATE SD444: a division's full-width magic goes to `EAX`, so the
    /// dividend is the r/m operand whose length the 486 reads (the rule of
    /// `x86_mul::magic_is_wider`, asked here where the dividend still has its
    /// known bits). The pin's order, magic as the r/m operand, is kept where
    /// the multiply has no early-out.
    fn multiply_high_magic_first(
        &self,
        dag: &SelectionDAG,
        signed: bool,
        dividend: SDValue,
        magic: SDValue,
    ) -> bool {
        let Some(flat) = self.multiply_early_out else { return false };
        let Some(value) = dag.constant(magic) else { return false };
        if dag.constant(dividend).is_some() {
            return false;
        }
        let width = dag.value_type(dividend).size_in_bits();
        let all = u64::MAX.checked_shr(u64::BITS - width.min(u64::BITS)).unwrap_or(0);
        let known_zero = llrm_codegen::backend::selectiondag::known_bits::known_bits(dag, dividend).zero as u64 & all;
        llrm_x86_dagisel::x86_mul::magic_is_wider(value as i64, width, signed, flat, known_zero)
    }

    /// `visitSRA`'s `(sra (trunc (srl x, c1)), c2)` is `(trunc (sra x, c1 +
    /// c2))`: the widened divide's `shr 32; sar k` is one `sar 32 + k`.
    fn fold_sra_of_trunc_of_shift(&self) -> bool {
        true
    }

    /// `X86TargetLowering::shouldTransformSignedTruncationCheck`: a scalar
    /// check whose type and kept width are both a size `movsx` takes (8, 16,
    /// 32, 64). `(add x, 1<<(k-1)) u< 1<<k` then is `sext_inreg x, k == x`: no
    /// 64-bit constant, one `movslq; cmp` for the add, the constant and the
    /// compare.
    fn should_transform_signed_truncation_check(
        &self,
        vt: EVT,
        kept_bits: u32,
    ) -> bool {
        let movsx = |bits: u32| matches!(bits, 8 | 16 | 32 | 64);
        vt.is_integer() && movsx(vt.size_in_bits()) && movsx(kept_bits)
    }

    fn canonicalize_ge_le(&self) -> bool {
        true
    }

    /// `X86TargetLowering::hasAndNotCompare`: NOT+TEST for any scalar integer.
    /// `hasAndNot`: `pandn` for a 128-bit vector; a scalar needs BMI.
    fn has_and_not(
        &self,
        vt: EVT,
        _constant: bool,
    ) -> bool {
        vt.is_vector() && vt.size_in_bits() >= 128 && self.sse2
    }

    fn has_and_not_compare(
        &self,
        vt: EVT,
    ) -> bool {
        vt.is_integer()
    }

    /// `X86TargetLowering::isTruncateFree`: any narrower integer.
    fn is_truncate_free(
        &self,
        from: EVT,
        to: EVT,
    ) -> bool {
        from.is_integer() && to.is_integer() && from.size_in_bits() > to.size_in_bits()
    }

    /// `X86TargetLowering::isZExtFree(EVT, EVT)`: `i32` to `i64` on x86-64.
    fn is_zext_free(
        &self,
        from: EVT,
        to: EVT,
    ) -> bool {
        self.zext_free && from == EVT::I32 && to == EVT::I64
    }

    /// Where `i16` is native (`i16_mul_chains`: m16) a dword's halves are the
    /// registers it is returned and passed in.
    fn split_dword_loads(&self) -> bool {
        self.i16_mul_chains
    }

    fn pack_word_pairs(&self) -> bool {
        true
    }

    fn word_pack(&self) -> Option<ISD> {
        self.packs_by_push.then_some(x86isd::LLRM_PACK)
    }

    fn push_freeze_through_operands(&self) -> bool {
        true
    }

    /// DEVIATE SD213-OS (see `poison::Assume`): at `-Os` a load through a
    /// defined pointer is defined.
    fn loads_are_defined(&self) -> bool {
        self.for_size
    }

    fn fold_sext_in_reg_of_load(&self) -> bool {
        self.sext_load
    }

    /// DEVIATE AVG-SUM: `add`, `adc 0` and a double shift are two instructions
    /// fewer.
    fn averages_by_bits(
        &self,
        op: ISD,
        vt: EVT,
    ) -> bool {
        (op, vt) != (ISD::AvgFloorU, EVT::I32)
    }

    /// `X86TargetLowering::isTruncateFree` (any narrowing of integers) and
    /// `isZExtFree` (i32 to i64 on x86-64).
    fn free_narrowing(
        &self,
        wide: EVT,
        narrow: EVT,
    ) -> bool {
        self.zext_free && wide == EVT::I64 && narrow == EVT::I32
    }

    /// `X86TargetLowering::isNarrowingProfitable`.
    fn narrowing_profitable(
        &self,
        wide: EVT,
        narrow: EVT,
    ) -> bool {
        !(wide == EVT::I32 && narrow == EVT::I16)
    }

    fn is_compare_with_flags(
        &self,
        user: ISD,
    ) -> bool {
        user == x86isd::CMP
    }

    /// DEVIATE G1 (x87 only: with SSE the conversion is in registers): the
    /// `fist` to a scratch slot, the load of the slot and the store of it
    /// become one `fist` to the store's address.
    ///
    /// Taken only when the slot is the pair's alone (the `fist` is read by
    /// that load, the slot node by those two), the load's value is the store's
    /// only input, all three are plain accesses of one width, and the
    /// conversion does not widen (an unsigned `i32` goes through an `i64` slot
    /// and is left). The new `fist` takes the store's chain, so it runs where
    /// the store did and orders against every access as the store did.
    /// O(1) per store.
    fn store_of_converted_slot(
        &self,
        dag: &mut SelectionDAG,
        store: SDValue,
    ) -> Option<SDValue> {
        if self.sse2 {
            return None;
        }
        let (chain, value, address) = (dag.operand(store, 0), dag.operand(store, 1), dag.operand(store, 2));
        let NodeData::Mem(stored) = dag.node(store).data else { return None };
        let plain = |info: &MemInfo| !info.volatile && info.ordering.is_none() && info.ext.is_none();
        if dag.opcode(value) != ISD::Load || !dag.has_one_use(value.node) || !plain(&stored) {
            return None;
        }
        let NodeData::Mem(loaded) = dag.node(value).data else { return None };
        if !plain(&loaded) || loaded.mem_vt != stored.mem_vt || dag.value_type(value) != stored.mem_vt {
            return None;
        }
        let fist = dag.operand(value, 0);
        if fist.res != 0 || !matches!(dag.opcode(fist), x86isd::FIST | x86isd::FP_TO_INT_IN_MEM) {
            return None;
        }
        let NodeData::Mem(converted) = dag.node(fist).data else { return None };
        let slot = dag.operand(fist, 2);
        if !plain(&converted)
            || converted.mem_vt != loaded.mem_vt
            || dag.opcode(slot) != ISD::FrameIndex
            || dag.operand(value, 1) != slot
            || !dag.has_one_use(fist.node)
            || dag.use_count_up_to(slot.node, 3) != 2
        {
            return None;
        }
        let info = MemInfo { align: stored.align, base: stored.base, space: stored.space, ..converted };
        let opcode = dag.opcode(fist);
        let converted_value = dag.operand(fist, 1);
        // Chained where the store was, so every access that came before it in
        // the program still comes before the `fist`, whatever it aliases.
        Some(dag.intern(
            opcode,
            &[EVT::OTHER],
            &[chain, converted_value, address],
            SDNodeFlags::default(),
            NodeData::Mem(info),
        ))
    }

    fn has_target_combine(
        &self,
        op: ISD,
    ) -> bool {
        op == ISD::Mul
            || (self.share_products && (op == ISD::FAdd || op == ISD::FSub))
            || (self.sse2 && matches!(op, ISD::FMinNum | ISD::FMaxNum))
            || op == ISD::SetCC
            || op == ISD::Select
            || op == ISD::Add
            || op == ISD::Or
            || op == ISD::Xor
            || op == ISD::And
            || op == ISD::Sub
            || op == ISD::VecReduceOr
            || op == ISD::VecReduceAnd
            || op == ISD::ExtractElement
            || op == ISD::BitCast
            || op == ISD::SignExtend
            || op == ISD::ZeroExtend
            || op == ISD::AnyExtend
            || op == x86isd::ADD
            || op == x86isd::SUB
            || op == x86isd::CMOV
            || op == x86isd::SETCC
            || op == x86isd::BRCOND
            || op == x86isd::ADC
            || op == x86isd::SBB
            || op == ISD::UIntToFp
            || op == ISD::SIntToFp
    }

    fn perform_dag_combine(
        &mut self,
        dag: &mut SelectionDAG,
        node: SDValue,
        level: CombineLevel,
    ) -> Option<SDValue> {
        match dag.opcode(node) {
            ISD::Mul if self.imul_if_smaller && !self.hot_chains && dag.value_type(node) != EVT::I64 => {
                combine_mul(dag, node, level, false, self.i16_mul_chains, self.imul_over_chains, self.profile).filter(
                    |chain| {
                        let imul = if dag.constant(dag.operand(node, 1)).is_some_and(|bits| {
                            let bits = bits as u32 as i32;
                            (-128..128).contains(&bits)
                        }) {
                            3
                        } else {
                            6
                        };
                        // A trailing `shl 1..3` whose users are all adds folds
                        // into the address's scale
                        // (`t[3 * i]` as `[t + r*4]`):
                        // no bytes of its own.
                        let scale = |shift: SDValue| {
                            dag.constant(dag.operand(shift, 1)).is_some_and(|by| (1..=3).contains(&by))
                        };
                        let folds = dag.opcode(*chain) == ISD::Shl
                            && scale(*chain)
                            && dag.users(node).all(|user| dag.opcode(SDValue { node: user, res: 0 }) == ISD::Add);
                        let body = if folds { dag.operand(*chain, 0) } else { *chain };
                        chain_bytes(dag, body, dag.operand(node, 0)) <= imul
                    },
                )
            }
            ISD::Mul if dag.value_type(node).is_vector() => {
                if self.sse2 {
                    combine_vector_mul_width(dag, node)
                } else {
                    None
                }
            }
            ISD::Mul => combine_mul(
                dag,
                node,
                level,
                self.min_size && !self.hot_chains,
                self.i16_mul_chains,
                self.imul_over_chains,
                self.profile,
            ),
            ISD::SetCC => combine_integer_setcc(dag, node, level),
            ISD::Add => combine_add(dag, node),
            ISD::Or => combine_compare_equal(dag, node, self.sse2, self.zext_free)
                .or_else(|| combine_or_xor_with_setcc(dag, node))
                .or_else(|| combine_or(dag, node)),
            ISD::Xor => combine_or_xor_with_setcc(dag, node),
            ISD::And => combine_compare_equal(dag, node, self.sse2, self.zext_free)
                .or_else(|| super::x86_vshift::combine_and_not(dag, node)),
            ISD::Sub => combine_sub(dag, node, self.three_address_adds),
            ISD::FAdd | ISD::FSub => combine_shared_product(dag, node),
            ISD::FMinNum | ISD::FMaxNum if self.sse2 => combine_fmin_num_fmax_num(dag, node, self.min_size),
            x86isd::ADD | x86isd::SUB => combine_x86_add_sub(dag, node),
            ISD::Select => combine_select_of_two_constants(dag, node, self.zext_free),
            x86isd::CMOV => combine_cmov(dag, node),
            x86isd::SETCC => combine_setcc(dag, node),
            x86isd::BRCOND => combine_brcond(dag, node),
            x86isd::ADC | x86isd::SBB => combine_adc_sbb(dag, node),
            ISD::UIntToFp => combine_narrow_lanes_to_fp(dag, node).or_else(|| combine_uint_to_fp(dag, node)),
            ISD::SIntToFp => combine_narrow_lanes_to_fp(dag, node),
            ISD::VecReduceOr | ISD::VecReduceAnd => combine_reduce_of_compare(dag, node, level),
            ISD::ExtractElement => combine_byte_sum_chain(dag, node),
            ISD::BitCast => super::x86_bool_vector::combine_bitcast_of_bool_vector(dag, node, level, self.sse2),
            ISD::SignExtend | ISD::ZeroExtend | ISD::AnyExtend => {
                super::x86_bool_vector::combine_extend_bool_vector_in_reg(dag, node, level, self.sse2)
            }
            opcode if super::x86_shuffle_combine::is_combined(opcode) => {
                super::x86_shuffle_combine::combine_shuffle_chain(dag, node)
            }
            _ => None,
        }
    }

    fn target_shrink_demanded_constant(
        &mut self,
        dag: &mut SelectionDAG,
        op: SDValue,
        demanded: u128,
        _level: CombineLevel,
    ) -> Option<Option<SDValue>> {
        x86_shrink_demanded_constant(dag, op, demanded, self.i16_mul_chains)
    }

    fn promote_type(
        &self,
        dag: &SelectionDAG,
        tli: &TargetLowering,
        op: SDValue,
    ) -> Option<EVT> {
        is_desirable_to_promote_op(dag, tli, op)
    }

    /// `X86TargetLowering::isTypeDesirableForOp`: no `vXi8` shift, no `i8`
    /// multiply or shift left, and none of the `i16` operations it promotes.
    fn is_type_desirable_for_op(
        &self,
        op: ISD,
        vt: EVT,
        legal: bool,
    ) -> bool {
        if !legal {
            return false;
        }
        if op == ISD::Shl && vt.is_vector() && vt.element() == EVT::I8 {
            return false;
        }
        if matches!(op, ISD::Mul | ISD::Shl) && vt == EVT::I8 {
            return false;
        }
        vt != EVT::I16
            || !matches!(
                op,
                ISD::Load
                    | ISD::SignExtend
                    | ISD::ZeroExtend
                    | ISD::AnyExtend
                    | ISD::Mul
                    | ISD::And
                    | ISD::Or
                    | ISD::Xor
                    | ISD::Shl
                    | ISD::Sra
                    | ISD::Srl
                    | ISD::Sub
                    | ISD::Add
            )
    }
}

/// `X86TargetLowering::targetShrinkDemandedConstant`, scalar part: an `and`
/// mask is not shrunk below what a `movzx` matches. The mask is rounded up to
/// a byte, then a power of two; if that is the mask, it stays; if it only
/// differs in undemanded bits, it becomes that.
fn x86_shrink_demanded_constant(
    dag: &mut SelectionDAG,
    op: SDValue,
    demanded: u128,
    keep_imm8: bool,
) -> Option<Option<SDValue>> {
    if dag.opcode(op) != ISD::And {
        return None;
    }
    let vt = dag.value_type(op);
    let mask = dag.constant(dag.operand(op, 1))?;
    let shrunk = mask & demanded;
    let active = 128 - shrunk.leading_zeros();
    if active == 0 {
        return None;
    }
    let width = active.max(8).next_power_of_two().min(vt.size_in_bits());
    let zero_extend = llrm_codegen::backend::selectiondag::fold::mask(width);
    if zero_extend == mask {
        return Some(None);
    }
    if zero_extend & !(mask | !demanded) != 0 {
        // DEVIATE SD212c, m16 only (`keep_imm8` is `i16_mul_chains`, the
        // DEVIATE M1 / SD441 switch): the generic shrink would turn an imm8
        // mask (`-64`) into an imm32 (`0x0FFFFFC0`), 3 B longer for the same
        // work. Keep it. Exit: with the M1 review, 2026-12-01; owner
        // llrm-target-wasm.
        return (keep_imm8 && mask & !demanded != 0 && is_imm8_mask(mask, vt.size_in_bits())).then_some(None);
    }
    let new_mask = dag.get_constant(zero_extend, vt);
    let x = dag.operand(op, 0);
    Some(Some(dag.get_node(ISD::And, vt, &[x, new_mask])))
}

/// A mask of 16 bits or more that an `and` encodes as a sign-extended imm8.
fn is_imm8_mask(
    mask: u128,
    bits: u32,
) -> bool {
    if bits < 16 {
        return false;
    }
    let sign = 1u128 << (bits - 1);
    let signed = if mask & sign != 0 { (mask as i128) - (1i128 << bits) } else { mask as i128 };
    (-128..=127).contains(&signed)
}

/// Whether this target promotes `i16` (and `i8` multiply) operations to `i32`
/// (SD441: not at m16). `is_desirable_to_promote_op` and the `i16` multiply
/// chain both ask this, so the chain is built exactly where nothing promotes.
pub fn promotes_i16(tli: &TargetLowering) -> bool {
    !tli.types.has_far_pointer()
}

/// DEVIATE I8-LEA (owner x86, exit 2027-03-10, row I8-LEA, m64 only: at
/// m32 -Os the extra zero-extends and moves cost +86 B on QB): `(x << 1) + C`
/// at `i8`, and the shift feeding only it, is done in `i32` so it selects one
/// `lea C(x, x)`. gcc's `ix86_expand_int_movcc` does the same for a constant
/// difference of 2; the pin keeps `i8` shift and add in `i8`, which has no
/// `lea`. The `lea` leaves EFLAGS alone, where shift and add clobber them.
fn is_i8_doubled_plus_constant(
    dag: &SelectionDAG,
    op: SDValue,
) -> bool {
    let doubles = |v: SDValue| {
        dag.opcode(v) == ISD::Shl
            && dag.constant(dag.operand(v, 1)) == Some(1)
            && dag.value_type(v) == EVT::I8
            && dag.users(v).count() == 1
    };
    // The shift already promoted: `trunc (shl i32 x, 1)`.
    let widened = |v: SDValue| {
        dag.opcode(v) == ISD::Truncate && {
            let wide = dag.operand(v, 0);
            dag.opcode(wide) == ISD::Shl
                && dag.constant(dag.operand(wide, 1)) == Some(1)
                && dag.value_type(wide) == EVT::I32
        }
    };
    let doubled = |v: SDValue| doubles(v) || widened(v);
    match dag.opcode(op) {
        ISD::Add => {
            let (n0, n1) = (dag.operand(op, 0), dag.operand(op, 1));
            (doubled(n0) && dag.constant(n1).is_some()) || (doubled(n1) && dag.constant(n0).is_some())
        }
        ISD::Shl => {
            if !doubles(op) {
                return false;
            }
            let mut users = dag.users(op);
            let (Some(user), None) = (users.next(), users.next()) else { return false };
            let user = SDValue { node: user, res: 0 };
            dag.opcode(user) == ISD::Add
                && dag.value_type(user) == EVT::I8
                && (0..2).any(|i| dag.constant(dag.operand(user, i)).is_some())
        }
        _ => false,
    }
}

/// `isTypeDesirableForOp` (undesirable) and `IsDesirableToPromoteOp`: an `i16`
/// operation, or an `i8` multiply by a constant, is done in `i32` unless an
/// operand is a load the operation could fold.
///
/// DEVIATE SD441: not at m16. The pin promotes there too; in real mode each
/// promoted op carries a `66h` prefix (a `lea` of it `67h` as well), which
/// grows every `i16` op and breaks the m16 -Os rule. Exit: promotion priced
/// against those prefix bytes and clocks. Until then `i16_mul_chains` builds
/// the multiply's chain at `i16`.
fn is_desirable_to_promote_op(
    dag: &SelectionDAG,
    tli: &TargetLowering,
    op: SDValue,
) -> Option<EVT> {
    let vt = dag.value_type(op);
    let opcode = dag.opcode(op);
    if !promotes_i16(tli) || !tli.types.is_type_legal(vt) {
        return None;
    }
    if vt == EVT::I8 && tli.types.is_type_legal(EVT::I64) && is_i8_doubled_plus_constant(dag, op) {
        return Some(EVT::I32);
    }
    let is8_mul_by_constant = vt == EVT::I8 && opcode == ISD::Mul && dag.constant(dag.operand(op, 1)).is_some();
    let undesirable = match vt {
        EVT::I8 => matches!(opcode, ISD::Mul | ISD::Shl),
        EVT::I16 => matches!(
            opcode,
            ISD::SignExtend
                | ISD::ZeroExtend
                | ISD::AnyExtend
                | ISD::Mul
                | ISD::Shl
                | ISD::Sra
                | ISD::Srl
                | ISD::Sub
                | ISD::Add
                | ISD::And
                | ISD::Or
                | ISD::Xor
        ),
        _ => false,
    };
    if !undesirable || (vt != EVT::I16 && !is8_mul_by_constant) {
        return None;
    }
    // `X86::mayFoldLoad`: a single-use plain load.
    let may_fold_load = |v: SDValue| {
        dag.opcode(v) == ISD::Load
            && dag.users(v).count() == 1
            && matches!(dag.node(v).data, NodeData::Mem(info) if info.ext.is_none())
    };
    // `IsFoldableRMW`: the only user is a store to the load's address.
    let foldable_rmw = |load: SDValue| {
        let mut users = dag.users(op);
        let (Some(user), None) = (users.next(), users.next()) else { return false };
        let user = SDValue { node: user, res: 0 };
        dag.opcode(user) == ISD::Store && dag.operand(user, 2) == dag.operand(load, 1)
    };
    let (n0, n1) =
        (dag.operand(op, 0), if dag.node(op).ops.len() > 1 { dag.operand(op, 1) } else { dag.operand(op, 0) });
    match opcode {
        ISD::SignExtend | ISD::ZeroExtend | ISD::AnyExtend => {}
        ISD::Shl | ISD::Sra | ISD::Srl => {
            if may_fold_load(n0) && foldable_rmw(n0) {
                return None;
            }
        }
        ISD::Add | ISD::And | ISD::Or | ISD::Xor | ISD::Mul | ISD::Sub => {
            let commute = opcode != ISD::Sub;
            let is_const = |v: SDValue| dag.constant(v).is_some();
            if may_fold_load(n1) && (!commute || !is_const(n0) || (opcode != ISD::Mul && foldable_rmw(n1))) {
                return None;
            }
            if may_fold_load(n0) && ((commute && !is_const(n1)) || (opcode != ISD::Mul && foldable_rmw(n0))) {
                return None;
            }
        }
        _ => return None,
    }
    Some(EVT::I32)
}

impl Hooks for X86Lowering<'_> {
    fn is_truncate_free(
        &self,
        from: EVT,
        to: EVT,
    ) -> bool {
        CombineHooks::is_truncate_free(self, from, to)
    }

    fn calls_by_native_convention(&self) -> bool {
        true
    }

    fn lower_operation(
        &mut self,
        dag: &mut SelectionDAG,
        node: SDValue,
    ) -> Option<SDValue> {
        match dag.opcode(node) {
            ISD::SetCC if dag.value_type(node).is_vector() => lower_vector_setcc(dag, node),
            ISD::SetCC => lower_setcc(dag, node, self.min_size, self.status_word_tests),
            ISD::StrictFSetCC | ISD::StrictFSetCCS => lower_strict_fsetcc(dag, node),
            ISD::Select => lower_select(dag, node, self.cmov, self.min_size, self.status_word_tests),
            ISD::BrCond => lower_brcond(dag, node, self.min_size, self.status_word_tests),
            ISD::UAddO | ISD::USubO | ISD::SAddO | ISD::SSubO | ISD::UMulO | ISD::SMulO => Some(lower_xalu(dag, node)),
            ISD::UAddOCarry | ISD::USubOCarry | ISD::SAddOCarry | ISD::SSubOCarry => {
                Some(lower_addsub_carry(dag, node))
            }
            ISD::SetCCCarry => Some(lower_setcc_carry(dag, node)),
            ISD::GlobalAddress => lower_global_address(dag, node),
            ISD::VAStart => lower_vastart(dag, node),
            ISD::FpToSInt | ISD::FpToUInt => lower_fp_to_int(dag, node, self.sse2),
            ISD::LRint | ISD::LLRint => lower_lrint(dag, node, self.sse2),
            ISD::FLdexp => Some(lower_fldexp(dag, node)),
            ISD::SIntToFp | ISD::UIntToFp => lower_int_to_fp(dag, node, self.sse2),
            ISD::StrictSIntToFp => lower_strict_sint_to_fp(dag, node, self.sse2),
            ISD::StrictFpToSInt => lower_strict_fp_to_sint(dag, node, self.sse2),
            ISD::StrictUIntToFp => lower_strict_uint_to_fp(dag, node),
            ISD::StrictFpToUInt => lower_strict_fp_to_uint(dag, node),
            ISD::ConstantPool => lower_constant_pool(dag, node),
            ISD::JumpTable => lower_jump_table(dag, node),
            ISD::ShlParts | ISD::SraParts | ISD::SrlParts => Some(lower_shift_parts(dag, node)),
            ISD::Abs => Some(lower_abs(dag, node)),
            ISD::Shl | ISD::Srl | ISD::Sra if dag.value_type(node).is_vector() => {
                super::x86_vshift::lower_vector_shift(dag, node)
            }
            ISD::BuildVector => lower_build_vector_splat(dag, node),
            ISD::VectorShuffle => super::x86_shuffle::lower_vector_shuffle(dag, node),
            ISD::Mul if dag.value_type(node) == EVT::Simple(MVT::V4I32) => Some(lower_mul_v4i32(dag, node)),
            ISD::Mul if dag.value_type(node) == EVT::Simple(MVT::V16I8) => Some(lower_mul_v16i8(dag, node)),
            ISD::Mul if dag.value_type(node) == EVT::Simple(MVT::V2I64) => Some(lower_mul_v2i64(dag, node)),
            ISD::MulHU | ISD::MulHS if dag.value_type(node) == EVT::Simple(MVT::V4I32) => {
                Some(lower_mulh_v4i32(dag, node))
            }
            ISD::MulHU | ISD::MulHS if dag.value_type(node) == EVT::Simple(MVT::V16I8) => {
                Some(lower_mulh_v16i8(dag, node))
            }
            ISD::VecReduceAdd
            | ISD::VecReduceAnd
            | ISD::VecReduceOr
            | ISD::VecReduceXor
            | ISD::VecReduceUMax
            | ISD::VecReduceUMin
            | ISD::VecReduceSMax
            | ISD::VecReduceSMin => lower_shuffle_reduction(dag, node),
            ISD::AtomicLoadAdd | ISD::AtomicLoadSub | ISD::AtomicLoadAnd | ISD::AtomicLoadOr | ISD::AtomicLoadXor => {
                lower_atomic_arith(dag, node)
            }
            ISD::AtomicCmpSwapWithSuccess => lower_cmp_swap(dag, node),
            ISD::AtomicFence => Some(lower_atomic_fence(dag, node, self.locked_stack_op)),
            ISD::SSubSat => Some(lower_ssubsat(dag, node)),
            ISD::FShl | ISD::FShr => lower_funnel_shift(dag, node),
            ISD::FNeg | ISD::FAbs => lower_fabs_or_fneg(dag, node),
            ISD::InsertVectorElt => lower_insert_vector_elt(dag, node),
            ISD::ExtractElement => lower_extract_vector_elt(dag, node),
            ISD::ScalarToVector => lower_scalar_to_vector(dag, node),
            ISD::ZeroExtend | ISD::SignExtend if dag.value_type(node).is_vector() => lower_vector_extend(dag, node),
            ISD::Truncate if dag.value_type(node).is_vector() => lower_vector_truncate(dag, node),
            ISD::FCopySign => lower_fcopysign(dag, node),
            ISD::DynamicStackAlloc => lower_dynamic_stackalloc(dag, node),
            ISD::StackSave => {
                let (chain, vt) = (dag.operand(node, 0), dag.value_type(node));
                Some(dag.get_copy_from_phys_reg_plain(chain, stack_register(vt), vt))
            }
            ISD::StackRestore => {
                let (chain, saved) = (dag.operand(node, 0), dag.operand(node, 1));
                let sp = dag.get_phys_register(dag.value_type(saved), stack_register(dag.value_type(saved)));
                Some(dag.get_node(ISD::CopyToReg, EVT::OTHER, &[chain, sp, saved]))
            }
            // `LowerFP_EXTEND`: the Custom arm exists for `f16`; a scalar
            // `f32` to `f64` is returned as is and selected by pattern.
            // DEVIATE SD107. `lowerFaddFsub`: the node itself unless an operand
            // pair is a horizontal add (SSE3 `haddps`), which the target does
            // not describe; so the scalar op is selected by pattern.
            ISD::FAdd | ISD::FSub => Some(node),
            ISD::FpExtend if dag.value_type(dag.operand(node, 0)) == EVT::Simple(MVT::F32) => Some(node),
            ISD::CtLz | ISD::CtLzZeroPoison => Some(lower_ctlz(dag, node, self.zext_free)),
            ISD::CtTz => Some(lower_cttz(dag, node, self.zext_free)),
            ISD::Parity => Some(lower_parity(dag, node)),
            ISD::CtPop => lower_ctpop(dag, node),
            _ => None,
        }
    }
}

pub(super) fn cond_code(
    dag: &mut SelectionDAG,
    code: u128,
) -> SDValue {
    dag.get_constant_with(code, EVT::I8, true, false)
}

fn cond_of(
    dag: &SelectionDAG,
    setcc: SDValue,
) -> CondCode {
    match dag.node(setcc).data {
        llrm_codegen::backend::selectiondag::dag::NodeData::CondCode(cc) => cc,
        other => unreachable!("a condition code operand, not {other:?}"),
    }
}

/// `TranslateX86CC` for integers: the code, and a right-hand side that may
/// have been replaced (`x > -1` is `NS` on `x`).
fn translate_cc(
    dag: &mut SelectionDAG,
    cc: CondCode,
    rhs: &mut SDValue,
) -> u128 {
    if let Some(bits) = dag.constant(*rhs) {
        let vt = dag.value_type(*rhs);
        let all_ones = bits == llrm_codegen::backend::selectiondag::fold::mask(vt.size_in_bits());
        match cc {
            CondCode::SetGt if all_ones => {
                *rhs = dag.get_constant(0, vt);
                return cond::NS;
            }
            CondCode::SetLt if bits == 0 => return cond::S,
            // The pin gets this from `x <= C` -> `x < C + 1` ([L5358][pin]);
            // x86's
            // `canonicalize_ge_le` is off (DEVIATE in `dag_combiner`), so this
            // is that rewrite's sign-test case. Exit: that hook on.
            //
            // [pin]:
            // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/TargetLowering.cpp#L5358
            CondCode::SetLe if all_ones => {
                *rhs = dag.get_constant(0, vt);
                return cond::S;
            }
            CondCode::SetGe if bits == 0 => return cond::NS,
            CondCode::SetLt if bits == 1 => {
                *rhs = dag.get_constant(0, vt);
                return cond::LE;
            }
            _ => {}
        }
    }
    match cc {
        CondCode::SetEq => cond::E,
        CondCode::SetGt => cond::G,
        CondCode::SetGe => cond::GE,
        CondCode::SetLt => cond::L,
        CondCode::SetLe => cond::LE,
        CondCode::SetNe => cond::NE,
        CondCode::SetULt => cond::B,
        CondCode::SetUGt => cond::A,
        CondCode::SetULe => cond::BE,
        CondCode::SetUGe => cond::AE,
        other => unreachable!("invalid integer condition {other:?}"),
    }
}

/// `isNON_EXTLoad`.
fn is_non_ext_load(
    dag: &SelectionDAG,
    value: SDValue,
) -> bool {
    dag.opcode(value) == ISD::Load
        && matches!(
            dag.node(value).data,
            llrm_codegen::backend::selectiondag::dag::NodeData::Mem(info) if info.ext.is_none()
        )
}

/// `TranslateX86CC` for floats: the code and the operands, swapped where the
/// flags want the other order. `None` for `oeq` and `une`, which the
/// legalizer has already expanded to two compares.
fn translate_fp_cc(
    dag: &SelectionDAG,
    mut cc: CondCode,
    lhs: &mut SDValue,
    rhs: &mut SDValue,
) -> Option<u128> {
    if is_non_ext_load(dag, *lhs) && !is_non_ext_load(dag, *rhs) {
        cc = cc.swapped_operands();
        std::mem::swap(lhs, rhs);
    }
    if matches!(
        cc,
        CondCode::SetOLt | CondCode::SetOLe | CondCode::SetUGt | CondCode::SetUGe
    ) {
        std::mem::swap(lhs, rhs);
    }
    // ZF PF CF: greater 0 0 0, less 0 0 1, equal 1 0 0, unordered 1 1 1.
    Some(match cc {
        CondCode::SetUEq | CondCode::SetEq => cond::E,
        CondCode::SetOLt | CondCode::SetOGt | CondCode::SetGt => cond::A,
        CondCode::SetOLe | CondCode::SetOGe | CondCode::SetGe => cond::AE,
        CondCode::SetUGt | CondCode::SetULt | CondCode::SetLt => cond::B,
        CondCode::SetUGe | CondCode::SetULe | CondCode::SetLe => cond::BE,
        CondCode::SetONe | CondCode::SetNe => cond::NE,
        CondCode::SetUo => cond::P,
        CondCode::SetO => cond::NP,
        _ => return None,
    })
}

/// A float compare's flags and condition code (`LowerSETCC`, floating point).
fn float_flags(
    dag: &mut SelectionDAG,
    setcc: SDValue,
    status: bool,
) -> Option<(SDValue, SDValue)> {
    let status = status && status_word_pays(dag, setcc);
    let (mut lhs, mut rhs) = (dag.operand(setcc, 0), dag.operand(setcc, 1));
    let cc = cond_of(dag, dag.operand(setcc, 2));
    if status && matches!(cc, CondCode::SetOEq | CondCode::SetUNe) {
        // gcc: `and ah, 0x45; cmp ah, 0x40` is `==` and not unordered, one flag
        // instead of two.
        let word = dag.get_node(super::x86isd::LLRM_FSTATUS, EVT::I32, &[lhs, rhs]);
        let (mask, value) = (dag.get_constant(0x45, EVT::I8), dag.get_constant(0x40, EVT::I8));
        let flags = dag.get_node(super::x86isd::LLRM_STATUS_TEST, EVT::I32, &[word, mask, value]);
        let code = if cc == CondCode::SetOEq { cond::E } else { cond::NE };
        return Some((flags, cond_code(dag, code)));
    }
    let code = translate_fp_cc(dag, cc, &mut lhs, &mut rhs)?;
    Some(fp_flags(dag, lhs, rhs, code, status))
}

/// Whether the compare `setcc` is read by two or more conditions of its operand
/// pair. One reader costs a copy and a wide `test` where `sahf` costs a byte; a
/// shared pair needs the word, since a flag-clobbering instruction between
/// readers kills what `sahf` set (gcc picks the strategy per compare from
/// `ix86_fp_comparison_cost`).
fn status_word_pays(
    dag: &SelectionDAG,
    setcc: SDValue,
) -> bool {
    // `==` and `!=` are one mask and one compare of the word (two `setcc` and a
    // join otherwise).
    if matches!(
        cond_of(dag, dag.operand(setcc, 2)),
        CondCode::SetOEq | CondCode::SetUNe
    ) {
        return true;
    }
    let (lhs, rhs) = (dag.operand(setcc, 0), dag.operand(setcc, 1));
    let readers: usize = dag
        .users(lhs)
        .filter(|&user| dag.opcode(SDValue { node: user, res: 0 }) == ISD::SetCC)
        .filter(|&user| {
            let user = SDValue { node: user, res: 0 };
            let pair = (dag.operand(user, 0), dag.operand(user, 1));
            pair == (lhs, rhs) || pair == (rhs, lhs)
        })
        .map(|user| dag.users(SDValue { node: user, res: 0 }).count().max(1))
        .sum();
    readers >= 2
}

/// The flags of `lhs` against `rhs` for the `sahf` condition `code` and the
/// code that reads them: `FCMP` and `code`; with `status`, the compare's status
/// word tested for that condition (DEVIATE X87-STATUS, owner x86-m32, exit
/// 2027-03-13; measured #9921 2026-11-14: sfm16_float_cmp m32 O1-O3 -23.8% clk,
/// -55 B; re-measure by 2027-01-14, gated by `Profile::tests_status_word`: the
/// pin keeps `sahf`; gcc's `ix86_expand_fp_compare`, the `IX86_FPCMP_ARITH`
/// strategy). Measured 2026-12-01 by ablation (stamp 96da9de292 plus a switch
/// that makes `tests_status_word` false): vsgcc m32, 13 of 121 programs differ
/// at each of O1, O2 and O3, and without the deviation their clocks are +7.8%
/// (geomean; sfm16_float_cmp +78%, the least x_jpeg_single +0.5%, every program
/// slower) for 138 to 168 B less code. QuickrBasic m32 whole bytes without it:
/// -248 B O1, -616 B O2, -632 B O3 (gfx.c -384 B at O2), Os none. O1-O3 are
/// judged by the 486 clock model; instrs:u does not see this class. Renewed
/// 2026-12-16 with X87-FCMP-AH, the same switch (`statustest.rs`): exit
/// 2027-03-13, re-measure by 2027-01-14, owner x86-m32. tests/run/c m32, off
/// minus on: 7 cells -132 B at -O1 and -O2, on costs +47 executed instructions
/// and gains at most 170 clk. The word
/// is one value for every reader of the pair; each reader tests it where it
/// needs the flags, so no `setcc` byte is held across an instruction that kills
/// them.
fn fp_flags(
    dag: &mut SelectionDAG,
    lhs: SDValue,
    rhs: SDValue,
    code: u128,
    status: bool,
) -> (SDValue, SDValue) {
    // `sahf` copies C0 (bit 0 of `ah`) to CF, C2 (bit 2) to PF and C3 (bit 6)
    // to ZF.
    let test = match code {
        cond::A => Some((0x41, cond::E)),
        cond::AE => Some((0x01, cond::E)),
        cond::B => Some((0x01, cond::NE)),
        cond::BE => Some((0x41, cond::NE)),
        cond::E => Some((0x40, cond::NE)),
        cond::NE => Some((0x40, cond::E)),
        cond::P => Some((0x04, cond::NE)),
        cond::NP => Some((0x04, cond::E)),
        _ => None,
    };
    let Some((mask, code)) = test.filter(|_| status) else {
        let flags = dag.get_node(x86isd::FCMP, EVT::I32, &[lhs, rhs]);
        return (flags, cond_code(dag, code));
    };
    let word = dag.get_node(super::x86isd::LLRM_FSTATUS, EVT::I32, &[lhs, rhs]);
    let (mask, zero) = (dag.get_constant(mask, EVT::I8), dag.get_constant(0, EVT::I8));
    let flags = dag.get_node(super::x86isd::LLRM_STATUS_TEST, EVT::I32, &[word, mask, zero]);
    (flags, cond_code(dag, code))
}

/// `hasNonFlagsUse`: whether `op` has a reader other than a branch, a compare
/// or a select condition (looking past a truncate nothing else reads).
fn has_non_flags_use(
    dag: &SelectionDAG,
    op: SDValue,
) -> bool {
    dag.users(op).any(|user| {
        let mut user = SDValue { node: user, res: 0 };
        let mut through = op;
        if dag.opcode(user) == ISD::Truncate {
            let mut readers = dag.users(user);
            if let (Some(only), None) = (readers.next(), readers.next()) {
                through = user;
                user = SDValue { node: only, res: 0 };
            }
        }
        let condition = dag.opcode(user) == ISD::Select && dag.operand(user, 0) == through;
        !matches!(dag.opcode(user), ISD::BrCond | ISD::SetCC) && !condition
    })
}

/// `isProfitableToUseFlagOp`: every reader of `op` is a register copy, a
/// compare or a store.
fn is_profitable_to_use_flag_op(
    dag: &SelectionDAG,
    op: SDValue,
) -> bool {
    dag.users(op)
        .all(|user| matches!(
            dag.opcode(SDValue { node: user, res: 0 }),
            ISD::CopyToReg | ISD::SetCC | ISD::Store
        ))
}

/// `EmitTest`: the flags of `op` against zero. An arithmetic result that only
/// feeds registers, stores and compares is made by the flag-setting x86 form
/// and the compare reads its flags, when the condition needs neither the carry
/// nor the overflow flag (a `test` clears them).
fn emit_test(
    dag: &mut SelectionDAG,
    op: SDValue,
    code: u128,
) -> SDValue {
    let vt = dag.value_type(op);
    let zero = dag.get_constant(0, vt);
    let test = |dag: &mut SelectionDAG| dag.get_node(x86isd::CMP, EVT::I32, &[op, zero]);
    let need_carry = matches!(code, cond::A | cond::AE | cond::B | cond::BE);
    let wraps = !matches!(dag.opcode(op), ISD::Add | ISD::Sub | ISD::Mul | ISD::Shl)
        || dag.node(op).flags.0 & SDNodeFlags::NO_SIGNED_WRAP.0 == 0;
    let need_overflow = matches!(
        code,
        cond::G | cond::GE | cond::L | cond::LE | cond::O | cond::NO
    ) && wraps;
    if op.res != 0 || need_carry || need_overflow {
        return test(dag);
    }
    let opcode = match dag.opcode(op) {
        ISD::And if !has_non_flags_use(dag, op) => return test(dag),
        ISD::And => x86isd::AND,
        ISD::Add => x86isd::ADD,
        ISD::Sub => x86isd::SUB,
        ISD::Or => x86isd::OR,
        ISD::Xor => x86isd::XOR,
        x86isd::ADD | x86isd::SUB | x86isd::OR | x86isd::XOR | x86isd::AND => {
            return SDValue { node: op.node, res: 1 };
        }
        // `USUBO`/`SSUBO` will become an `X86ISD::SUB`, and its flags are the
        // compare's.
        ISD::USubO | ISD::SSubO => {
            let (lhs, rhs) = (dag.operand(op, 0), dag.operand(op, 1));
            let sub = dag.get_node_multi(x86isd::SUB, &[vt, EVT::I32], &[lhs, rhs]);
            return SDValue { node: sub.node, res: 1 };
        }
        _ => return test(dag),
    };
    if !is_profitable_to_use_flag_op(dag, op) {
        return test(dag);
    }
    let (lhs, rhs) = (dag.operand(op, 0), dag.operand(op, 1));
    let new = dag.get_node_multi(opcode, &[vt, EVT::I32], &[lhs, rhs]);
    dag.replace_all_uses_with(op, SDValue { node: new.node, res: 0 });
    SDValue { node: new.node, res: 1 }
}

/// `EmitCmp`: the flags of `op0 - op1`.
fn emit_cmp(
    dag: &mut SelectionDAG,
    op0: SDValue,
    op1: SDValue,
    code: u128,
) -> SDValue {
    if dag.is_null_constant(op1) {
        // a runtime routine's answer in the flags: they are already set
        if dag.opcode(op0) == super::x86isd::LLRM_CALL_FLAGS {
            return dag.operand(op0, 0);
        }
        return emit_test(dag, op0, code);
    }
    let vt = dag.value_type(op0);
    let sub = dag.get_node_multi(x86isd::SUB, &[vt, EVT::I32], &[op0, op1]);
    SDValue { node: sub.node, res: 1 }
}

/// `getBT`: `bt src, bit` as flags; the source is any-extended to a dword
/// (there is no byte `bt`, the word form is longer) and the bit number follows
/// its width.
fn get_bt(
    dag: &mut SelectionDAG,
    mut src: SDValue,
    bit: SDValue,
) -> SDValue {
    if dag.value_type(src).size_in_bits() < 32 {
        src = dag.get_node(ISD::AnyExtend, EVT::I32, &[src]);
    }
    let vt = dag.value_type(src);
    let bit = match dag.value_type(bit).size_in_bits().cmp(&vt.size_in_bits()) {
        std::cmp::Ordering::Equal => bit,
        std::cmp::Ordering::Less => dag.get_node(ISD::AnyExtend, vt, &[bit]),
        std::cmp::Ordering::Greater => dag.get_node(ISD::Truncate, vt, &[bit]),
    };
    dag.get_node(x86isd::BT, EVT::I32, &[src, bit])
}

/// `LowerAndToBT`: `(x & (1 << n)) == 0` and `((x >> n) & 1) != 0` test bit `n`
/// of `x`; the carry flag is the bit, so `!= 0` is `B` and `== 0` is `AE`.
/// `(x & 2^k)` is the bit `k` when the immediate does not fit a `test` (32
/// bits; a byte at minsize). (The reassociated three-way `and` is not taken,
/// SD200.)
pub(super) fn lower_and_to_bt(
    dag: &mut SelectionDAG,
    and: SDValue,
    cc: CondCode,
    min_size: bool,
) -> Option<(SDValue, u128)> {
    let (a, b) = (dag.operand(and, 0), dag.operand(and, 1));
    let is_bit_shift =
        |dag: &SelectionDAG, v: SDValue| dag.opcode(v) == ISD::Shl && dag.constant(dag.operand(v, 0)) == Some(1);
    let (mut src, bit) = if is_bit_shift(dag, b) {
        (a, dag.operand(b, 1))
    } else if is_bit_shift(dag, a) {
        (b, dag.operand(a, 1))
    } else if dag.constant(b) == Some(1) && dag.opcode(a) == ISD::Srl {
        (dag.operand(a, 0), dag.operand(a, 1))
    } else if dag.constant(a) == Some(1) && dag.opcode(b) == ISD::Srl {
        (dag.operand(b, 0), dag.operand(b, 1))
    } else if let Some(imm) = dag.constant(b).filter(|imm| imm.is_power_of_two()) {
        // `(Src & ConstPow2)`: BT when the immediate cannot be a TEST's.
        let bit_no = imm.trailing_zeros();
        if bit_no < if min_size { 8 } else { 32 } {
            return None;
        }
        let vt = dag.value_type(a);
        (a, dag.get_constant(u128::from(bit_no), vt))
    } else {
        return None;
    };
    let mut cc = cc;
    // A bit flip folds into the condition.
    let ones = llrm_codegen::backend::selectiondag::fold::mask(dag.value_type(src).size_in_bits());
    if dag.opcode(src) == ISD::Xor && dag.constant(dag.operand(src, 1)) == Some(ones) {
        src = dag.operand(src, 0);
        cc = if cc == CondCode::SetEq { CondCode::SetNe } else { CondCode::SetEq };
    }
    let flags = get_bt(dag, src, bit);
    Some((flags, if cc == CondCode::SetEq { cond::AE } else { cond::B }))
}

/// The unsigned order of a runtime routine's flags answer that a signed compare
/// of it with zero asks: `x > 0`, `x >= 0`, `x < 0` and `x <= 0`,
/// whichever bound (0, -1 or 1) the combiner left them with. The zero it
/// compares with is the second value.
fn flags_order(
    dag: &mut SelectionDAG,
    op0: SDValue,
    op1: SDValue,
    cc: CondCode,
) -> Option<(CondCode, SDValue)> {
    if dag.opcode(op0) != super::x86isd::LLRM_CALL_FLAGS {
        return None;
    }
    let vt = dag.value_type(op1);
    let bits = dag.constant(op1)?;
    let all_ones = bits == llrm_codegen::backend::selectiondag::fold::mask(vt.size_in_bits());
    let order = match (cc, bits, all_ones) {
        (CondCode::SetGt, 0, _) | (CondCode::SetGe, 1, _) => CondCode::SetUGt,
        (CondCode::SetGe, 0, _) | (CondCode::SetGt, _, true) => CondCode::SetUGe,
        (CondCode::SetLt, 0, _) | (CondCode::SetLe, _, true) => CondCode::SetULt,
        (CondCode::SetLe, 0, _) | (CondCode::SetLt, 1, _) => CondCode::SetULe,
        _ => return None,
    };
    Some((order, dag.get_constant(0, vt)))
}

/// `emitFlagsForSetcc`: the flags and the condition-code constant.
fn emit_flags_for_setcc(
    dag: &mut SelectionDAG,
    op0: SDValue,
    op1: SDValue,
    cc: CondCode,
    min_size: bool,
) -> (SDValue, SDValue) {
    if matches!(cc, CondCode::SetEq | CondCode::SetNe)
        && (dag.is_null_constant(op1) || dag.constant(op1) == Some(1))
        && dag.opcode(op0) == x86isd::SETCC
    {
        // A test of a `setcc` is the `setcc`'s own flags, inverted if needed.
        let invert = (cc == CondCode::SetNe) ^ dag.is_null_constant(op1);
        let code = dag.constant(dag.operand(op0, 0)).expect("a SETCC reads a condition code");
        let code = if invert { code ^ 1 } else { code };
        return (dag.operand(op0, 1), cond_code(dag, code));
    }
    if matches!(cc, CondCode::SetEq | CondCode::SetNe)
        && dag.opcode(op0) == ISD::And
        && dag.users(op0).count() == 1
        && dag.is_null_constant(op1)
    {
        if let Some((flags, code)) = lower_and_to_bt(dag, op0, cc, min_size) {
            return (flags, cond_code(dag, code));
        }
    }
    // The carry of the add stands for the compare: `(seteq (add x, -1), -1)`
    // is `x == 0`, which `x + -1` carries out of unless it is 0 (`dec; cmp -1`
    // was two instructions, `add -1; jb` is one).
    if matches!(cc, CondCode::SetEq | CondCode::SetNe)
        && dag.constant(op1)
            == Some(llrm_codegen::backend::selectiondag::fold::mask(dag.value_type(op1).size_in_bits()))
        && dag.opcode(op0) == ISD::Add
        && dag.operand(op0, 1) == op1
        && is_profitable_to_use_flag_op(dag, op0)
    {
        let vt = dag.value_type(op0);
        let x = dag.operand(op0, 0);
        let new = dag.get_node_multi(x86isd::ADD, &[vt, EVT::I32], &[x, op1]);
        dag.replace_all_uses_with(op0, SDValue { node: new.node, res: 0 });
        let code = if cc == CondCode::SetEq { cond::AE } else { cond::B };
        return (SDValue { node: new.node, res: 1 }, cond_code(dag, code));
    }
    // A runtime routine's flags are a REPE CMPSB's, which BC reads with JA and
    // JB: a string orders as unsigned bytes. The IR compares the
    // answer's sign with 0 (signed: an unsigned `< 0` would fold to false), and
    // the combiner may have moved the bound to -1 or 1.
    let (cc, op1) = match flags_order(dag, op0, op1, cc) {
        Some((cc, zero)) => (cc, zero),
        None => (cc, op1),
    };
    let mut rhs = op1;
    let code = translate_cc(dag, cc, &mut rhs);
    let flags = emit_cmp(dag, op0, rhs, code);
    (flags, cond_code(dag, code))
}

/// `X86TargetLowering::lowerAtomicArith`. A sum whose old value is read stays
/// an `ATOMIC_LOAD_ADD` (`lock xadd`) and a difference is a sum of the
/// negation; one nothing reads is the `lock`ed instruction on the cell
/// (`lowerAtomicArithWithLOCK`: `lock add`, `sub`, `and`, `or`, `xor`). Another
/// operation whose old value is read is not here: `shouldExpandAtomicRMWInIR`
/// makes it a compare-exchange loop. DEVIATE ATOMIC-IDEMPOTENT: the pin's
/// `emitLockedStackOp` for `or p, 0` is not translated, so it is the `lock or
/// [p], 0`.
fn lower_atomic_arith(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let NodeData::Mem(info) = dag.node(node).data else { return None };
    let op = dag.opcode(node);
    let (chain, ptr, rhs) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    if dag.has_users(SDValue { node: node.node, res: 0 }) {
        return match op {
            ISD::AtomicLoadSub => {
                let negated = dag.get_negative(rhs, dag.value_type(node));
                Some(dag.get_atomic_rmw(ISD::AtomicLoadAdd, chain, ptr, negated, info))
            }
            ISD::AtomicLoadAdd => Some(node),
            _ => None,
        };
    }
    let locked = match op {
        ISD::AtomicLoadAdd => x86isd::LADD,
        ISD::AtomicLoadSub => x86isd::LSUB,
        ISD::AtomicLoadAnd => x86isd::LAND,
        ISD::AtomicLoadOr => x86isd::LOR,
        _ => x86isd::LXOR,
    };
    Some(dag.get_mem_intrinsic_node(locked, &[EVT::I32, EVT::OTHER], &[chain, ptr, rhs], info))
}

/// `LowerATOMIC_FENCE`: only a system-scope seq_cst fence needs an
/// instruction. The pin's `MFENCE` needs SSE2 and a 32-bit target
/// (`avoidMFence` is `is64Bit`), which no llrm x86 target is, so it is
/// `emitLockedStackOp`'s `lock or dword [sp + disp], 0`, `disp` -64 under a
/// red zone.
pub(crate) fn lower_atomic_fence(
    dag: &mut SelectionDAG,
    node: SDValue,
    op: LockedStackOp,
) -> SDValue {
    const SEQ_CST: u128 = 7;
    let chain = dag.operand(node, 0);
    let ordering = dag.operand(node, 1);
    let system = dag.operand(node, 2);
    let constant = |dag: &SelectionDAG, value: SDValue| match dag.node(value).data {
        NodeData::Const { bits, .. } => bits,
        _ => unreachable!("an ATOMIC_FENCE's ordering and scope are constants"),
    };
    if constant(dag, ordering) != SEQ_CST || constant(dag, system) == 0 {
        return dag.get_membarrier(chain);
    }
    let pointer = if op.stack_pointer == llrm_lir::registers::RegId::RSP { EVT::I64 } else { EVT::I32 };
    let base = dag.get_phys_register(pointer, op.stack_pointer);
    let scale = dag.get_constant_with(1, EVT::I8, true, false);
    let index = dag.get_register(pointer, 0);
    let disp = dag.get_constant_with(if op.red_zone { (-64i32) as u32 as u128 } else { 0 }, EVT::I32, true, false);
    let segment = dag.get_register(EVT::I16, 0);
    let zero = dag.get_constant_with(0, EVT::I32, true, false);
    let locked = dag.intern(
        ISD::Machine(u32::from(op.opcode)),
        &[EVT::I32, EVT::OTHER],
        &[base, scale, index, disp, segment, zero, chain],
        SDNodeFlags::default(),
        NodeData::None,
    );
    SDValue { node: locked.node, res: 1 }
}

/// `LowerCMP_SWAP`: the expected value into the accumulator, the `lock cmpxchg`
/// on the cell, the accumulator read back as the old value and `COND_E` of the
/// flags as the success.
fn lower_cmp_swap(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    use llrm_codegen::backend::selectiondag::dagisel_adapter::EFLAGS_ID;
    use llrm_lir::registers::RegId;
    let NodeData::Mem(info) = dag.node(node).data else { return None };
    let vt = dag.value_type(node);
    let (accumulator, size) = match vt {
        EVT::Simple(MVT::I8) => (RegId::AL, 1),
        EVT::Simple(MVT::I16) => (RegId::AX, 2),
        EVT::Simple(MVT::I32) => (RegId::EAX, 4),
        EVT::Simple(MVT::I64) => (RegId::RAX, 8),
        _ => return None,
    };
    let flag_vt = dag.node(node).values[1];
    let (chain, ptr, expected, new) =
        (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2), dag.operand(node, 3));
    let put = dag.get_copy_to_phys_reg(chain, accumulator, expected, None);
    let size = dag.get_constant_with(size, EVT::I8, true, false);
    let swap = dag.get_mem_intrinsic_node(
        x86isd::LCMPXCHG_DAG,
        &[EVT::OTHER, EVT::GLUE],
        &[SDValue { node: put.node, res: 0 }, ptr, new, size, SDValue { node: put.node, res: 1 }],
        info,
    );
    let old = dag.get_copy_from_phys_reg(
        SDValue { node: swap.node, res: 0 },
        accumulator,
        vt,
        SDValue { node: swap.node, res: 1 },
    );
    let eflags = dag.get_copy_from_phys_reg(
        SDValue { node: old.node, res: 1 },
        EFLAGS_ID,
        EVT::I32,
        SDValue { node: old.node, res: 2 },
    );
    let code = cond_code(dag, cond::E);
    let set = dag.get_node(x86isd::SETCC, EVT::I8, &[code, SDValue { node: eflags.node, res: 0 }]);
    let success = if flag_vt == EVT::I8 { set } else { dag.get_node(ISD::Truncate, flag_vt, &[set]) };
    Some(dag.get_node_multi(
        ISD::MergeValues,
        &[vt, flag_vt, EVT::OTHER],
        &[SDValue { node: old.node, res: 0 }, success, SDValue { node: eflags.node, res: 1 }],
    ))
}

/// `LowerSETCC`, integers.
fn lower_setcc(
    dag: &mut SelectionDAG,
    node: SDValue,
    min_size: bool,
    status: bool,
) -> Option<SDValue> {
    let (op0, mut op1) = (dag.operand(node, 0), dag.operand(node, 1));
    if dag.value_type(op0).is_floating_point() {
        let (flags, code) = float_flags(dag, node, status)?;
        return Some(dag.get_node(x86isd::SETCC, EVT::I8, &[code, flags]));
    }
    if !dag.value_type(op0).is_integer() {
        return None;
    }
    let mut cc = cond_of(dag, dag.operand(node, 2));
    if let Some(bits) = dag.constant(op1).filter(|&bits| bits != 0) {
        let vt = dag.value_type(op1);
        let width = vt.size_in_bits();
        let max_signed = (1u128 << (width - 1)) - 1;
        let max_unsigned = llrm_codegen::backend::selectiondag::fold::mask(width);
        let widens = (cc == CondCode::SetGt && bits != max_signed) || (cc == CondCode::SetUGt && bits != max_unsigned);
        // The constant plus one must be a 32-bit signed immediate, and a byte
        // one if the original was.
        let plus_one = (bits + 1) & max_unsigned;
        let signed = |value: u128, bits_wide: u32| {
            let extended = ((value << (128 - width)) as i128) >> (128 - width);
            extended >= -(1i128 << (bits_wide - 1)) && extended < (1i128 << (bits_wide - 1))
        };
        if widens && signed(plus_one, 32.min(width)) && (!signed(bits, 8.min(width)) || signed(plus_one, 8.min(width)))
        {
            op1 = dag.get_constant(plus_one, vt);
            cc = if cc == CondCode::SetGt { CondCode::SetGe } else { CondCode::SetUGe };
        }
    }
    let (flags, code) = emit_flags_for_setcc(dag, op0, op1, cc, min_size);
    Some(dag.get_node(x86isd::SETCC, EVT::I8, &[code, flags]))
}

/// `LowerSETCC` of `STRICT_FSETCC(S)`: the compare is a chained
/// `STRICT_FCMP(S)` whose out chain is the node's, then the same `SETCC` of
/// its flags as a plain compare. The chain is what keeps the compare, which
/// may raise an exception, in order with the other constrained operations.
/// DEVIATE CFP2: the flags are read by `sahf` (the pin's), never by the
/// status word of DEVIATE X87-STATUS. Exit: that deviation's. Owner w9-tests.
/// Review 2026-11-27.
fn lower_strict_fsetcc(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let chain = dag.operand(node, 0);
    let (mut lhs, mut rhs) = (dag.operand(node, 1), dag.operand(node, 2));
    let cc = cond_of(dag, dag.operand(node, 3));
    let code = translate_fp_cc(dag, cc, &mut lhs, &mut rhs)?;
    let opcode = if dag.opcode(node) == ISD::StrictFSetCCS { x86isd::STRICT_FCMPS } else { x86isd::STRICT_FCMP };
    let flags = dag.get_node_multi(opcode, &[EVT::I32, EVT::OTHER], &[chain, lhs, rhs]);
    let code = cond_code(dag, code);
    let result = dag.get_node(x86isd::SETCC, EVT::I8, &[code, SDValue { node: flags.node, res: 0 }]);
    Some(dag.get_node_multi(ISD::MergeValues, &[EVT::I8, EVT::OTHER], &[result, SDValue { node: flags.node, res: 1 }]))
}

/// `LowerSINT_TO_FP` of `STRICT_SINT_TO_FP` on the x87: the integer stored to
/// a stack slot on the node's chain and `fild`ed from it, whose out chain is
/// the node's. The unsigned and SSE forms are not translated: the legalizer
/// refuses them.
fn lower_strict_sint_to_fp(
    dag: &mut SelectionDAG,
    node: SDValue,
    sse2: bool,
) -> Option<SDValue> {
    let (chain, src) = (dag.operand(node, 0), dag.operand(node, 1));
    let (dst, src_vt) = (dag.value_type(node), dag.value_type(src));
    if sse2 && matches!(dst, EVT::Simple(MVT::F32 | MVT::F64)) {
        // `cvtsi2ss/sd` take an `i32` (and an `i64` at m64): they are legal as
        // they are; SSE has no `i16` form, so it is widened first.
        return match src_vt {
            EVT::I32 => Some(node),
            EVT::I64 if dag.config().pointer == EVT::I64 => Some(node),
            EVT::I16 => {
                let wide = dag.get_node(ISD::SignExtend, EVT::I32, &[src]);
                Some(dag.intern(
                    ISD::StrictSIntToFp,
                    &[dst, EVT::OTHER],
                    &[chain, wide],
                    SDNodeFlags::default(),
                    NodeData::None,
                ))
            }
            _ => None,
        };
    }
    if !matches!(dst, EVT::Simple(MVT::F32 | MVT::F64 | MVT::F80)) || !matches!(src_vt, EVT::I16 | EVT::I32 | EVT::I64)
    {
        return None;
    }
    let size = src_vt.size_in_bits() / 8;
    let index = dag.create_stack_temporary(size, size);
    let slot = dag.get_frame_index(dag.config().pointer, index);
    let info = MemInfo {
        mem_vt: src_vt,
        align: size,
        volatile: false,
        base: MemBase::Stack(index),
        ext: None,
        space: 0,
        ordering: None,
    };
    let stored = dag.get_store(chain, src, slot, info);
    Some(build_fild(dag, dst, src_vt, stored, slot, info))
}

/// `LowerUINT_TO_FP` of `STRICT_UINT_TO_FP` from an `i32`: the zero-extended
/// value is a non-negative `i64`, converted as signed on the node's chain.
/// The `i64` source needs the 2^64 correction and is not translated.
fn lower_strict_uint_to_fp(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (chain, src) = (dag.operand(node, 0), dag.operand(node, 1));
    if dag.value_type(src) != EVT::I32 {
        return None;
    }
    let wide = dag.get_node(ISD::ZeroExtend, EVT::I64, &[src]);
    let dst = dag.value_type(node);
    Some(dag.get_node_multi(ISD::StrictSIntToFp, &[dst, EVT::OTHER], &[chain, wide]))
}

/// `LowerFP_TO_INT` of `STRICT_FP_TO_UINT` to an `i32`: the signed `i64`
/// conversion truncated, on the node's chain. The `i64` result needs the
/// 2^63 split and is not translated.
fn lower_strict_fp_to_uint(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (chain, value) = (dag.operand(node, 0), dag.operand(node, 1));
    if dag.value_type(node) != EVT::I32 {
        return None;
    }
    let wide = dag.get_node_multi(ISD::StrictFpToSInt, &[EVT::I64, EVT::OTHER], &[chain, value]);
    let narrow = dag.get_node(ISD::Truncate, EVT::I32, &[SDValue { node: wide.node, res: 0 }]);
    Some(dag.get_node_multi(ISD::MergeValues, &[EVT::I32, EVT::OTHER], &[narrow, SDValue { node: wide.node, res: 1 }]))
}

/// `LowerFP_TO_INT` of `STRICT_FP_TO_SINT` on the x87: `fist` to a stack slot
/// on the node's chain, then a load whose out chain is the node's.
fn lower_strict_fp_to_sint(
    dag: &mut SelectionDAG,
    node: SDValue,
    sse2: bool,
) -> Option<SDValue> {
    let (chain, value) = (dag.operand(node, 0), dag.operand(node, 1));
    let result_vt = dag.value_type(node);
    if sse2 && matches!(dag.value_type(value), EVT::Simple(MVT::F32 | MVT::F64)) {
        // `cvttss2si/cvttsd2si`: an `i32` (and an `i64` at m64) as it is, an
        // `i16` through the `i32`.
        return match result_vt {
            EVT::I32 => Some(node),
            EVT::I64 if dag.config().pointer == EVT::I64 => Some(node),
            EVT::I16 => {
                let wide = dag.intern(
                    ISD::StrictFpToSInt,
                    &[EVT::I32, EVT::OTHER],
                    &[chain, value],
                    SDNodeFlags::default(),
                    NodeData::None,
                );
                let narrow = dag.get_node(ISD::Truncate, EVT::I16, &[SDValue { node: wide.node, res: 0 }]);
                Some(dag.get_node_multi(
                    ISD::MergeValues,
                    &[EVT::I16, EVT::OTHER],
                    &[narrow, SDValue { node: wide.node, res: 1 }],
                ))
            }
            _ => None,
        };
    }
    if !matches!(
        dag.value_type(value),
        EVT::Simple(MVT::F32 | MVT::F64 | MVT::F80)
    )
        || !matches!(result_vt, EVT::I16 | EVT::I32 | EVT::I64)
    {
        return None;
    }
    let size = result_vt.size_in_bits() / 8;
    let index = dag.create_stack_temporary(size, size);
    let slot = dag.get_frame_index(dag.config().pointer, index);
    let info = MemInfo {
        mem_vt: result_vt,
        align: size,
        volatile: false,
        base: MemBase::Stack(index),
        ext: None,
        space: 0,
        ordering: None,
    };
    let fist = dag.intern(
        x86isd::FP_TO_INT_IN_MEM,
        &[EVT::OTHER],
        &[chain, value, slot],
        SDNodeFlags::default(),
        NodeData::Mem(info),
    );
    Some(dag.get_load(result_vt, fist, slot, info))
}

/// `isX86LogicalCmp`: flags a `CMOV` can read directly.
fn is_logical_cmp(
    dag: &SelectionDAG,
    flags: SDValue,
) -> bool {
    let op = dag.opcode(flags);
    op == x86isd::CMP
        || op == x86isd::FCMP
        || op == super::x86isd::LLRM_STATUS_TEST
        || (flags.res == 1 && [x86isd::ADD, x86isd::SUB, x86isd::OR, x86isd::XOR, x86isd::AND].contains(&op))
}

/// `X86::mayFoldLoad`: a plain load nothing else reads.
fn may_fold_load(
    dag: &SelectionDAG,
    value: SDValue,
) -> bool {
    dag.opcode(value) == ISD::Load && dag.users(value).count() == 1
}

/// `LowerSELECTWithCmpZero`, the `(x & 1) == 0` part: a select on the low bit
/// is arithmetic on the bit's mask `-(x & 1)`. Without `cmov`, a select of two
/// constants and a select between `y` and `y op z` become a mask, an `and` and
/// the operation. The `x - 1` / `0 - x` carry forms (`sbb`) are not translated.
fn select_with_cmp_zero(
    dag: &mut SelectionDAG,
    cmp_val: SDValue,
    lhs: SDValue,
    rhs: SDValue,
    code: u128,
    can_cmov: bool,
) -> Option<SDValue> {
    let (cmp_vt, vt) = (dag.value_type(cmp_val), dag.value_type(lhs));
    if !cmp_vt.is_integer() || !vt.is_integer() {
        return None;
    }
    if code != cond::E || dag.opcode(cmp_val) != ISD::And || dag.constant(dag.operand(cmp_val, 1)) != Some(1) {
        return None;
    }
    // `-(x & 1)` in `splat_vt`.
    let splat_lsb = |dag: &mut SelectionDAG, splat_vt: EVT| {
        let neg = if cmp_vt.size_in_bits() > splat_vt.size_in_bits() {
            dag.get_node(ISD::Truncate, splat_vt, &[cmp_val])
        } else if cmp_vt.size_in_bits() < splat_vt.size_in_bits() {
            let wide = dag.get_node(ISD::AnyExtend, splat_vt, &[dag.operand(cmp_val, 0)]);
            let one = dag.get_constant(1, splat_vt);
            dag.get_node(ISD::And, splat_vt, &[wide, one])
        } else {
            cmp_val
        };
        dag.get_negative(neg, splat_vt)
    };
    let all_ones = |dag: &SelectionDAG, v: SDValue| {
        dag.constant(v) == Some(llrm_codegen::backend::selectiondag::fold::mask(dag.width(v)))
    };
    if dag.is_null_constant(lhs) && all_ones(dag, rhs) {
        return Some(splat_lsb(dag, vt));
    }
    if !can_cmov && dag.constant(lhs).is_some() && dag.constant(rhs).is_some() {
        let mask = splat_lsb(dag, vt);
        let diff = dag.get_node(ISD::Xor, vt, &[lhs, rhs]);
        let flip = dag.get_node(ISD::And, vt, &[mask, diff]);
        return Some(dag.get_node(ISD::Xor, vt, &[lhs, flip]));
    }
    if can_cmov {
        return None;
    }
    // `select (x & 1) == 0, y, (y op z)` is `y op (-(x & 1) & z)`.
    let rop = dag.opcode(rhs);
    let (r0, r1) = if dag.node(rhs).ops.len() == 2 { (dag.operand(rhs, 0), dag.operand(rhs, 1)) } else { (rhs, rhs) };
    let identity = match rop {
        ISD::Or | ISD::Xor | ISD::Add if r0 == lhs || r1 == lhs => Some((if r0 == lhs { r1 } else { r0 }, lhs)),
        ISD::Shl | ISD::Sra | ISD::Srl | ISD::Sub if r0 == lhs => Some((r1, lhs)),
        _ => None,
    };
    if let Some((src1, src2)) = identity {
        let src_vt = dag.value_type(src1);
        let mask = splat_lsb(dag, src_vt);
        let and = dag.get_node(ISD::And, src_vt, &[mask, src1]);
        return Some(dag.get_node(rop, vt, &[src2, and]));
    }
    // `select (x & 1) == 0, (y & z), y` is `y & (-(x & 1) | z)`.
    if dag.opcode(lhs) == ISD::And {
        let (l0, l1) = (dag.operand(lhs, 0), dag.operand(lhs, 1));
        if l0 == rhs || l1 == rhs {
            let src1 = if l0 == rhs { l1 } else { l0 };
            let mask = splat_lsb(dag, vt);
            let or = dag.get_node(ISD::Or, vt, &[mask, src1]);
            return Some(dag.get_node(ISD::And, vt, &[rhs, or]));
        }
    }
    None
}

/// `LowerSELECT`, integers: `cmov` of a compare's flags.
fn lower_select(
    dag: &mut SelectionDAG,
    node: SDValue,
    can_cmov: bool,
    min_size: bool,
    status: bool,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    // A vector with a scalar condition is a `CMOV` of the whole register
    // (`CMOV_VR128`).
    let sse_vector =
        matches!(
            vt,
            EVT::Simple(MVT::V16I8 | MVT::V8I16 | MVT::V4I32 | MVT::V2I64 | MVT::V4F32 | MVT::V2F64)
        );
    if !vt.is_integer() && !vt.is_floating_point() && !sse_vector {
        return None;
    }
    let (mut cond, op1, op2) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    if dag.opcode(cond) == ISD::SetCC {
        if let Some(lowered) = lower_setcc(dag, cond, min_size, status) {
            cond = lowered;
        }
    }
    // A raw condition `x & 1` is `(x & 1) == 0` with the arms swapped.
    if dag.opcode(cond) == ISD::And && dag.constant(dag.operand(cond, 1)) == Some(1) {
        if let Some(lowered) = select_with_cmp_zero(dag, cond, op2, op1, cond::E, can_cmov) {
            return Some(lowered);
        }
    }
    if dag.opcode(cond) == x86isd::SETCC && dag.opcode(dag.operand(cond, 1)) == x86isd::CMP {
        let cmp = dag.operand(cond, 1);
        if dag.is_null_constant(dag.operand(cmp, 1)) {
            if let Some(code) = dag.constant(dag.operand(cond, 0)) {
                if let Some(lowered) = select_with_cmp_zero(dag, dag.operand(cmp, 0), op1, op2, code, can_cmov) {
                    return Some(lowered);
                }
            }
        }
    }
    let (code, flags);
    if dag.opcode(cond) == x86isd::SETCC && is_logical_cmp(dag, dag.operand(cond, 1)) {
        code = dag.operand(cond, 0);
        flags = dag.operand(cond, 1);
    } else {
        code = cond_code(dag, cond::NE);
        flags = emit_test(dag, cond, cond::NE);
    }
    // DEVIATE SD239: where the pointer is a word (m16) an `i16` select stays
    // a word: widened to `i32` every move takes an operand-size prefix. Owner
    // w10. Exit: none (machine fact). Review 2026-12-10.
    let word16 = dag.config().pointer == EVT::I16;
    let (op1, op2, result_vt) = if (vt == EVT::I8 && can_cmov)
        || (vt == EVT::I16 && !word16 && !may_fold_load(dag, op1) && !may_fold_load(dag, op2))
    {
        (dag.get_node(ISD::AnyExtend, EVT::I32, &[op1]), dag.get_node(ISD::AnyExtend, EVT::I32, &[op2]), EVT::I32)
    } else {
        (op1, op2, vt)
    };
    let cmov = dag.get_node(x86isd::CMOV, result_vt, &[op2, op1, code, flags]);
    Some(if result_vt == vt { cmov } else { dag.get_node(ISD::Truncate, vt, &[cmov]) })
}

/// `LowerConditionalBranch`, integers: `X86ISD::BRCOND chain, dest, cc, flags`.
fn lower_brcond(
    dag: &mut SelectionDAG,
    node: SDValue,
    min_size: bool,
    status: bool,
) -> Option<SDValue> {
    let (chain, cond, dest) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    if dag.opcode(cond) == ISD::SetCC && dag.value_type(dag.operand(cond, 0)).is_floating_point() {
        if let Some(branches) = lower_float_brcond(dag, node, cond, status) {
            return Some(branches);
        }
    }
    // `ISD::isOverflowIntrOpRes`: a branch on the overflow of an add or a
    // subtract reads the flags of the arithmetic, itself, its inverse
    // (`xor ov, 1`, what the builder makes of a branch whose true successor
    // follows), or a compare of it with 0 or 1.
    if let Some((code, flags)) = overflow_branch(dag, cond) {
        let code = cond_code(dag, code);
        return Some(dag.get_node(x86isd::BRCOND, EVT::OTHER, &[chain, dest, code, flags]));
    }
    let (code, flags) = if dag.opcode(cond) == ISD::SetCC && dag.value_type(dag.operand(cond, 0)).is_integer() {
        let (lhs, rhs) = (dag.operand(cond, 0), dag.operand(cond, 1));
        let cc = cond_of(dag, dag.operand(cond, 2));
        let (flags, code) = emit_flags_for_setcc(dag, lhs, rhs, cc, min_size);
        (code, flags)
    } else {
        // Anything else is tested: `and cond, 1`, then `!= 0`; an `and` is
        // tried as a bit test first.
        if dag.opcode(cond) == ISD::And && dag.users(cond).count() == 1 {
            if let Some((flags, code)) = lower_and_to_bt(dag, cond, CondCode::SetNe, min_size) {
                let code = cond_code(dag, code);
                return Some(dag.get_node(x86isd::BRCOND, EVT::OTHER, &[chain, dest, code, flags]));
            }
        }
        let vt = dag.value_type(cond);
        let one = dag.get_constant(1, vt);
        let masked = if dag.opcode(cond) == ISD::And && dag.constant(dag.operand(cond, 1)) == Some(1) {
            cond
        } else {
            dag.get_node(ISD::And, vt, &[cond, one])
        };
        let zero = dag.get_constant(0, vt);
        let (flags, code) = emit_flags_for_setcc(dag, masked, zero, CondCode::SetNe, min_size);
        (code, flags)
    };
    Some(dag.get_node(x86isd::BRCOND, EVT::OTHER, &[chain, dest, code, flags]))
}

/// `getX86XALUOOp` for the overflow result `ov` of an unsigned add or
/// subtract: the condition that says it overflowed and the flags of the
/// arithmetic.
fn xalu_condition(
    dag: &mut SelectionDAG,
    ov: SDValue,
) -> Option<(u128, SDValue)> {
    if ov.res != 1 || !matches!(dag.opcode(ov), ISD::UAddO | ISD::USubO) {
        return None;
    }
    let (lhs, rhs) = (dag.operand(ov, 0), dag.operand(ov, 1));
    let vt = dag.value_type(lhs);
    let (opcode, code) = match dag.opcode(ov) {
        ISD::UAddO => (x86isd::ADD, if dag.constant(rhs) == Some(1) { cond::E } else { cond::B }),
        _ => (x86isd::SUB, cond::B),
    };
    let value = dag.get_node_multi(opcode, &[vt, EVT::I32], &[lhs, rhs]);
    Some((code, SDValue { node: value.node, res: 1 }))
}

/// A branch on `xor (X86ISD::SETCC cc, flags), 1` or of an overflow bit (under
/// `and 1`, once the boolean is widened): the flags with the opposite
/// condition. Type legalization has widened an overflow bit by the time the
/// branch is lowered; the pin sees it as `setcc ov != 1` and takes the opposite
/// there.
fn inverted_setcc(
    dag: &mut SelectionDAG,
    cond: SDValue,
) -> Option<(u128, SDValue)> {
    let (mut value, mut invert, mut peeled) = (cond, false, false);
    loop {
        match dag.opcode(value) {
            ISD::And if dag.constant(dag.operand(value, 1)) == Some(1) => value = dag.operand(value, 0),
            ISD::Xor if dag.constant(dag.operand(value, 1)).is_some_and(|c| c & 1 == 1) => {
                invert = !invert;
                value = dag.operand(value, 0);
            }
            _ => break,
        }
        peeled = true;
    }
    if !peeled {
        return None;
    }
    let (code, flags) = if dag.opcode(value) == x86isd::SETCC {
        (dag.constant(dag.operand(value, 0))?, dag.operand(value, 1))
    } else {
        xalu_condition(dag, value)?
    };
    Some((if invert { code ^ 1 } else { code }, flags))
}

/// `LowerConditionalBranch`'s overflow cases: the condition is the overflow
/// result, or `setcc ov ==|!= 0|1`, or its `xor` with 1 (the pin's
/// `rebuildSetCC` makes that `setcc ov != 1`).
fn overflow_branch(
    dag: &mut SelectionDAG,
    cond: SDValue,
) -> Option<(u128, SDValue)> {
    if let Some(found) = xalu_condition(dag, cond) {
        return Some(found);
    }
    if let Some(found) = inverted_setcc(dag, cond) {
        return Some(found);
    }
    let (ov, invert) = match dag.opcode(cond) {
        ISD::Xor if dag.constant(dag.operand(cond, 1)) == Some(1) => (dag.operand(cond, 0), true),
        ISD::SetCC if dag.value_type(dag.operand(cond, 0)).is_integer() => {
            let rhs = dag.constant(dag.operand(cond, 1))?;
            let cc = cond_of(dag, dag.operand(cond, 2));
            if !matches!(cc, CondCode::SetEq | CondCode::SetNe) || rhs > 1 {
                return None;
            }
            // `(CC == SETEQ) == isNullConstant(RHS)` takes the opposite.
            (dag.operand(cond, 0), (cc == CondCode::SetEq) == (rhs == 0))
        }
        _ => return None,
    };
    let (code, flags) = xalu_condition(dag, ov)?;
    Some((if invert { code ^ 1 } else { code }, flags))
}

/// `LowerBRCOND` of a float compare. `une` is two branches to the target
/// (not equal, or unordered); `oeq` followed by a `br` is two branches to the
/// other successor and the `br` to this one. Other codes are one branch on
/// the compare's flags; `oeq` with no `br` after it is left to the generic
/// path (the compare expands to two).
fn lower_float_brcond(
    dag: &mut SelectionDAG,
    node: SDValue,
    cond: SDValue,
    status: bool,
) -> Option<SDValue> {
    let (chain, dest) = (dag.operand(node, 0), dag.operand(node, 2));
    let (lhs, rhs) = (dag.operand(cond, 0), dag.operand(cond, 1));
    let status = status && status_word_pays(dag, cond);
    let branch_on = |dag: &mut SelectionDAG, chain, dest, code, flags| {
        dag.get_node(x86isd::BRCOND, EVT::OTHER, &[chain, dest, code, flags])
    };
    match cond_of(dag, dag.operand(cond, 2)) {
        CondCode::SetUNe if !status => {
            let (ne_flags, ne) = fp_flags(dag, lhs, rhs, cond::NE, status);
            let first = branch_on(dag, chain, dest, ne, ne_flags);
            let (p_flags, p) = fp_flags(dag, lhs, rhs, cond::P, status);
            Some(branch_on(dag, first, dest, p, p_flags))
        }
        CondCode::SetOEq if !status => {
            let users: Vec<u32> = dag.users(node).collect();
            let [user] = users[..] else { return None };
            let user = SDValue { node: user, res: 0 };
            if dag.opcode(user) != ISD::Br {
                return None;
            }
            let false_block = dag.operand(user, 1);
            dag.update_node_operands(user.node, &[dag.operand(user, 0), dest]);
            let (ne_flags, ne) = fp_flags(dag, lhs, rhs, cond::NE, status);
            let first = branch_on(dag, chain, false_block, ne, ne_flags);
            let (p_flags, p) = fp_flags(dag, lhs, rhs, cond::P, status);
            Some(branch_on(dag, first, false_block, p, p_flags))
        }
        _ => {
            let (flags, code) = float_flags(dag, cond, status)?;
            Some(dag.get_node(x86isd::BRCOND, EVT::OTHER, &[chain, dest, code, flags]))
        }
    }
}

/// `checkBoolTestSetCCCombine`: `cmp (setcc c, f), 0` with `==` or `!=` (or
/// against 1, through zero extends, truncates and `and 1`) tests the flags `f`
/// of the inner compare: its condition, or the opposite one.
fn check_bool_test(
    dag: &SelectionDAG,
    cmp: SDValue,
    code: u128,
) -> Option<(SDValue, u128)> {
    let is_cmp = dag.opcode(cmp) == x86isd::CMP
        || (dag.opcode(cmp) == x86isd::SUB
            && cmp.res == 1
            && dag.users(SDValue { node: cmp.node, res: 0 }).next().is_none());
    if !is_cmp || !matches!(code, cond::E | cond::NE) {
        return None;
    }
    let (a, b) = (dag.operand(cmp, 0), dag.operand(cmp, 1));
    let (constant, mut test) = match (dag.constant(a), dag.constant(b)) {
        (Some(c), _) => (c, b),
        (None, Some(c)) => (c, a),
        _ => return None,
    };
    let mut opposite = code == cond::E;
    let against_true = constant == 1;
    if against_true {
        opposite = !opposite;
    } else if constant != 0 {
        return None;
    }
    while matches!(dag.opcode(test), ISD::ZeroExtend | ISD::Truncate | ISD::And) {
        if dag.opcode(test) == ISD::And {
            let at = if dag.constant(dag.operand(test, 0)) == Some(1) {
                1
            } else if dag.constant(dag.operand(test, 1)) == Some(1) {
                0
            } else {
                break;
            };
            test = dag.operand(test, at);
        } else {
            test = dag.operand(test, 0);
        }
    }
    if dag.opcode(test) != x86isd::SETCC {
        return None;
    }
    let inner = dag.constant(dag.operand(test, 0))?;
    Some((dag.operand(test, 1), if opposite { inner ^ 1 } else { inner }))
}

/// `combineSetCC` ([L58770][pin]): `cmpeq(trunc(x), C)` is `cmpeq(x, C)` when
/// the upper bits of `x` are zero, in the legal type `x` has: a `zeroext`
/// `i16` argument is compared as the register it arrived in (`cmpl $5, %edi`,
/// not `cmpw`, which takes a 66h prefix). Only the equality forms; the pin
/// leaves `ult` and `ugt` at the narrow type.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L58770-L58782
fn combine_integer_setcc(
    dag: &mut SelectionDAG,
    node: SDValue,
    level: CombineLevel,
) -> Option<SDValue> {
    let NodeData::CondCode(cond) = dag.node(dag.operand(node, 2)).data else { return None };
    let (lhs, rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    if !matches!(cond, CondCode::SetEq | CondCode::SetNe)
        || level == CombineLevel::BeforeLegalizeTypes
        || dag.opcode(lhs) != ISD::Truncate
        || dag.constant(rhs).is_none()
    {
        return None;
    }
    let source = dag.operand(lhs, 0);
    let (source_vt, op_vt) = (dag.value_type(source), dag.value_type(lhs));
    // A type the target holds in a register: not a pair (m16's dword).
    let legal =
        source_vt.size_in_bits() >= 32 && source_vt.size_in_bits() <= dag.config().pointer.size_in_bits().max(32);
    if !legal {
        return None;
    }
    let upper = llrm_codegen::backend::selectiondag::fold::mask(source_vt.size_in_bits())
        & !llrm_codegen::backend::selectiondag::fold::mask(op_vt.size_in_bits());
    if !llrm_codegen::backend::selectiondag::known_bits::masked_value_is_zero(dag, source, upper) {
        return None;
    }
    let constant = dag.get_zext_or_trunc(rhs, source_vt);
    Some(dag.get_setcc(dag.value_type(node), source, constant, cond))
}

/// `LowerVSETCC`: a vector compare of lanes SSE2 compares, its lanes all ones
/// or zero.
fn lower_vector_setcc(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (lhs, rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    let vt = dag.value_type(node);
    if dag.value_type(lhs).element().is_floating_point() {
        return lower_float_vector_setcc(dag, node);
    }
    if vt != dag.value_type(lhs) {
        return None;
    }
    if vt == EVT::Simple(MVT::V2I64) {
        return Some(super::x86_vsetcc::lower_v2i64_setcc(dag, lhs, rhs, cond_of(dag, dag.operand(node, 2))));
    }
    let (compare, flipped) =
        super::x86_vsetcc::lower_small_int_setcc(dag, lhs, rhs, cond_of(dag, dag.operand(node, 2)))?;
    if !flipped {
        return Some(compare);
    }
    let ones = dag.get_all_ones_constant(vt);
    Some(dag.get_node(ISD::Xor, vt, &[compare, ones]))
}

/// `translateX86FSETCC`: the `cmpps` predicate (0 eq, 1 lt, 2 le, 3 unord, 4
/// neq, 5 nlt, 6 nle, 7 ord; 8 and 12 are the two-compare `ueq`, `one`), and
/// whether the operands swap.
fn translate_fsetcc(cond: CondCode) -> (u8, bool) {
    match cond {
        CondCode::SetOEq | CondCode::SetEq => (0, false),
        CondCode::SetOGt | CondCode::SetGt => (1, true),
        CondCode::SetOLt | CondCode::SetLt => (1, false),
        CondCode::SetOGe | CondCode::SetGe => (2, true),
        CondCode::SetOLe | CondCode::SetLe => (2, false),
        CondCode::SetUo => (3, false),
        CondCode::SetUNe | CondCode::SetNe => (4, false),
        CondCode::SetULe => (5, true),
        CondCode::SetUGe => (5, false),
        CondCode::SetULt => (6, true),
        CondCode::SetUGt => (6, false),
        CondCode::SetO => (7, false),
        CondCode::SetUEq => (8, false),
        CondCode::SetONe => (12, false),
        other => unreachable!("a float compare, not {other:?}"),
    }
}

/// `LowerVSETCC` of float lanes: one `cmpps`/`cmppd`, or for `ueq` (`unord` or
/// `eq`) and `one` (`ord` and `neq`) two of them combined, as SSE has no
/// predicate for them (AVX does).
fn lower_float_vector_setcc(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (mut lhs, mut rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    let vt = dag.value_type(node);
    let float_vt = dag.value_type(lhs);
    if float_vt.size_in_bits() != 128 || vt.size_in_bits() != 128 || vt.element().is_floating_point() {
        return None;
    }
    let cond = cond_of(dag, dag.operand(node, 2));
    let (predicate, swap) = translate_fsetcc(cond);
    if swap {
        std::mem::swap(&mut lhs, &mut rhs);
    }
    // `CMPPSrri` yields the float vector type; the mask is its bits read as
    // lanes.
    let compare = |dag: &mut SelectionDAG, predicate: u8| {
        let by = dag.get_constant_with(predicate as u128, EVT::I8, true, false);
        dag.get_node(x86isd::CMPP, float_vt, &[lhs, rhs, by])
    };
    let mask = if predicate <= 7 {
        compare(dag, predicate)
    } else {
        let (first, second, combine) =
            if cond == CondCode::SetUEq { (3, 0, x86isd::FOR) } else { (7, 4, x86isd::FAND) };
        let (a, b) = (compare(dag, first), compare(dag, second));
        dag.get_node(combine, float_vt, &[a, b])
    };
    Some(dag.get_node(ISD::BitCast, vt, &[mask]))
}

/// `combineBitcastvxi1` for the reduction of a vector compare: `reduce.or`
/// (`reduce.and`) of the `<N x i1>` that `pcmpeqb` makes is whether `pmovmskb`
/// of the compare is not zero (is all ones), one `test` and branch where the
/// shuffle ladder is five instructions and a `movd`. A compare SSE2 has no
/// instruction for is the one it has, its result inverted (`LowerVSETCC`: `ne`,
/// `ge`, `le`) or its operands swapped and, unsigned, their sign bits flipped.
/// The lanes of 8 and 32 bits are gathered as they are, those of 16 bits are
/// packed to bytes first.
fn combine_reduce_of_compare(
    dag: &mut SelectionDAG,
    node: SDValue,
    level: CombineLevel,
) -> Option<SDValue> {
    let mut mask = dag.operand(node, 0);
    let mask_vt = dag.value_type(mask);
    if level != CombineLevel::BeforeLegalizeTypes || !mask_vt.is_vector() || mask_vt.element() != EVT::I1 {
        return None;
    }
    // `xor <N x i1> %c, true` is the compare's inverse.
    let mut inverted = false;
    if dag.opcode(mask) == ISD::Xor && dag.const_or_splat(dag.operand(mask, 1)) == Some(1) {
        inverted = true;
        mask = dag.operand(mask, 0);
    }
    if dag.opcode(mask) != ISD::SetCC {
        return None;
    }
    let (lhs, rhs) = (dag.operand(mask, 0), dag.operand(mask, 1));
    let source_vt = dag.value_type(lhs);
    let bits = source_vt.element().size_in_bits();
    let (compare, flipped) =
        super::x86_vsetcc::lower_small_int_setcc(dag, lhs, rhs, cond_of(dag, dag.operand(mask, 2)))?;
    let (gathered, lanes) = if bits == 16 {
        (dag.get_node(x86isd::PACKSS, EVT::Simple(MVT::V16I8), &[compare, compare]), 8)
    } else {
        (compare, mask_vt.lanes())
    };
    let mut movmsk = dag.get_node(x86isd::MOVMSK, EVT::I32, &[gathered]);
    let full = (1u128 << lanes) - 1;
    if bits == 16 {
        let low = dag.get_constant(full, EVT::I32);
        movmsk = dag.get_node(ISD::And, EVT::I32, &[movmsk, low]);
    }
    // Lanes of the reduced mask: `compare` as it is, or its inverse.
    let inverse = inverted != flipped;
    let any = dag.opcode(node) == ISD::VecReduceOr;
    // any(c) is `movmsk != 0`, all(c) is `movmsk == full`; of the inverse,
    // any(!c) is `movmsk != full` and all(!c) is `movmsk == 0`.
    let (expected, cond) = match (any, inverse) {
        (true, false) => (0, CondCode::SetNe),
        (true, true) => (full, CondCode::SetNe),
        (false, false) => (full, CondCode::SetEq),
        (false, true) => (0, CondCode::SetEq),
    };
    let expected = dag.get_constant(expected, EVT::I32);
    Some(dag.get_setcc(dag.value_type(node), movmsk, expected, cond))
}

/// `combineX86SetCC`: a `setcc` of a boolean test reads the inner flags.
fn combine_setcc(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let code = dag.constant(dag.operand(node, 0))?;
    let (flags, code) = check_bool_test(dag, dag.operand(node, 1), code)?;
    let code = cond_code(dag, code);
    Some(dag.get_node(x86isd::SETCC, EVT::I8, &[code, flags]))
}

/// `combineCarryThroughADD`: flags of `(add carry, -1)`, where the carry is a
/// `setb` (through extends, truncates and `and 1`), are the flags the `setb`
/// read. DEVIATE SD259: the `COND_A` form (a swapped `sub`) is not
/// translated. Reason: nothing produces it at 32 bits yet. Exit: with
/// `combineSBB`'s remaining folds. Owner: sdag-b. Review 2026-12-10.
fn carry_through_add(
    dag: &SelectionDAG,
    flags: SDValue,
) -> Option<SDValue> {
    if dag.opcode(flags) != x86isd::ADD {
        return None;
    }
    let minus_one = dag.operand(flags, 1);
    if dag.constant(minus_one)
        != Some(llrm_codegen::backend::selectiondag::fold::mask(dag.value_type(minus_one).size_in_bits()))
    {
        return None;
    }
    let mut carry = dag.operand(flags, 0);
    while matches!(
        dag.opcode(carry),
        ISD::Truncate | ISD::ZeroExtend | ISD::AnyExtend
    )
        || (dag.opcode(carry) == ISD::And && dag.constant(dag.operand(carry, 1)) == Some(1))
    {
        carry = dag.operand(carry, 0);
    }
    if !matches!(dag.opcode(carry), x86isd::SETCC | x86isd::SETCC_CARRY) {
        return None;
    }
    let code = dag.constant(dag.operand(carry, 0))?;
    let tested = dag.operand(carry, 1);
    if code == cond::B {
        return Some(tested);
    }
    // A check of the zero flag of an add of 1 (`getX86XALUOOp` tests `COND_E`
    // for it) is the carry flag of that add: `inc; sete; add al, -1; adc` is
    // `add 1; adc`.
    (code == cond::E && dag.opcode(tested) == x86isd::ADD && dag.constant(dag.operand(tested, 1)) == Some(1))
        .then_some(tested)
}

/// `needCarryOrOverflowFlag`: whether a reader of the flags result `flags`
/// tests a condition that depends on the carry or overflow flag; any reader
/// other than a `setcc`, `brcond` or `cmov` is assumed to.
fn need_carry_or_overflow_flag(
    dag: &SelectionDAG,
    flags: SDValue,
) -> bool {
    dag.users(flags).any(|user| {
        let user = SDValue { node: user, res: 0 };
        let at = match dag.opcode(user) {
            x86isd::SETCC | x86isd::SETCC_CARRY => 0,
            x86isd::BRCOND | x86isd::CMOV => 2,
            _ => return true,
        };
        let Some(code) = dag.constant(dag.operand(user, at)) else { return true };
        matches!(
            code,
            cond::A | cond::AE | cond::B | cond::BE | cond::O | cond::NO | cond::G | cond::GE | cond::L | cond::LE
        )
    })
}

/// `combineADC` and `combineSBB`, the carry-through-add part: the carry in
/// comes from the flags the `setb` read, so `setb; add al, -1; adc` is `adc`.
/// (The `ADC 0, 0` strength reduction is not translated: it replaces both
/// results.)
fn combine_adc_sbb(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (opcode, vt) = (dag.opcode(node), dag.node(node).values.clone());
    let (lhs, rhs, carry) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    let flags_used = dag.has_users(SDValue { node: node.node, res: 1 });
    if opcode == x86isd::ADC {
        let (lhs_c, rhs_c) = (dag.constant(lhs), dag.constant(rhs));
        // Canonicalize constant to RHS.
        if lhs_c.is_some() && rhs_c.is_none() {
            return Some(dag.get_node_multi(opcode, &vt, &[rhs, lhs, carry]));
        }
        // Fold ADC(C1,C2,Carry) -> ADC(0,C1+C2,Carry) iff the flag result is
        // dead or C1+C2 doesn't signed/unsigned overflow.
        if let (Some(c1), Some(c2)) = (lhs_c, rhs_c)
            && c1 != 0
        {
            let ty = dag.value_type(lhs);
            let width = ty.size_in_bits();
            let mask = llrm_codegen::backend::selectiondag::fold::mask(width);
            let sum = (c1 + c2) & mask;
            let signed = |v: u128| ((v << (128 - width)) as i128) >> (128 - width);
            let unsigned_overflow = c1 + c2 > mask;
            let signed_overflow = signed(c1).checked_add(signed(c2)).is_none_or(|s| s != signed(sum));
            if !flags_used || (!unsigned_overflow && !signed_overflow) {
                let zero = dag.get_constant(0, ty);
                let sum = dag.get_constant(sum, ty);
                return Some(dag.get_node_multi(opcode, &vt, &[zero, sum, carry]));
            }
        }
    }
    if let Some(flags) = carry_through_add(dag, carry) {
        return Some(dag.get_node_multi(opcode, &vt, &[lhs, rhs, flags]));
    }
    if opcode == x86isd::ADC && dag.constant(rhs) == Some(0) {
        let flags = SDValue { node: node.node, res: 1 };
        // Fold ADC(ADD(X,Y),0,Carry) -> ADC(X,Y,Carry) iff the flag result is
        // dead.
        if dag.opcode(lhs) == ISD::Add && !need_carry_or_overflow_flag(dag, flags) {
            let (x, y) = (dag.operand(lhs, 0), dag.operand(lhs, 1));
            return Some(dag.get_node_multi(opcode, &vt, &[x, y, carry]));
        }
        // Fold ADC(SHL(X,1),0,Carry) -> ADC(X,X,Carry) iff the flag result is
        // dead.
        if dag.opcode(lhs) == ISD::Shl
            && dag.constant(dag.operand(lhs, 1)) == Some(1)
            && !need_carry_or_overflow_flag(dag, flags)
        {
            let x = dag.get_node(ISD::Freeze, dag.value_type(lhs), &[dag.operand(lhs, 0)]);
            return Some(dag.get_node_multi(opcode, &vt, &[x, x, carry]));
        }
    }
    // Fold SBB(SUB(X,Y),0,Carry) -> SBB(X,Y,Carry) iff the flag result is dead.
    if opcode == x86isd::SBB && dag.opcode(lhs) == ISD::Sub && dag.constant(rhs) == Some(0) && !flags_used {
        let (x, y) = (dag.operand(lhs, 0), dag.operand(lhs, 1));
        return Some(dag.get_node_multi(opcode, &vt, &[x, y, carry]));
    }
    None
}

/// `combineBrCond`: the same for a branch.
fn combine_brcond(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let code = dag.constant(dag.operand(node, 2))?;
    let (flags, code) = check_bool_test(dag, dag.operand(node, 3), code)?;
    let code = cond_code(dag, code);
    let (chain, dest) = (dag.operand(node, 0), dag.operand(node, 1));
    Some(dag.get_node(x86isd::BRCOND, EVT::OTHER, &[chain, dest, code, flags]))
}

/// `combineCompareEqual`: `oeq` (`sete` and `setnp`) or `une` (`setne` or
/// `setp`) of one float compare, used as a value, is `cmpeqss`/`cmpneqss`, a
/// `movd` and an `and 1`: three instructions, no flags and no branch. A user
/// that might want the flags (a branch, a select, anything but a register copy
/// or an extend) keeps the `setcc` pair.
///
/// DEVIATE CE1: the pin's AVX-512 form (`FSETCCM`, mask register) and its
/// 32-bit `f64` form (`SCALAR_TO_VECTOR`, a `v4f32` bitcast) are not
/// translated; the first has no target here, the second leaves the pair at
/// m32 SSE2 doubles. Exit 2026-12-08, owner m64.
fn combine_compare_equal(
    dag: &mut SelectionDAG,
    node: SDValue,
    sse2: bool,
    is_64bit: bool,
) -> Option<SDValue> {
    if !sse2 {
        return None;
    }
    let (left, right) = (dag.operand(node, 0), dag.operand(node, 1));
    if dag.opcode(left) != x86isd::SETCC
        || dag.opcode(right) != x86isd::SETCC
        || !dag.has_one_use(left.node)
        || !dag.has_one_use(right.node)
    {
        return None;
    }
    let (cmp0, cmp1) = (dag.operand(left, 1), dag.operand(right, 1));
    if dag.opcode(cmp0) != x86isd::FCMP || cmp0 != cmp1 {
        return None;
    }
    let (lhs, rhs) = (dag.operand(cmp0, 0), dag.operand(cmp0, 1));
    let vt = dag.value_type(lhs);
    if vt != EVT::Simple(MVT::F32) && !(vt == EVT::Simple(MVT::F64) && is_64bit) {
        return None;
    }
    let wants_flags = dag
        .users(node)
        .any(
            |user| !matches!(
                dag.opcode(SDValue { node: user, res: 0 }),
                ISD::CopyToReg | ISD::SignExtend | ISD::ZeroExtend | ISD::AnyExtend
            ),
        );
    if wants_flags {
        return None;
    }
    let (mut cc0, mut cc1) = (dag.constant(dag.operand(left, 0))?, dag.constant(dag.operand(right, 0))?);
    if cc1 == cond::E || cc1 == cond::NE {
        std::mem::swap(&mut cc0, &mut cc1);
    }
    let predicate = match (cc0, cc1) {
        (cond::E, cond::NP) => 0,
        (cond::NE, cond::P) => 4,
        _ => return None,
    };
    let imm = dag.get_constant_with(predicate, EVT::I8, true, false);
    let ones_or_zeros = dag.get_node(x86isd::FSETCC, vt, &[lhs, rhs, imm]);
    let int = if vt == EVT::Simple(MVT::F64) { EVT::I64 } else { EVT::I32 };
    let bits = dag.get_node(ISD::BitCast, int, &[ones_or_zeros]);
    let one = dag.get_constant(1, int);
    let anded = dag.get_node(ISD::And, int, &[bits, one]);
    Some(dag.get_node(ISD::Truncate, EVT::I8, &[anded]))
}

/// `combineOr`'s tail: `combineAddOrSubToADCOrSBB` of a disjoint `or`, which is
/// what `(shl x, 1) + (zext setcc)` has become by the time the target sees it.
fn combine_or(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    if !dag.node(node).flags.has(SDNodeFlags::DISJOINT) {
        return None;
    }
    super::x86_carry::add_or_sub_node_to_adc_or_sbb(dag, node)
}

/// `combineOrXorWithSETCC`: `(xor (zext setcc), imm)` with an odd `imm` is a
/// subtract, and `(or (zext setcc), imm)` with an even one an add, of the
/// compare result, which `combineAddOrSubToADCOrSBB` turns into `adc`/`sbb`.
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L54095
fn combine_or_xor_with_setcc(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (n0, n1) = (dag.operand(node, 0), dag.operand(node, 1));
    let vt = dag.value_type(node);
    if !vt.is_integer() || dag.opcode(n0) != ISD::ZeroExtend || !dag.has_one_use(n0.node) {
        return None;
    }
    if dag.opcode(dag.operand(n0, 0)) != x86isd::SETCC {
        return None;
    }
    let odd = dag.constant(n1)? & 1 == 1;
    let is_sub = dag.opcode(node) == ISD::Xor;
    if is_sub != odd {
        return None;
    }
    super::x86_carry::add_or_sub_to_adc_or_sbb(dag, is_sub, vt, n1, n0, false)
}

/// `combineAdd`'s `ADD(ADC(Y,0,W),X)` is `ADC(X,Y,W)`, and `ADD(SBB(Y,0,W),C)`
/// is `SBB(Y,-C,W)` (the flags result of either must be dead).
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L60754
fn combine_add_of_carry(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (op0, op1) = (dag.operand(node, 0), dag.operand(node, 1));
    let flags_dead = |dag: &SelectionDAG, n: SDValue| !dag.has_users(SDValue { node: n.node, res: 1 });
    let zero_second = |dag: &SelectionDAG, n: SDValue| dag.constant(dag.operand(n, 1)) == Some(0);
    if dag.opcode(op0) == x86isd::ADC && dag.has_one_use(op0.node) && zero_second(dag, op0) && flags_dead(dag, op0) {
        let vts = dag.node(op0).values.clone();
        let (y, w) = (dag.operand(op0, 0), dag.operand(op0, 2));
        return Some(dag.get_node_multi(x86isd::ADC, &vts, &[op1, y, w]));
    }
    let (sbb, c) = if dag.opcode(op0) == x86isd::SBB { (op0, op1) } else { (op1, op0) };
    if dag.opcode(sbb) == x86isd::SBB && dag.has_one_use(sbb.node) && zero_second(dag, sbb) && flags_dead(dag, sbb) {
        let vts = dag.node(sbb).values.clone();
        let vt = dag.value_type(node);
        let (y, w) = (dag.operand(sbb, 0), dag.operand(sbb, 2));
        let negated = dag.get_negative(c, vt);
        return Some(dag.get_node_multi(x86isd::SBB, &vts, &[y, negated, w]));
    }
    None
}

/// `pushAddIntoCmovOfConsts` (X86ISelLowering.cpp#L60561): `add (cmov C1, C2),
/// x` is `cmov (add x, C1), (add x, C2)`: two `lea`s for two constant moves and
/// an `add`. The constants fit 32 bits or one is zero; a load `x` stays
/// unfolded, and `x = add (X, Y)` used only as the address of memory operations
/// keeps `Y` out of the cmov.
fn push_add_into_cmov_of_consts(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let bits = vt.size_in_bits();
    let suitable = |dag: &SelectionDAG, value: SDValue| {
        if dag.opcode(value) != x86isd::CMOV || !dag.has_one_use(value.node) {
            return false;
        }
        let (Some(a), Some(b)) = (dag.constant(dag.operand(value, 0)), dag.constant(dag.operand(value, 1))) else {
            return false;
        };
        let fits = |c: u128| {
            let shift = 128 - bits;
            let signed = ((c << shift) as i128) >> shift;
            i32::try_from(signed).is_ok()
        };
        a == 0 || b == 0 || (fits(a) && fits(b))
    };
    let (mut cmov, mut other) = (dag.operand(node, 0), dag.operand(node, 1));
    if !suitable(dag, cmov) {
        std::mem::swap(&mut cmov, &mut other);
    }
    if !suitable(dag, cmov) || may_fold_load(dag, other) {
        return None;
    }
    let (false_op, true_op) = (dag.operand(cmov, 0), dag.operand(cmov, 1));
    let (code, flags) = (dag.operand(cmov, 2), dag.operand(cmov, 3));
    // Only the address of the memory operations that read it.
    let address_only = dag
        .users(SDValue { node: node.node, res: 0 })
        .all(
            |user| {
                let user = SDValue { node: user, res: 0 };
                let at = match dag.opcode(user) {
                    ISD::Load => 1,
                    ISD::Store => 2,
                    _ => return false,
                };
                dag.operand(user, at) == SDValue { node: node.node, res: 0 }
            },
        );
    if dag.opcode(other) == ISD::Add
        && dag.has_one_use(other.node)
        && dag.constant(dag.operand(other, 0)).is_none()
        && address_only
    {
        let (x, y) = (dag.operand(other, 0), dag.operand(other, 1));
        let false_sum = dag.get_node(ISD::Add, vt, &[x, false_op]);
        let true_sum = dag.get_node(ISD::Add, vt, &[x, true_op]);
        let pushed = dag.get_node(x86isd::CMOV, vt, &[false_sum, true_sum, code, flags]);
        return Some(dag.get_node(ISD::Add, vt, &[pushed, y]));
    }
    let false_sum = dag.get_node(ISD::Add, vt, &[other, false_op]);
    let true_sum = dag.get_node(ISD::Add, vt, &[other, true_op]);
    Some(dag.get_node(x86isd::CMOV, vt, &[false_sum, true_sum, code, flags]))
}

/// `combineAdd`, the hidden LEA pattern: `(add (sub (shl x, c), y), z)` with
/// `c < 4` is `(sub (add (shl x, c), z), y)`, so the `shl` and the `add` are
/// one `lea` (`y * 7 + z` is `lea z + y*8; sub y`). (The vector,
/// `psadbw` and `sbb` folds are not translated.)
fn combine_add(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    if vt != EVT::I32 && vt != EVT::I64 {
        return combine_add_of_carry(dag, node).or_else(|| super::x86_carry::add_or_sub_node_to_adc_or_sbb(dag, node));
    }
    // The pin's `visitADD` has already made an or-disjoint of the adds that
    // share no bits: without that, the push is not the pin's and
    // word_compare_branches grows +14 B.
    if dag.config().add_to_or_disjoint
        && let Some(pushed) = push_add_into_cmov_of_consts(dag, node)
    {
        return Some(pushed);
    }
    // `m_Add` matches either operand as the difference.
    let hidden_lea = |difference: SDValue, z: SDValue| {
        if dag.opcode(difference) != ISD::Sub || !dag.has_one_use(difference.node) || dag.constant(z).is_some() {
            return None;
        }
        let (shift, y) = (dag.operand(difference, 0), dag.operand(difference, 1));
        if dag.opcode(shift) != ISD::Shl || !dag.constant(dag.operand(shift, 1)).is_some_and(|amount| amount < 4) {
            return None;
        }
        Some((shift, y, z))
    };
    let (a, b) = (dag.operand(node, 0), dag.operand(node, 1));
    let Some((shift, y, z)) = hidden_lea(a, b).or_else(|| hidden_lea(b, a)) else {
        return combine_add_of_carry(dag, node).or_else(|| super::x86_carry::add_or_sub_node_to_adc_or_sbb(dag, node));
    };
    let sum = dag.get_node(ISD::Add, vt, &[shift, z]);
    Some(dag.get_node(ISD::Sub, vt, &[sum, y]))
}

/// `matchGenericOp`: a generic node made of the same operands reads the
/// result of `node` instead (`negate`: its negation).
fn match_generic_op(
    dag: &mut SelectionDAG,
    opcode: ISD,
    node: SDValue,
    lhs: SDValue,
    rhs: SDValue,
    negate: bool,
) {
    let vt = dag.value_type(node);
    let Some(found) = dag.get_node_if_exists(opcode, &[vt], &[lhs, rhs]) else { return };
    let generic = SDValue { node: found, res: 0 };
    if !dag.has_users(generic) {
        return;
    }
    let mut value = SDValue { node: node.node, res: 0 };
    if negate {
        // A generic node whose one user is also the only user of `node` would
        // make a cycle, or an unprofitable replacement.
        let users: Vec<u32> = dag.users(generic).collect();
        if let ([user], 1) = (&users[..], dag.use_count(found)) {
            let all = (0..dag.node(node).values.len() as u8)
                .all(|res| dag.users(SDValue { node: node.node, res }).all(|other| other == *user));
            if all {
                return;
            }
        }
        value = dag.get_negative(value, vt);
    }
    dag.combine_to(generic, value);
}

/// `combineX86AddSub` (the flags and generic-node parts): an `X86ISD::ADD` or
/// `SUB` whose flags nothing reads is the generic node; one whose flags are
/// read takes over the generic `add`/`sub` of the same operands, and
/// `add x, -c` is `sub x, c`, so `a >= c ? a - c : a` is one `sub` and a
/// branch where it was a `lea` and a `cmp`. (The `ADC`/`SBB` folds and the
/// `combineX86SubCmpForFlags` are not translated.)
fn combine_x86_add_sub(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    if !vt.is_integer() {
        return None;
    }
    let is_sub = dag.opcode(node) == x86isd::SUB;
    let generic = if is_sub { ISD::Sub } else { ISD::Add };
    let (lhs, rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    if !dag.has_users(SDValue { node: node.node, res: 1 }) {
        return Some(dag.get_node(generic, vt, &[lhs, rhs]));
    }
    match_generic_op(dag, generic, node, lhs, rhs, false);
    match_generic_op(dag, generic, node, rhs, lhs, is_sub);
    let mask = llrm_codegen::backend::selectiondag::fold::mask(vt.size_in_bits());
    if let Some(c) = dag.constant(rhs) {
        let negated = dag.get_constant(c.wrapping_neg() & mask, vt);
        if is_sub {
            match_generic_op(dag, ISD::Add, node, lhs, negated, false);
        } else {
            match_generic_op(dag, ISD::Sub, node, negated, lhs, true);
        }
    } else if let (Some(c), true) = (dag.constant(lhs), is_sub) {
        let negated = dag.get_constant(c.wrapping_neg() & mask, vt);
        match_generic_op(dag, ISD::Add, node, rhs, negated, true);
    }
    None
}

/// `combineUIntToFP`: `UINT_TO_FP` is custom, so the generic combine never
/// makes it a `SINT_TO_FP` when the sign bit is clear; here a `nneg` flag or a
/// known clear sign bit does, which is one `fild` of the value itself and not
/// of a 64-bit buffer holding it. A vector's sign bit is its lanes'.
fn combine_uint_to_fp(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let value = dag.operand(node, 0);
    let vt = dag.value_type(node);
    let source = dag.value_type(value);
    let bits = if source.is_vector() { source.element() } else { source }.size_in_bits();
    let non_neg = dag.node(node).flags.has(SDNodeFlags::NON_NEG)
        || llrm_codegen::backend::selectiondag::known_bits::known_bits(dag, value).zero >> (bits - 1) & 1 == 1;
    non_neg.then(|| dag.get_node(ISD::SIntToFp, vt, &[value]))
}

/// `combineUIntToFP` and `combineSIntToFP` of vector lanes under 32 bits: the
/// lanes are extended to `i32`, whose signed conversion is `cvtdq2ps`.
fn combine_narrow_lanes_to_fp(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let value = dag.operand(node, 0);
    let source = dag.value_type(value);
    if !source.is_vector() || source.element().size_in_bits() >= 32 {
        return None;
    }
    let extend = if dag.opcode(node) == ISD::SIntToFp { ISD::SignExtend } else { ISD::ZeroExtend };
    let dwords = EVT::vector(MVT::I32, source.lanes());
    let wide = dag.get_node(extend, dwords, &[value]);
    Some(dag.get_node(ISD::SIntToFp, dag.value_type(node), &[wide]))
}

/// The folds of `combineSub` that sit between `combineSubABS` and
/// `combineAddOrSubToADCOrSBB`
/// (<https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L60916>):
/// `SUB(X, ADC(Y, 0, W))` is `SBB(X, Y, W)` (`a - umax(b, 1)` is `cmp b, 1;
/// sbb`, not an `adc` into a register and a `sub`), `SUB(X, SBB(Y, Z, W))` is
/// `SUB(ADC(X, Z, W), Y)`, and `SUB(~A, ~B)` is `SUB(B, A)`.
fn combine_sub_carry(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (op0, op1) = (dag.operand(node, 0), dag.operand(node, 1));
    let vt = dag.value_type(node);
    let zero = |dag: &SelectionDAG, value: SDValue| dag.constant(value) == Some(0);
    let one_use = |dag: &SelectionDAG, value: SDValue| dag.has_one_use(value.node);
    if dag.opcode(op1) == x86isd::ADC && one_use(dag, op1) && zero(dag, dag.operand(op1, 1)) {
        let (y, flags) = (dag.operand(op1, 0), dag.operand(op1, 2));
        return Some(dag.get_node_multi(x86isd::SBB, &[vt, EVT::I32], &[op0, y, flags]));
    }
    if dag.opcode(op1) == x86isd::SBB && one_use(dag, op1) && !(zero(dag, op0) && zero(dag, dag.operand(op1, 1))) {
        let (y, z, flags) = (dag.operand(op1, 0), dag.operand(op1, 1), dag.operand(op1, 2));
        let adc = dag.get_node_multi(x86isd::ADC, &[vt, EVT::I32], &[op0, z, flags]);
        return Some(dag.get_node(ISD::Sub, vt, &[adc, y]));
    }
    let not_of = |dag: &SelectionDAG, value: SDValue| -> Option<SDValue> {
        let all_ones = llrm_codegen::backend::selectiondag::fold::mask(dag.value_type(value).size_in_bits());
        (dag.opcode(value) == ISD::Xor && dag.constant(dag.operand(value, 1)) == Some(all_ones) && one_use(dag, value))
            .then(|| dag.operand(value, 0))
    };
    if let (Some(a), Some(b)) = (not_of(dag, op0), not_of(dag, op1)) {
        return Some(dag.get_node(ISD::Sub, vt, &[b, a]));
    }
    None
}

/// `combineSub` ([L60916][pin]): `sub C1, (xor X, C2)` is `add (xor X, ~C2),
/// C1 + 1` ([`combine_sub_xor_constant`]), the `SUB(X, ADC(Y,0,W))`,
/// `SUB(X, SBB(Y,Z,W))` and `~A - ~B` folds ([`combine_sub_carry`]),
/// `combineAddOrSubToADCOrSBB` ([`super::x86_carry`]), then `combineSubSetcc`.
///
/// DEVIATE SD448: where `lea_adds`, [`combine_masked_xor_difference`] runs
/// before the pin's first fold, not after it as the pin has no such fold: for a
/// low-bit mask the pin's `xor`+`add` is two instructions where it is one.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L60916
fn combine_sub(
    dag: &mut SelectionDAG,
    node: SDValue,
    lea_adds: bool,
) -> Option<SDValue> {
    lea_adds
        .then(|| combine_masked_xor_difference(dag, node))
        .flatten()
        .or_else(|| combine_sub_xor_constant(dag, node))
        .or_else(|| combine_sub_carry(dag, node))
        .or_else(|| super::x86_carry::add_or_sub_node_to_adc_or_sbb(dag, node))
        .or_else(|| combine_sub_setcc(dag, node))
}

/// The first fold of `combineSub`: x86 cannot encode an immediate left side of
/// a `sub`, so `sub C1, (xor X, C2)` (the `xor` used once, `C1` not zero: that
/// is a `neg`) becomes `add (xor X, ~C2), C1 + 1`, which saves a register.
/// `100 - (n ^ 0xF0)` is then `(n ^ -241) + 101`.
fn combine_sub_xor_constant(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let (minuend, xor) = (dag.operand(node, 0), dag.operand(node, 1));
    let c1 = dag.constant(minuend).filter(|&c| c != 0 && !dag.is_opaque(minuend))?;
    if dag.opcode(xor) != ISD::Xor || !dag.has_one_use(xor.node) {
        return None;
    }
    let mask = dag.operand(xor, 1);
    let c2 = dag.constant(mask).filter(|_| !dag.is_opaque(mask))?;
    let bits = llrm_codegen::backend::selectiondag::fold::mask(vt.size_in_bits());
    let inverted = dag.get_constant(!c2 & bits, vt);
    let new_xor = dag.get_node(ISD::Xor, vt, &[dag.operand(xor, 0), inverted]);
    let bumped = dag.get_constant(c1.wrapping_add(1) & bits, vt);
    Some(dag.get_node(ISD::Add, vt, &[new_xor, bumped]))
}

/// DEVIATE SD448 (owner x87, exit 2027-03-24, checked 2026-12-24; recheck at
/// every pin bump, dropped where the pin has the fold): `sub C, (xor X, M)` is
/// `add X, C - M` when `M` is a low-bit mask and `X` has no bits above it, so
/// the `xor` is `M - X`. `__floatsisf`'s shift amount `26 - (n ^ 31)` is `n -
/// 5`: one `lea` where the `sub` took `mov cl, 26; sub cl, bl`. The pin has no
/// such fold, and its `convertToThreeAddressWithLEA` takes no 8-bit add on
/// 32-bit targets (TA-10). Off: one instruction more (`xor; neg` for `dec`) in
/// one of the 126 host BASIC modules at -O1 to -O3, m32 and m64; C corpus,
/// bench and 81 kernels identical.
/// `__floatsisf` no longer reaches it (its 8-bit `sub` stays). Where the
/// target has no three-address add (m16) the `add` needs a copy and is a byte
/// longer, so it is not made there.
fn combine_masked_xor_difference(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let (minuend, xor) = (dag.operand(node, 0), dag.operand(node, 1));
    let c = dag.constant(minuend)?;
    if dag.opcode(xor) != ISD::Xor {
        return None;
    }
    let (x, m) = (dag.operand(xor, 0), dag.constant(dag.operand(xor, 1))?);
    if m == 0 || m & m.wrapping_add(1) != 0 {
        return None;
    }
    let mask = llrm_codegen::backend::selectiondag::fold::mask(vt.size_in_bits());
    if (m | llrm_codegen::backend::selectiondag::known_bits::known_bits(dag, x).zero) & mask != mask {
        return None;
    }
    let delta = dag.get_constant(c.wrapping_sub(m) & mask, vt);
    Some(dag.get_node(ISD::Add, vt, &[x, delta]))
}

/// `combineSubSetcc` ([L60838][pin]): `sub C, zext(setcc)` is
/// `zext(setcc inverted) + (C - 1)` for a nonzero `C` (`2 - (a < b)` is
/// `(a >= b) + 1`: a `setge` and an `inc`, not a load of the constant and a
/// `sub`).
///
/// DEVIATE SW1 (owner x86, exit 2027-03-10, row SW1; rechecked 2026-12-10): at
/// `i8` the setcc is the operand itself, with no `zext` for the pin's match to
/// see (`c ? 5 : 6` is `setl cl; mov al, 6; sub al, cl`). The inverted form is
/// `setge al; add al, 5`: m64 -Os select_of_constants 12987 B with the old
/// selector against 14506. Exit: the pin matches it, or the sweep shows a
/// cell larger.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L60838
fn combine_sub_setcc(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (op0, op1) = (dag.operand(node, 0), dag.operand(node, 1));
    let vt = dag.value_type(node);
    let constant = dag.constant(op0).filter(|c| *c != 0)?;
    let bare = vt == EVT::I8 && dag.opcode(op1) == x86isd::SETCC;
    if !bare && (dag.opcode(op1) != ISD::ZeroExtend || !dag.has_one_use(op1.node)) {
        return None;
    }
    let setcc = if bare { op1 } else { dag.operand(op1, 0) };
    if dag.opcode(setcc) != x86isd::SETCC || !dag.has_one_use(setcc.node) {
        return None;
    }
    let code = dag.constant(dag.operand(setcc, 0))?;
    let opposite = cond_code(dag, code ^ 1);
    let inverted = dag.get_node(x86isd::SETCC, EVT::I8, &[opposite, dag.operand(setcc, 1)]);
    let widened = if bare { inverted } else { dag.get_node(ISD::ZeroExtend, vt, &[inverted]) };
    let adjusted = dag.get_constant(constant.wrapping_sub(1), vt);
    Some(dag.get_node(ISD::Add, vt, &[widened, adjusted]))
}

/// `combineSelectOfTwoConstants` ([L48675][pin]): an `i1` select between two
/// constants whose difference is a power of two, or 3, 5, 9 at `i32`/`i64`, is
/// the condition widened, multiplied by the difference and added to the false
/// constant: `c ? 48 : 32` is `zext(c) * 16 + 32` (`setl; shl 4; or 32`),
/// where the `cmov` of two `mov`s was both larger and slower. `is64` is
/// whether `i64` is legal.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L48675
fn combine_select_of_two_constants(
    dag: &mut SelectionDAG,
    node: SDValue,
    is64: bool,
) -> Option<SDValue> {
    let (mut cond, then, other) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    let (mut true_c, mut false_c) = (dag.constant(then)?, dag.constant(other)?);
    let vt = dag.value_type(node);
    // Not "crazy integer types", and the condition is `i1`.
    if !(vt == EVT::I8 || vt == EVT::I16 || vt == EVT::I32 || (vt == EVT::I64 && is64))
        || dag.value_type(cond) != EVT::I1
    {
        return None;
    }
    let bits = vt.size_in_bits();
    let mask = llrm_codegen::backend::selectiondag::fold::mask(bits);
    let signed = |value: u128| -> i128 {
        let shift = 128 - bits;
        ((value << shift) as i128) >> shift
    };
    let (true_value, false_value) = (signed(true_c & mask), signed(false_c & mask));
    // `(X == 0) ? Y : -1` has a better lowering with `sbb`.
    if (true_c & mask == mask || false_c & mask == mask) && dag.opcode(cond) == ISD::SetCC {
        let zero = dag.constant(dag.operand(cond, 1)) == Some(0);
        let NodeData::CondCode(code) = dag.node(dag.operand(cond, 2)).data else { return None };
        if zero && matches!(code, CondCode::SetEq | CondCode::SetNe) {
            return None;
        }
    }
    let difference = true_value.checked_sub(false_value)?;
    if !(-(1i128 << (bits - 1))..(1i128 << (bits - 1))).contains(&difference) {
        return None;
    }
    let absolute = difference.unsigned_abs();
    if !(absolute.is_power_of_two() || ((vt == EVT::I32 || vt == EVT::I64) && matches!(absolute, 3 | 5 | 9))) {
        return None;
    }
    // A positive multiplier shifts or `lea`s; the `not` folds into the compare.
    let mut false_op = other;
    if true_value < false_value {
        cond = dag.get_not(cond, EVT::I1);
        std::mem::swap(&mut true_c, &mut false_c);
        false_op = then;
    }
    let mut result = dag.get_node(ISD::ZeroExtend, vt, &[cond]);
    if absolute != 1 {
        let scale = dag.get_constant(absolute, vt);
        result = dag.get_node(ISD::Mul, vt, &[result, scale]);
    }
    if false_c & mask != 0 {
        result = dag.get_node(ISD::Add, vt, &[result, false_op]);
    }
    Some(result)
}

/// `combineCMov`, up to the constant selects: `cmov x, x` is `x`; a select
/// between two integer constants becomes the condition, widened, shifted,
/// added to or scaled: `c ? 8 : 0` is `zext(setcc) << 3`, `c ? k+1 : k` is
/// `zext(setcc) + k`, and a difference of 2, 3, 4, 5, 8 or 9 (one `lea`) is
/// `zext(setcc) * d + k`. (`combineSetCCEFLAGS`, the `x == c` register form,
/// the `adc` form and the double `cmov` are not translated, SD200.)
fn combine_cmov(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let (mut false_op, mut true_op) = (dag.operand(node, 0), dag.operand(node, 1));
    let mut code = dag.constant(dag.operand(node, 2))?;
    let flags = dag.operand(node, 3);
    if true_op == false_op {
        return Some(true_op);
    }
    // The flags of a boolean test are the inner compare's.
    if let Some((flags, simpler)) = check_bool_test(dag, flags, code) {
        let simpler = cond_code(dag, simpler);
        return Some(dag.get_node(x86isd::CMOV, vt, &[false_op, true_op, simpler, flags]));
    }
    // `(cmov 1, T, uge, (sub T, 2))` is `T + (T < 1)`: `adc T, 0` on the carry
    // of `sub T, 1` (X86ISelLowering.cpp#L50411, the `umax(x, 1)` the
    // soft-float runtime builds its exponents with).
    if code == cond::AE
        && dag.constant(false_op) == Some(1)
        && dag.opcode(flags) == x86isd::SUB
        && dag.has_one_use(flags.node)
    {
        let mut tested = dag.operand(flags, 0);
        if dag.opcode(tested) == ISD::Truncate {
            tested = dag.operand(tested, 0);
        }
        if tested == true_op && dag.constant(dag.operand(flags, 1)) == Some(2) {
            let cond_vt = dag.value_type(dag.operand(flags, 0));
            let one = dag.get_constant(1, cond_vt);
            let sub = dag.get_node_multi(x86isd::SUB, &[cond_vt, EVT::I32], &[dag.operand(flags, 0), one]);
            let zero = dag.get_constant(0, vt);
            return Some(dag.get_node_multi(
                x86isd::ADC,
                &[vt, EVT::I32],
                &[true_op, zero, SDValue { node: sub.node, res: 1 }],
            ));
        }
    }
    let (Some(mut true_c), Some(mut false_c)) = (dag.constant(true_op), dag.constant(false_op)) else { return None };
    if !vt.is_integer() {
        return None;
    }
    // The true value is the larger one.
    if true_c < false_c {
        code ^= 1;
        std::mem::swap(&mut true_c, &mut false_c);
        std::mem::swap(&mut true_op, &mut false_op);
    }
    let mask = llrm_codegen::backend::selectiondag::fold::mask(vt.size_in_bits());
    let difference = true_c.wrapping_sub(false_c) & mask;
    let widened = |dag: &mut SelectionDAG| {
        let code = cond_code(dag, code);
        let test = dag.get_node(x86isd::SETCC, EVT::I8, &[code, flags]);
        if vt == EVT::I8 { test } else { dag.get_node(ISD::ZeroExtend, vt, &[test]) }
    };
    if false_c == 0 && true_c.is_power_of_two() {
        let test = widened(dag);
        let by = dag.get_constant(u128::from(true_c.trailing_zeros()), EVT::I8);
        return Some(dag.get_node(ISD::Shl, vt, &[test, by]));
    }
    if false_c + 1 == true_c {
        let test = widened(dag);
        return Some(dag.get_node(ISD::Add, vt, &[test, false_op]));
    }
    if vt == EVT::I32 && matches!(difference, 1 | 2 | 3 | 4 | 5 | 8 | 9) {
        let mut result = widened(dag);
        if difference != 1 {
            let scale = dag.get_constant(difference, vt);
            result = dag.get_node(ISD::Mul, vt, &[result, scale]);
        }
        if false_c != 0 {
            result = dag.get_node(ISD::Add, vt, &[result, false_op]);
        }
        return Some(result);
    }
    None
}

/// `getGlobalWrapperKind`: a symbol is addressed from `%rip` in 64-bit
/// position-independent code (small code model), the absolute `Wrapper`
/// elsewhere.
pub(super) fn wrapper_kind(
    dag: &SelectionDAG,
    vt: EVT,
) -> ISD {
    if vt == EVT::I64 && !dag.config().absolute_symbols { x86isd::WRAPPER_RIP } else { x86isd::WRAPPER }
}

/// `LowerGlobalOrExternal` for a static, non-PIC global: `Wrapper
/// (TargetGlobalAddress sym+offset)`. A non-negative offset folds into the
/// symbol; a negative one is added after.
fn lower_global_address(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let NodeData::Global { symbol, offset } = dag.node(node).data else { return None };
    let vt = dag.value_type(node);
    // `classifyGlobalReference`: a symbol that is not `dso_local` in position
    // independent 64-bit code is `MO_GOTPCREL`; `LowerGlobalOrExternal` then
    // loads its address from the GOT and adds the offset after (no folding).
    if vt == EVT::I64
        && !dag.config().absolute_symbols
        && !dag.local_symbols.get(symbol as usize).copied().unwrap_or(true)
    {
        let target = dag.intern(
            ISD::TargetGlobalAddress,
            &[vt],
            &[],
            SDNodeFlags::default(),
            NodeData::Global { symbol, offset: 0 },
        );
        let entry = dag.get_node(x86isd::WRAPPER_RIP, vt, &[target]);
        let info =
            MemInfo { mem_vt: vt, align: 8, volatile: false, base: MemBase::Got, ext: None, space: 0, ordering: None };
        let root = dag.entry_node();
        let load = dag.get_load(vt, root, entry, info);
        dag.invariant_loads.insert(load.node);
        dag.got_loads.insert(load.node);
        return Some(if offset == 0 {
            load
        } else {
            let delta = dag.get_constant(offset as u128, vt);
            dag.get_node(ISD::Add, vt, &[load, delta])
        });
    }
    let (folded, rest) = if offset >= 0 && offset <= i64::from(i32::MAX) { (offset, 0) } else { (0, offset) };
    let target = dag.intern(
        ISD::TargetGlobalAddress,
        &[vt],
        &[],
        SDNodeFlags::default(),
        NodeData::Global { symbol, offset: folded },
    );
    let wrapped = dag.get_node(wrapper_kind(dag, vt), vt, &[target]);
    Some(if rest == 0 {
        wrapped
    } else {
        let delta = dag.get_constant(rest as u128, vt);
        dag.get_node(ISD::Add, vt, &[wrapped, delta])
    })
}

/// `LowerConstantPool`: `Wrapper (TargetConstantPool)`.
fn lower_constant_pool(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let NodeData::PoolIndex(index, offset) = dag.node(node).data else { return None };
    let vt = dag.value_type(node);
    let target =
        dag.intern(ISD::TargetConstantPool, &[vt], &[], SDNodeFlags::default(), NodeData::PoolIndex(index, offset));
    Some(dag.get_node(wrapper_kind(dag, vt), vt, &[target]))
}

/// `LowerJumpTable`: `Wrapper (TargetJumpTable)`.
fn lower_jump_table(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let NodeData::JumpTable(index) = dag.node(node).data else { return None };
    let vt = dag.value_type(node);
    let target = dag.intern(ISD::TargetJumpTable, &[vt], &[], SDNodeFlags::default(), NodeData::JumpTable(index));
    Some(dag.get_node(wrapper_kind(dag, vt), vt, &[target]))
}

/// `LowerXALUO`: the flags of `X86ISD::ADD`/`SUB`/`UMUL`/`SMUL`, and the
/// overflow as a `setcc` of them (`B` for the unsigned add and subtract, `E`
/// for an add of one, `O` for the rest), merged with the result.
fn lower_xalu(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> SDValue {
    let (lhs, rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    let vt = dag.value_type(node);
    let (opcode, code) = match dag.opcode(node) {
        ISD::UAddO => (x86isd::ADD, if dag.constant(rhs) == Some(1) { cond::E } else { cond::B }),
        ISD::USubO => (x86isd::SUB, cond::B),
        ISD::SAddO => (x86isd::ADD, cond::O),
        ISD::SSubO => (x86isd::SUB, cond::O),
        ISD::UMulO => (x86isd::UMUL, cond::B),
        _ => (x86isd::SMUL, cond::B),
    };
    let value = dag.get_node_multi(opcode, &[vt, EVT::I32], &[lhs, rhs]);
    let flags = SDValue { node: value.node, res: 1 };
    let code = cond_code(dag, code);
    let overflow = dag.get_node(x86isd::SETCC, EVT::I8, &[code, flags]);
    dag.get_node_multi(ISD::MergeValues, &[vt, EVT::I8], &[value, overflow])
}

/// `LowerADDSUBO_CARRY`: the carry in is put into the flags (`carry + -1`),
/// then `ADC`/`SBB` add or subtract it; the carry out is `B` of its flags
/// (`O` for the signed forms).
fn lower_addsub_carry(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> SDValue {
    let (lhs, rhs, carry) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    let vt = dag.value_type(node);
    let carry_vt = dag.value_type(carry);
    let ones = dag.get_all_ones_constant(carry_vt);
    let set_carry = dag.get_node_multi(x86isd::ADD, &[carry_vt, EVT::I32], &[carry, ones]);
    let flags_in = SDValue { node: set_carry.node, res: 1 };
    let kind = dag.opcode(node);
    let opcode = if matches!(kind, ISD::UAddOCarry | ISD::SAddOCarry) { x86isd::ADC } else { x86isd::SBB };
    let sum = dag.get_node_multi(opcode, &[vt, EVT::I32], &[lhs, rhs, flags_in]);
    let flags = SDValue { node: sum.node, res: 1 };
    let signed = matches!(kind, ISD::SAddOCarry | ISD::SSubOCarry);
    let code = cond_code(dag, if signed { cond::O } else { cond::B });
    let carry_out = dag.get_node(x86isd::SETCC, EVT::I8, &[code, flags]);
    dag.get_node_multi(ISD::MergeValues, &[vt, EVT::I8], &[sum, carry_out])
}

/// `LowerSETCCCARRY`: the carry in is put into the flags (`carry + -1`), the
/// high halves are subtracted with it (`SBB`), and the condition is read from
/// the flags.
fn lower_setcc_carry(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> SDValue {
    let (lhs, rhs, carry) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    let NodeData::CondCode(cc) = dag.node(dag.operand(node, 3)).data else { unreachable!("a SETCCCARRY condition") };
    // `TranslateIntegerX86CC` has no constant rewrites: a stand-in that is
    // no constant keeps `translate_cc` from making any.
    let mut plain = carry;
    let x86_cc = translate_cc(dag, cc, &mut plain);
    let code = cond_code(dag, x86_cc);
    let carry_vt = dag.value_type(carry);
    let ones = dag.get_all_ones_constant(carry_vt);
    let set_carry = dag.get_node_multi(x86isd::ADD, &[carry_vt, EVT::I32], &[carry, ones]);
    let flags_in = SDValue { node: set_carry.node, res: 1 };
    let vt = dag.value_type(lhs);
    let sub = dag.get_node_multi(x86isd::SBB, &[vt, EVT::I32], &[lhs, rhs, flags_in]);
    let flags = SDValue { node: sub.node, res: 1 };
    dag.get_node(x86isd::SETCC, EVT::I8, &[code, flags])
}

/// The two halves of `expandFP_TO_UINT` for an `i64`: `value` less 2^63 when it
/// is at least that, and the sign bit (`1 << 63`) to put back when it was.
fn unsigned_fixup_operands(
    dag: &mut SelectionDAG,
    value: SDValue,
    float: MVT,
) -> (SDValue, SDValue) {
    let value_vt = dag.value_type(value);
    // 2^63, the first value that does not fit a signed `i64`.
    let threshold = match float {
        MVT::F32 => 0x5F00_0000u128,
        MVT::F64 => 0x43E0_0000_0000_0000,
        _ => (0x403Eu128 << 64) | (1u128 << 63),
    };
    let threshold = dag.get_constant_fp(threshold, value_vt);
    let at_least = dag.get_setcc(EVT::I8, value, threshold, CondCode::SetGe);
    let wide = dag.get_node(ISD::ZeroExtend, EVT::I64, &[at_least]);
    let sixty_three = dag.get_constant(63, EVT::I8);
    let adjust = dag.get_node(ISD::Shl, EVT::I64, &[wide, sixty_three]);
    let zero = dag.get_constant_fp(0, value_vt);
    let offset = dag.get_select(value_vt, at_least, threshold, zero);
    (dag.get_node(ISD::FSub, value_vt, &[value, offset]), adjust)
}

/// `LowerFP_TO_INT` for an unsigned `i64` at m64 or `i32` at m32 from an SSE
/// float (non-strict): `cvttss2si`/`cvttsd2si` of the value (`small`) and of
/// the value less 2^63 or 2^31 (`big`). The instruction gives the sign bit
/// for a value it cannot hold, so `small >> 63` is all ones exactly when
/// `big` is the answer, and the result is `small | (big & that)` -- no
/// compare, no branch.
/// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L22414-L22449>
/// The pin lays the float in a vector first (`SCALAR_TO_VECTOR`) for
/// `X86ISD::CVTTS2SI`; here it is `FP_TO_SINT`, which selects the same
/// `cvttsd2si` (the convention of `llrm-dagisel`'s `x86_fplogic`).
fn small_and_big(
    dag: &mut SelectionDAG,
    value: SDValue,
    float: MVT,
    result: EVT,
) -> SDValue {
    let value_vt = dag.value_type(value);
    let bits: u128 = if result == EVT::I64 { 64 } else { 32 };
    // `UINT_TO_FP(1 << (bits - 1))` in the source type.
    let offset = match (float, bits) {
        (MVT::F32, 64) => 0x5F00_0000u128,
        (MVT::F64, 64) => 0x43E0_0000_0000_0000,
        (MVT::F32, _) => 0x4F00_0000,
        _ => 0x41E0_0000_0000_0000,
    };
    let offset = dag.get_constant_fp(offset, value_vt);
    let small = dag.get_node(ISD::FpToSInt, result, &[value]);
    let reduced = dag.get_node(ISD::FSub, value_vt, &[value, offset]);
    let big = dag.get_node(ISD::FpToSInt, result, &[reduced]);
    let shift = dag.get_constant(bits - 1, EVT::I8);
    let overflown = dag.get_node(ISD::Sra, result, &[small, shift]);
    let kept = dag.get_node(ISD::And, result, &[big, overflown]);
    dag.get_node(ISD::Or, result, &[small, kept])
}

/// `FP_TO_INTHelper` for the x87: `fist` of the value to a stack slot of the
/// result's size, then a load of it. An unsigned `i32` goes through an `i64`
/// slot; an unsigned `i64` subtracts 2^63 from a value at or above it and
/// flips the sign bit of the result back.
fn lower_fp_to_int(
    dag: &mut SelectionDAG,
    node: SDValue,
    sse2: bool,
) -> Option<SDValue> {
    let signed = dag.opcode(node) == ISD::FpToSInt;
    let result_vt = dag.value_type(node);
    let mut value = dag.operand(node, 0);
    let value_vt = dag.value_type(value);
    // `isLegalConversion` (L20604): `cvttps2dq`, signed `v4i32` on SSE2.
    if signed && sse2 && value_vt == EVT::Simple(MVT::V4F32) && result_vt == EVT::Simple(MVT::V4I32) {
        return Some(node);
    }
    let EVT::Simple(float @ (MVT::F32 | MVT::F64 | MVT::F80)) = value_vt else { return None };
    if sse2 && matches!(float, MVT::F32 | MVT::F64) {
        // `cvttss2si`/`cvttsd2si` truncate to i32 (and i64 at m64); the other
        // widths convert through the next one up.
        let pointer = dag.config().pointer;
        if !signed && matches!(
            (result_vt, pointer),
            (EVT::I64, EVT::I64) | (EVT::I32, EVT::I32)
        ) {
            return Some(small_and_big(dag, value, float, result_vt));
        }
        let via = match (signed, result_vt) {
            (true, EVT::I32) => return Some(node),
            (true, EVT::I64) if pointer == EVT::I64 => return Some(node),
            (true, _) => Some(EVT::I32),
            (false, EVT::I64) => None,
            (false, _) if pointer == EVT::I64 => Some(EVT::I64),
            (false, _) => None,
        };
        if let Some(via) = via {
            let wide = dag.get_node(ISD::FpToSInt, via, &[value]);
            return Some(dag.get_node(ISD::Truncate, result_vt, &[wide]));
        }
    }
    let unsigned_fixup = !signed && result_vt == EVT::I64;
    let stored_vt = if !signed && result_vt != EVT::I64 { EVT::I64 } else { result_vt };
    let size = stored_vt.size_in_bits() / 8;
    let index = dag.create_stack_temporary(size, size);
    let slot = dag.get_frame_index(dag.config().pointer, index);
    let chain = dag.entry_node();
    let mut adjust = None;
    if unsigned_fixup {
        let (shifted, flip) = unsigned_fixup_operands(dag, value, float);
        value = shifted;
        adjust = Some(flip);
    }
    let info = MemInfo {
        mem_vt: stored_vt,
        align: size,
        volatile: false,
        base: MemBase::Stack(index),
        ext: None,
        space: 0,
        ordering: None,
    };
    let fist = dag.intern(
        x86isd::FP_TO_INT_IN_MEM,
        &[EVT::OTHER],
        &[chain, value, slot],
        SDNodeFlags::default(),
        NodeData::Mem(info),
    );
    let load_info = MemInfo { mem_vt: result_vt, ..info };
    let mut result = dag.get_load(result_vt, fist, slot, load_info);
    if let Some(adjust) = adjust {
        result = dag.get_node(ISD::Xor, EVT::I64, &[result, adjust]);
    }
    Some(result)
}

/// `LRINT_LLRINTHelper` for the x87: `fist` of the value, in the current
/// rounding mode, to a stack slot of the result's size, then a load of it.
fn lower_lrint(
    dag: &mut SelectionDAG,
    node: SDValue,
    sse2: bool,
) -> Option<SDValue> {
    let result_vt = dag.value_type(node);
    let value = dag.operand(node, 0);
    let float = dag.value_type(value);
    // L22543: a value in an SSE register is selected as is (`cvtsd2si`).
    if sse2 && matches!(float, EVT::Simple(MVT::F32 | MVT::F64)) {
        return Some(node);
    }
    let EVT::Simple(MVT::F32 | MVT::F64 | MVT::F80) = float else { return None };
    let size = result_vt.size_in_bits() / 8;
    let index = dag.create_stack_temporary(size, size);
    let slot = dag.get_frame_index(dag.config().pointer, index);
    let chain = dag.entry_node();
    let info = MemInfo {
        mem_vt: result_vt,
        align: size,
        volatile: false,
        base: MemBase::Stack(index),
        ext: None,
        space: 0,
        ordering: None,
    };
    let fist =
        dag.intern(x86isd::FIST, &[EVT::OTHER], &[chain, value, slot], SDNodeFlags::default(), NodeData::Mem(info));
    Some(dag.get_load(result_vt, fist, slot, info))
}

/// `x * 2**n` of a value the x87 holds: `fscale`, with `n` through `fild`.
///
/// DEVIATE FLDEXP-X87 (owner x87, exit 2027-03-13, or when the pin selects
/// `fscale`): the pin calls `ldexp`. gcc's `ldexpxf3_i387` with
/// `-funsafe-math-optimizations`. The node sets no `errno`; the result is an
/// `f80` until it is stored, as that of any x87 operation is.
fn lower_fldexp(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> SDValue {
    let (value, exponent) = (dag.operand(node, 0), dag.operand(node, 1));
    // Converted here and not by a `SINT_TO_FP`: `node` would still read the
    // exponent beside it, and its load would not be the `fild`'s.
    let exponent = fild_of_int(dag, EVT::Simple(MVT::F80), exponent);
    dag.get_node(x86isd::LLRM_FSCALE, dag.value_type(node), &[value, exponent])
}

/// `BuildFILD` without SSE: `fild` of the `src_vt` integer at `slot`.
fn build_fild(
    dag: &mut SelectionDAG,
    dst: EVT,
    src_vt: EVT,
    chain: SDValue,
    slot: SDValue,
    info: MemInfo,
) -> SDValue {
    let info = MemInfo { mem_vt: src_vt, ..info };
    dag.intern(x86isd::FILD, &[dst, EVT::OTHER], &[chain, slot], SDNodeFlags::default(), NodeData::Mem(info))
}

/// The access of a whole stack temporary.
fn stack_info(
    index: i32,
    vt: EVT,
    size: u32,
) -> MemInfo {
    MemInfo {
        mem_vt: vt,
        align: size,
        volatile: false,
        base: MemBase::Stack(index),
        ext: None,
        space: 0,
        ordering: None,
    }
}

/// The integer `src` stored to a stack slot and `fild`ed.
fn fild_through_slot(
    dag: &mut SelectionDAG,
    dst: EVT,
    src: SDValue,
) -> SDValue {
    let src_vt = dag.value_type(src);
    let size = src_vt.size_in_bits() / 8;
    let index = dag.create_stack_temporary(size, size);
    let slot = dag.get_frame_index(dag.config().pointer, index);
    let info = stack_info(index, src_vt, size);
    let stored = dag.get_store(dag.entry_node(), src, slot, info);
    build_fild(dag, dst, src_vt, stored, slot, info)
}

/// The signed integer `src`, read by one node, as the x87 float `dst`.
///
/// DEVIATE SD332 (exit: the pin gains it; re-check at each pin bump): a
/// plain one-use load of an `i16` or `i32` is `fild`ed from its own
/// address, as combineSIntToFP does for `i64` only. The stack slot's store
/// and reload are gone and `fimul`/`fiadd` read the operand in place.
fn fild_of_int(
    dag: &mut SelectionDAG,
    dst: EVT,
    src: SDValue,
) -> SDValue {
    let src_vt = dag.value_type(src);
    if matches!(src_vt, EVT::I16 | EVT::I32)
        && is_non_ext_load(dag, src)
        && dag.users(src).count() == 1
        && let NodeData::Mem(info) = dag.node(src).data
        && !info.volatile
        && info.ordering.is_none()
        && info.mem_vt == src_vt
    {
        let (load_chain, address) = (dag.operand(src, 0), dag.operand(src, 1));
        let fild = build_fild(dag, dst, src_vt, load_chain, address, info);
        dag.replace_all_uses_with(SDValue { node: src.node, res: 1 }, SDValue { node: fild.node, res: 1 });
        return fild;
    }
    fild_through_slot(dag, dst, src)
}

/// `LowerSINT_TO_FP` and `LowerUINT_TO_FP` for the x87: the integer stored to
/// a stack slot and `fild`ed. An unsigned `i32` is stored with a zero high
/// dword and `fild`ed as an `i64`; an unsigned `i64` is `fild`ed signed and
/// 2^64 is added when the sign was set (the constant pool's fudge).
fn lower_int_to_fp(
    dag: &mut SelectionDAG,
    node: SDValue,
    sse2: bool,
) -> Option<SDValue> {
    let signed = dag.opcode(node) == ISD::SIntToFp;
    let dst = dag.value_type(node);
    let src = dag.operand(node, 0);
    let src_vt = dag.value_type(src);
    // `LowerSINT_TO_FP`: `v2i32` to `v2f64` is `cvtdq2pd` of the lanes widened
    // with undef.
    if signed && dst == EVT::Simple(MVT::V2F64) && src_vt == EVT::Simple(MVT::V2I32) {
        let pad = dag.get_undef(src_vt);
        let wide = dag.get_node(ISD::ConcatVectors, EVT::Simple(MVT::V4I32), &[src, pad]);
        return Some(dag.get_node(x86isd::CVTSI2P, dst, &[wide]));
    }
    // `lowerUINT_TO_FP_v2i32` (no AVX-512): the lanes zero-extended to `i64`
    // and OR-ed into the mantissa of 2^52, less 2^52. A clear sign bit is
    // the signed `cvtdq2pd`, as `v4i32` below.
    if !signed && dst == EVT::Simple(MVT::V2F64) && src_vt == EVT::Simple(MVT::V2I32) {
        if combine_uint_to_fp(dag, node).is_some() {
            return Some(dag.get_node(ISD::SIntToFp, dst, &[src]));
        }
        let wide = dag.get_node(ISD::ZeroExtend, EVT::Simple(MVT::V2I64), &[src]);
        let bias = dag.get_constant_fp(0x4330_0000_0000_0000, EVT::Simple(MVT::F64));
        let bias = dag.get_splat_build_vector(dst, bias);
        let bits = dag.get_node(ISD::BitCast, EVT::Simple(MVT::V2I64), &[bias]);
        let or = dag.get_node(ISD::Or, EVT::Simple(MVT::V2I64), &[wide, bits]);
        let or = dag.get_node(ISD::BitCast, dst, &[or]);
        return Some(dag.get_node(ISD::FSub, dst, &[or, bias]));
    }
    // `LowerUINT_TO_FP` of `v4i32` to `v4f32` (no AVX-512): a clear sign bit is
    // `cvtdq2ps`; otherwise `lowerUINT_TO_FP_vXi32`: each 16-bit half is
    // the mantissa of a float under a fixed exponent (0x4b000000 is 2^23,
    // 0x53000000 is 2^39), the high half less 2^39 + 2^23, added to the low.
    if !signed && dst == EVT::Simple(MVT::V4F32) && src_vt == EVT::Simple(MVT::V4I32) {
        if combine_uint_to_fp(dag, node).is_some() {
            return Some(dag.get_node(ISD::SIntToFp, dst, &[src]));
        }
        let int = EVT::Simple(MVT::V4I32);
        let lane = |dag: &mut SelectionDAG, bits: u32| {
            let one = dag.get_constant(u128::from(bits), EVT::I32);
            dag.get_splat_build_vector(int, one)
        };
        let (low_mask, low_bias, high_bias) = (lane(dag, 0xffff), lane(dag, 0x4b00_0000), lane(dag, 0x5300_0000));
        let sixteen = lane(dag, 16);
        let low = dag.get_node(ISD::And, int, &[src, low_mask]);
        let low = dag.get_node(ISD::Or, int, &[low, low_bias]);
        let high = dag.get_node(ISD::Srl, int, &[src, sixteen]);
        let high = dag.get_node(ISD::Or, int, &[high, high_bias]);
        let fudge = lane(dag, (-(f32::from_bits(0x5300_0000) + f32::from_bits(0x4b00_0000))).to_bits());
        let (low, high) = (dag.get_node(ISD::BitCast, dst, &[low]), dag.get_node(ISD::BitCast, dst, &[high]));
        let fudge = dag.get_node(ISD::BitCast, dst, &[fudge]);
        let high = dag.get_node(ISD::FAdd, dst, &[high, fudge]);
        return Some(dag.get_node(ISD::FAdd, dst, &[low, high]));
    }
    if !matches!(dst, EVT::Simple(MVT::F32 | MVT::F64 | MVT::F80)) || !src_vt.is_integer() {
        return None;
    }
    // The combiner leaves a custom `UINT_TO_FP` alone, so `LowerUINT_TO_FP`
    // makes it signed itself when the sign bit is known clear: an `i16`
    // promoted by zero extension is one `fild` of a dword.
    if !signed && combine_uint_to_fp(dag, node).is_some() {
        return Some(dag.get_node(ISD::SIntToFp, dst, &[src]));
    }
    let pointer = dag.config().pointer;
    if sse2 && matches!(dst, EVT::Simple(MVT::F32 | MVT::F64)) {
        let in_reg = |bits| src_vt.size_in_bits() == bits;
        if signed && (in_reg(32) || (in_reg(64) && pointer == EVT::I64)) {
            return Some(node);
        }
        if signed && in_reg(16) {
            let wide = dag.get_node(ISD::SignExtend, EVT::I32, &[src]);
            return Some(dag.get_node(ISD::SIntToFp, dst, &[wide]));
        }
        if !signed && in_reg(32) && pointer == EVT::I64 {
            let wide = dag.get_node(ISD::ZeroExtend, EVT::I64, &[src]);
            return Some(dag.get_node(ISD::SIntToFp, dst, &[wide]));
        }
        // `LowerUINT_TO_FP`: a 64-bit `u64` to `f32` or `f64` is `Expand`
        // (`return SDValue()`), the legalizer's signed convert of the halved
        // value, doubled. The x87 `fild` and its 2^64 fudge below are for the
        // targets without a signed 64-bit SSE convert (DEVIATE UITOFP-F64:
        // the pin's `f64` is an SSE2 vector sequence, see `expand_uint_to_fp`).
        if !signed && in_reg(64) && pointer == EVT::I64 {
            return None;
        }
    }
    if signed {
        return Some(fild_of_int(dag, dst, src));
    }
    if src_vt != EVT::I32 && src_vt != EVT::I64 {
        return Some(fild_through_slot(dag, dst, src));
    }
    let chain = dag.entry_node();
    let index = dag.create_stack_temporary(8, 8);
    let slot = dag.get_frame_index(pointer, index);
    let info = stack_info(index, EVT::I32, 8);
    if src_vt == EVT::I32 {
        let high_slot = {
            let four = dag.get_constant(4, pointer);
            dag.get_node(ISD::Add, pointer, &[slot, four])
        };
        let low = dag.get_store(chain, src, slot, info);
        let zero = dag.get_constant(0, EVT::I32);
        let high = dag.get_store(low, zero, high_slot, info);
        return Some(build_fild(dag, dst, EVT::I64, high, slot, info));
    }
    let info = stack_info(index, EVT::I64, 8);
    let stored = dag.get_store(chain, src, slot, info);
    let fild = build_fild(dag, EVT::Simple(MVT::F80), EVT::I64, stored, slot, info);
    let zero = dag.get_constant(0, EVT::I64);
    let sign_set = dag.get_setcc(EVT::I8, src, zero, CondCode::SetLt);
    // The fudge: 0.0f at +0 and 2^64 as a float at +4 of one pool entry.
    let fudge = dag.get_constant_pool(pointer, 0x5F80_0000_0000_0000, EVT::I64, false);
    let (zero_offset, four_offset) = (dag.get_constant(0, pointer), dag.get_constant(4, pointer));
    let offset = dag.get_select(pointer, sign_set, four_offset, zero_offset);
    let fudge_ptr = dag.get_node(ISD::Add, pointer, &[fudge, offset]);
    let NodeData::PoolIndex(entry, _) = dag.node(fudge).data else { return None };
    let fudge_info = MemInfo {
        mem_vt: EVT::Simple(MVT::F32),
        align: 8,
        volatile: false,
        base: MemBase::ConstantPool(entry),
        ext: Some(llrm_codegen::backend::selectiondag::actions::LoadExt::ExtLoad),
        space: 0,
        ordering: None,
    };
    let fudge_value = dag.get_load(EVT::Simple(MVT::F80), SDValue { node: fild.node, res: 1 }, fudge_ptr, fudge_info);
    let sum = dag.get_node(ISD::FAdd, EVT::Simple(MVT::F80), &[fild, fudge_value]);
    let rounded = if dst == EVT::Simple(MVT::F80) {
        sum
    } else {
        let flag = dag.get_constant_with(0, pointer, true, false);
        dag.get_node(ISD::FpRound, dst, &[sum, flag])
    };
    Some(rounded)
}

/// `LowerVASTART`: at 32 bits a `va_list` is a pointer, so the start is a
/// store of the first variadic argument's address through it; the SysV
/// x86-64 one is `{gp_offset, fp_offset, overflow_arg_area, reg_save_area}`.
fn lower_vastart(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let index = dag.var_args_frame_index?;
    let (chain, list) = (dag.operand(node, 0), dag.operand(node, 1));
    let pointer = dag.config().pointer;
    let base = match dag.node(list).data {
        NodeData::FrameIndex(slot) => MemBase::Stack(slot),
        _ => MemBase::Unknown,
    };
    // Win64's `va_list` is the pointer alone (`LowerWin64_VASTART`).
    if pointer != EVT::I64 || dag.var_args_save.is_none() {
        let first = dag.get_frame_index(pointer, index);
        let info = MemInfo {
            mem_vt: pointer,
            align: pointer.size_in_bits() / 8,
            volatile: false,
            base,
            ext: None,
            space: 0,
            ordering: None,
        };
        return Some(dag.get_store(chain, first, list, info));
    }
    let (save, gp_offset, fp_offset) = dag.var_args_save?;
    let mut stores = Vec::new();
    let fields: [(u128, EVT, SDValue); 4] = [
        (0, EVT::I32, dag.get_constant(u128::from(gp_offset), EVT::I32)),
        (4, EVT::I32, dag.get_constant(u128::from(fp_offset), EVT::I32)),
        (8, pointer, dag.get_frame_index(pointer, index)),
        (16, pointer, dag.get_frame_index(pointer, save)),
    ];
    for (offset, vt, value) in fields {
        // No reader of `fp_offset`: gcc's `va_list_fpr_size` of 0.
        if offset == 4 && dag.var_args_fp_unread {
            continue;
        }
        let at = dag.get_constant(offset, pointer);
        let address = dag.get_node(ISD::Add, pointer, &[list, at]);
        let info = MemInfo { mem_vt: vt, align: 4, volatile: false, base, ext: None, space: 0, ordering: None };
        stores.push(dag.get_store(chain, value, address, info));
    }
    Some(dag.get_node(ISD::TokenFactor, EVT::OTHER, &stores))
}

fn is_pow2(value: u128) -> bool {
    value != 0 && value & (value - 1) == 0
}

fn log2(value: u128) -> u128 {
    u128::from(127 - value.leading_zeros())
}

/// `X86ISD::MUL_IMM` by 3, 5 or 9: the `lea` the matcher folds it into. An
/// `i16` has no such `lea` pattern, so it is written as the add of a shift
/// (`x + (x << 1)`), which the same matcher turns into one.
fn mul_imm_node(
    dag: &mut SelectionDAG,
    x: SDValue,
    by: u128,
    vt: EVT,
) -> SDValue {
    if vt == EVT::I16 && matches!(by, 3 | 5 | 9) {
        let amount = dag.get_constant(log2(by - 1), EVT::I8);
        let shifted = dag.get_node(ISD::Shl, vt, &[x, amount]);
        return dag.get_node(ISD::Add, vt, &[x, shifted]);
    }
    let by = dag.get_constant(by, vt);
    dag.get_node(x86isd::MUL_IMM, vt, &[x, by])
}

/// `trunc v` to `narrow`, a vector built from scalars truncated lane by lane:
/// `trunc (build_vector (sext x), ..)` is `build_vector x, ..` rather than the
/// shuffles and packs of a truncate of a register (the pin's "pre-truncate
/// BUILD_VECTOR sources", [L17916][pin], which takes the lanes the target
/// truncates free).
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L17916
fn truncate_vector(
    dag: &mut SelectionDAG,
    value: SDValue,
    narrow: EVT,
) -> SDValue {
    if dag.opcode(value) == ISD::BuildVector && dag.has_one_use(value.node) {
        let lane = narrow.element();
        let lanes: Vec<SDValue> = (0..narrow.lanes() as usize)
            .map(|at| {
                let scalar = dag.operand(value, at);
                dag.get_node(ISD::Truncate, lane, &[scalar])
            })
            .collect();
        return dag.get_node(ISD::BuildVector, narrow, &lanes);
    }
    dag.get_node(ISD::Truncate, narrow, &[value])
}

/// `reduceVMULWidth` ([L50582][pin]) for `<8 x i32>`: operands that are 16 bits
/// at most are multiplied by `pmullw` and `pmulhw` (`pmulhuw` when both are
/// non-negative and 16 bits wide) and the halves are interleaved back to 32-bit
/// lanes. The SSE4.1 `pmulld` shortcut does not apply here: this target has
/// none.
///
/// DEVIATE WIDEN-MULT (owner x86-m64, exit 2027-03-10, row WIDEN-MULT): the
/// same for an `<8 x i64>` multiply of two non-constant operands with 16
/// significant bits each (`(long)a[i] * b[i]`): the product fits 32 bits, so
/// it is an `i32` multiply and a sign extension, as gcc's
/// `vect_recog_widen_mult_pattern` does; the pin keeps the `i64` multiply
/// (three `pmuludq` a pair of lanes). A constant multiplier is left to the
/// pin's folds (`visitMUL`: shifts, a clearing mask), which beat it: matmul
/// -O2 1,633 instructions a run against 1,955 narrowed. Measured 2026-12-01,
/// ours on vs off and the pin's llc on the same IR, instructions a run: dot
/// -O2 6,172 / 20,092 / 18,212; scroll -O2 29,873 / 42,746 / 48,556, -O3
/// 29,323 / 42,196 / 48,006; QB m64 -O2/-O3: 0 B, instructions 1.0000.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L50582
fn combine_vector_mul_width(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    use llrm_codegen::backend::selectiondag::known_bits::known_bits;
    let vt = dag.value_type(node);
    if vt.lanes() != 8 {
        return None;
    }
    let (a, b) = (dag.operand(node, 0), dag.operand(node, 1));
    let bits = vt.element().size_in_bits();
    if bits == 64 {
        let constant = |dag: &SelectionDAG, value: SDValue| {
            dag.opcode(value) == ISD::BuildVector
                && (0..8)
                    .all(|at| dag.constant(dag.operand(value, at)).is_some() || dag.is_undef(dag.operand(value, at)))
        };
        if constant(dag, a) || constant(dag, b) {
            return None;
        }
        let significant = |dag: &SelectionDAG, value: SDValue| 65 - num_sign_bits(dag, value);
        if significant(dag, a) + significant(dag, b) > 32 {
            return None;
        }
        let narrow = EVT::vector(MVT::I32, 8);
        let (a, b) = (truncate_vector(dag, a, narrow), truncate_vector(dag, b, narrow));
        let product = dag.get_node(ISD::Mul, narrow, &[a, b]);
        return Some(dag.get_node(ISD::SignExtend, vt, &[product]));
    }
    if bits != 32 {
        return None;
    }
    let sign_bits = [num_sign_bits(dag, a), num_sign_bits(dag, b)];
    let positive = |dag: &SelectionDAG, value: SDValue| known_bits(dag, value).zero >> 31 & 1 == 1;
    let all_positive = positive(dag, a) && positive(dag, b);
    let min_sign_bits = sign_bits[0].min(sign_bits[1]);
    // MULS8, MULU8, MULS16, MULU16.
    let (high_needed, signed, extend) = if min_sign_bits >= 25 {
        (false, true, ISD::SignExtend)
    } else if all_positive && min_sign_bits >= 24 {
        (false, false, ISD::ZeroExtend)
    } else if min_sign_bits >= 17 {
        (true, true, ISD::SignExtend)
    } else if all_positive && min_sign_bits >= 16 {
        (true, false, ISD::ZeroExtend)
    } else {
        return None;
    };
    let reduced = EVT::Simple(MVT::V8I16);
    let (a, b) = (truncate_vector(dag, a, reduced), truncate_vector(dag, b, reduced));
    let low = dag.get_node(ISD::Mul, reduced, &[a, b]);
    if !high_needed {
        return Some(dag.get_node(extend, vt, &[low]));
    }
    let high = dag.get_node(if signed { ISD::MulHS } else { ISD::MulHU }, reduced, &[a, b]);
    let halves = EVT::Simple(MVT::V4I32);
    let lower = dag.get_node(x86isd::UNPCKL, reduced, &[low, high]);
    let upper = dag.get_node(x86isd::UNPCKH, reduced, &[low, high]);
    let (lower, upper) = (dag.get_node(ISD::BitCast, halves, &[lower]), dag.get_node(ISD::BitCast, halves, &[upper]));
    Some(dag.get_node(ISD::ConcatVectors, vt, &[lower, upper]))
}

/// The nodes `combineMul` builds for `x * c`: one decomposition, built into the
/// DAG (`build`) and priced for the divide it competes with
/// (`pin_multiply_clocks`).
#[derive(Clone, Debug, PartialEq)]
enum MulExpr {
    X,
    /// `value << n`.
    Shl(Box<MulExpr>, u32),
    /// `X86ISD::MUL_IMM` by 3, 5 or 9: `value + value * (by - 1)`, a `lea`.
    Lea(Box<MulExpr>, u32),
    Add(Box<MulExpr>, Box<MulExpr>),
    Sub(Box<MulExpr>, Box<MulExpr>),
    Neg(Box<MulExpr>),
}

impl MulExpr {
    fn build(
        &self,
        dag: &mut SelectionDAG,
        x: SDValue,
        vt: EVT,
    ) -> SDValue {
        match self {
            Self::X => x,
            Self::Shl(value, by) => {
                let value = value.build(dag, x, vt);
                let by = dag.get_constant(u128::from(*by), EVT::I8);
                dag.get_node(ISD::Shl, vt, &[value, by])
            }
            Self::Lea(value, by) => {
                let value = value.build(dag, x, vt);
                mul_imm_node(dag, value, u128::from(*by), vt)
            }
            Self::Add(left, right) => {
                let (left, right) = (left.build(dag, x, vt), right.build(dag, x, vt));
                dag.get_node(ISD::Add, vt, &[left, right])
            }
            Self::Sub(left, right) => {
                let (left, right) = (left.build(dag, x, vt), right.build(dag, x, vt));
                dag.get_node(ISD::Sub, vt, &[left, right])
            }
            Self::Neg(value) => {
                let value = value.build(dag, x, vt);
                dag.get_negative(value, vt)
            }
        }
    }

    /// Clocks of the operations, each node one operation of the machine.
    fn clocks(
        &self,
        shift: i64,
        lea: i64,
        add: i64,
    ) -> i64 {
        match self {
            Self::X => 0,
            Self::Shl(value, _) => value.clocks(shift, lea, add) + shift,
            Self::Lea(value, _) => value.clocks(shift, lea, add) + lea,
            Self::Add(left, right) | Self::Sub(left, right) => {
                left.clocks(shift, lea, add) + right.clocks(shift, lea, add) + add
            }
            Self::Neg(value) => value.clocks(shift, lea, add) + add,
        }
    }
}

fn expr_shl(
    value: MulExpr,
    by: u128,
) -> MulExpr {
    MulExpr::Shl(Box::new(value), by as u32)
}

fn expr_lea(
    value: MulExpr,
    by: u128,
) -> MulExpr {
    MulExpr::Lea(Box::new(value), by as u32)
}

fn expr_add(
    left: MulExpr,
    right: MulExpr,
) -> MulExpr {
    MulExpr::Add(Box::new(left), Box::new(right))
}

fn expr_sub(
    left: MulExpr,
    right: MulExpr,
) -> MulExpr {
    MulExpr::Sub(Box::new(left), Box::new(right))
}

/// `combineMulSpecial`: `x * c` for the constants that are a `lea` and a
/// shift or an add.
fn mul_special_expr(amount: u128) -> Option<MulExpr> {
    use MulExpr::X;
    let shl_add_or_sub = |mult: u128, shift: u128, add: bool| {
        let shifted = expr_shl(expr_lea(X, mult), shift);
        if add { expr_add(shifted, X) } else { expr_sub(shifted, X) }
    };
    let mul_mul_add = |first: u128, second: u128| expr_add(expr_lea(expr_lea(X, first), second), X);
    match amount {
        11 => return Some(shl_add_or_sub(5, 1, true)),
        21 => return Some(shl_add_or_sub(5, 2, true)),
        41 => return Some(shl_add_or_sub(5, 3, true)),
        22 => return Some(expr_add(X, shl_add_or_sub(5, 2, true))),
        19 => return Some(shl_add_or_sub(9, 1, true)),
        37 => return Some(shl_add_or_sub(9, 2, true)),
        73 => return Some(shl_add_or_sub(9, 3, true)),
        13 => return Some(shl_add_or_sub(3, 2, true)),
        23 => return Some(shl_add_or_sub(3, 3, false)),
        26 => return Some(mul_mul_add(5, 5)),
        28 => return Some(mul_mul_add(9, 3)),
        29 => return Some(expr_add(X, mul_mul_add(9, 3))),
        _ => {}
    }
    // Two shifts added: `x * (2^a + 2^b)` with the lower one a scale.
    if is_pow2(amount & (amount - 1)) {
        let scale_shift = u128::from(amount.trailing_zeros());
        if (1..4).contains(&scale_shift) {
            let high = log2(amount & (amount - 1));
            return Some(expr_add(expr_shl(X, high), expr_shl(X, scale_shift)));
        }
    }
    None
}

/// What `combineMul` makes of `x * c` once it is past its early outs (zero,
/// all ones, a power of two, minimum size, before legalization): `abs` the
/// magnitude of `c`, `amount` its bits at the type's width.
fn pin_mul_expr(
    abs: u128,
    negative: bool,
    amount: u128,
    single_add_user: bool,
) -> Option<MulExpr> {
    use MulExpr::{Neg, X};
    let negate = |value: MulExpr| if negative { Neg(Box::new(value)) } else { value };
    if matches!(abs, 3 | 5 | 9) {
        return Some(negate(expr_lea(X, abs)));
    }
    let (mut first, mut second) = (0u128, 0u128);
    for divisor in [9u128, 5, 3] {
        if abs % divisor == 0 {
            first = divisor;
            second = abs / divisor;
            break;
        }
    }
    let mut found;
    if second != 0 && (is_pow2(second) || (!negative && matches!(second, 3 | 5 | 9))) {
        if is_pow2(second) && !(!negative && single_add_user) {
            std::mem::swap(&mut first, &mut second);
        }
        let mut value = if is_pow2(first) { expr_shl(X, log2(first)) } else { expr_lea(X, first) };
        value = if is_pow2(second) { expr_shl(value, log2(second)) } else { expr_lea(value, second) };
        found = Some(negate(value));
    } else {
        found = mul_special_expr(amount);
    }
    if found.is_none() {
        found = if is_pow2(abs - 1) {
            Some(negate(expr_add(X, expr_shl(X, log2(abs - 1)))))
        } else if is_pow2(abs + 1) {
            let shifted = expr_shl(X, log2(abs + 1));
            Some(if negative { expr_sub(X, shifted) } else { expr_sub(shifted, X) })
        } else if !negative && abs > 2 && is_pow2(abs - 2) {
            Some(expr_add(expr_shl(X, log2(abs - 2)), expr_add(X, X)))
        } else if !negative && is_pow2(abs + 2) {
            Some(expr_sub(expr_shl(X, log2(abs + 2)), expr_add(X, X)))
        } else {
            None
        };
    }
    found
}

/// The clocks of the nodes `combineMul` builds for a multiply of `width` bits
/// by `factor` (a shift, a `lea`, an add each at the given clocks), `None`
/// where it leaves the `imul`. What the divide's expansion pays for `q * d`
/// (`DivPrices::product`): the price of what is emitted, not of another chain.
pub fn pin_multiply_clocks(
    factor: i64,
    width: u32,
    shift: i64,
    lea: i64,
    add: i64,
) -> Option<i64> {
    let mask = if width >= 128 { u128::MAX } else { (1u128 << width) - 1 };
    let amount = (factor as u128) & mask;
    if amount == 0 {
        return Some(0);
    }
    if amount == mask {
        return Some(add);
    }
    if is_pow2(amount) {
        return Some(shift);
    }
    pin_mul_expr(u128::from(factor.unsigned_abs()), factor < 0, amount, false).map(|expr| expr.clocks(shift, lea, add))
}

/// `combineMul`, the scalar integer part: `x * c` as `lea`s, shifts, adds.
/// Bytes of the chain `combine_mul` built for `x * c` (the `x` is free): a
/// shift 3 (2 by one), an add or subtract 2, a `lea` form 3, and 2 for each
/// further read of `x` (the copy a two-address instruction takes).
fn chain_bytes(
    dag: &SelectionDAG,
    chain: SDValue,
    x: SDValue,
) -> u32 {
    if chain == x || dag.constant(chain).is_some() {
        return 0;
    }
    let mut bytes = match dag.opcode(chain) {
        ISD::Shl => 2 + u32::from(dag.constant(dag.operand(chain, 1)) != Some(1)),
        x86isd::MUL_IMM => 3,
        _ => 2,
    };
    for index in 0..dag.node(chain).ops.len() {
        let operand = dag.operand(chain, index);
        if operand == x {
            bytes += if index == 0 { 0 } else { 2 };
        } else {
            bytes += chain_bytes(dag, operand, x);
        }
    }
    bytes
}

fn combine_mul(
    dag: &mut SelectionDAG,
    node: SDValue,
    level: CombineLevel,
    min_size: bool,
    i16_chains: bool,
    imul_over_chains: bool,
    profile: Option<MulPricing<'_>>,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    if vt != EVT::I32 && vt != EVT::I64 && !(vt == EVT::I16 && i16_chains) {
        return None;
    }
    let (x, rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    let bits = dag.constant(rhs)?;
    let width = vt.size_in_bits();
    if bits == 0 {
        return Some(dag.get_constant(0, vt));
    }
    if bits == llrm_codegen::backend::selectiondag::fold::mask(width) {
        return Some(dag.get_negative(x, vt));
    }
    // An imul is usually smaller than the alternative sequence.
    if is_pow2(bits) || min_size || level == CombineLevel::BeforeLegalizeTypes {
        return None;
    }
    let signed = match vt {
        EVT::I16 => i128::from(bits as u16 as i16),
        EVT::I64 => i128::from(bits as u64 as i64),
        _ => i128::from(bits as u32 as i32),
    };
    let abs = signed.unsigned_abs();
    // The priced chains are written for 16- and 32-bit products.
    let profile = profile.filter(|_| vt != EVT::I64);
    let single_add_user = dag.users(node).count() == 1
        && dag.users(node).next().map(|user| dag.opcode(SDValue { node: user, res: 0 })) == Some(ISD::Add);
    let amount = bits & llrm_codegen::backend::selectiondag::fold::mask(width);
    // DEVIATE SD447: one `lea`, or a chain whose last step is the `add`'s
    // scale, is the pin's; any longer chain stays the `imul`.
    let summed = signed > 0
        && single_add_user
        && [3u128, 5, 9].iter().any(|base| abs % base == 0 && matches!(abs / base, 2 | 4 | 8));
    if imul_over_chains && vt == EVT::I32 && !matches!(abs, 3 | 5 | 9) && !summed {
        return None;
    }
    let mut new_mul = pin_mul_expr(abs, signed < 0, amount, single_add_user).map(|expr| expr.build(dag, x, vt));
    // DEVIATE SD446-MUL-M16: where the pin keeps `imul`, the sheet's cheaper
    // chain.
    if new_mul.is_none() {
        new_mul = profile.and_then(|profile| priced_chain(dag, x, signed as i64, vt, profile));
    }
    new_mul
}

/// `x * c` as the chain `arithmetic::chain_at_speed` accepts (the clocks it
/// saves pay for its bytes at the block's frequency; the search is cached per
/// constant, O(1) here), built from shifts, adds, subtracts and
/// the `lea` forms. An `i16` has no `lea`: the narrow chain.
///
/// DEVIATE SD446-MUL-M16 (owner x86-m16, exit 2027-03-31; row SD446-MUL-M16):
/// the pin's `combineMul` leaves an `imul` for a constant none of its cases
/// covers (75, 251, 10000); on the 8086-486 that is 13-42 clocks against 2-4
/// for a chain. At m16 where the target trades bytes for clocks at speed
/// (`speed_milliclocks_per_byte`: one clock is two bytes); never at -Os, and
/// not at m32 or m64 (the pin's `imul`: DEVIATE SD446-MUL, dropped 2026-12-02,
/// no clock gain beyond the model's own bias). The block's frequency is the
/// IR `BlockFrequencies` (the machine one does not exist at DAG time). Exit:
/// closes when the pin's `combineMul` with the target's cost table gives the
/// same clocks, or this is no longer ahead.
fn priced_chain(
    dag: &mut SelectionDAG,
    x: SDValue,
    c: i64,
    vt: EVT,
    pricing: MulPricing<'_>,
) -> Option<SDValue> {
    use llrm_codegen::backend::arithmetic;
    let width = if vt == EVT::I16 { 2 } else { 4 };
    let MulPricing { cpu, arch, freq, milliclocks_per_byte } = pricing;
    let chain = arithmetic::chain_at_speed(c, width, cpu, arch, freq, milliclocks_per_byte).ok()??;
    let shift = |dag: &mut SelectionDAG, value: SDValue, by: i64| {
        let by = dag.get_constant(by as u128, EVT::I8);
        dag.get_node(ISD::Shl, vt, &[value, by])
    };
    let mut value = x;
    for (step, count) in chain {
        value = match step {
            "shl" => shift(dag, value, count),
            "add" => dag.get_node(ISD::Add, vt, &[value, x]),
            "sub" => dag.get_node(ISD::Sub, vt, &[value, x]),
            "rsub" => dag.get_node(ISD::Sub, vt, &[x, value]),
            "neg" => dag.get_negative(value, vt),
            // `x + value * count`
            "lea" => {
                let scaled = shift(dag, value, i64::from(count.trailing_zeros()));
                dag.get_node(ISD::Add, vt, &[scaled, x])
            }
            // `value + value * count`
            "flea" => mul_imm_node(dag, value, count as u128 + 1, vt),
            "fadd" => {
                let scaled = shift(dag, value, count);
                dag.get_node(ISD::Add, vt, &[value, scaled])
            }
            "fsub" => {
                let scaled = shift(dag, value, count);
                dag.get_node(ISD::Sub, vt, &[scaled, value])
            }
            _ => return None,
        };
    }
    Some(value)
}

/// `LowerFunnelShift`, the scalar part ([L32188][pin]). An `i8` by a variable
/// is done in a dword: `fshl(x,y,z)` is `(((aext x << 8) | zext y) << (z & 7))
/// >> 8`. An `i8` by a constant is two shifts and an `or`
/// (`expandFunnelShift`). An `i16` is the target node with the amount modulo
/// 16 (`SHLD16`/`SHRD16`); the dword is already legal.
///
/// DEVIATE SD247: the `isSHLDSlow` expansion of `i16` is not translated (no
/// target of ours sets it). Owner sdag-b.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L32188
fn lower_funnel_shift(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let is_fshr = dag.opcode(node) == ISD::FShr;
    let (op0, op1, amount) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    let amount_vt = dag.value_type(amount);
    let bits = vt.size_in_bits();
    if vt == EVT::I8 {
        if let Some(by) = dag.constant(amount) {
            let by = (by % u128::from(bits)) as u32;
            if by == 0 {
                return Some(if is_fshr { op1 } else { op0 });
            }
            let (left, right) = if is_fshr { (bits - by, by) } else { (by, bits - by) };
            let high = dag.get_constant(u128::from(left), amount_vt);
            let low = dag.get_constant(u128::from(right), amount_vt);
            let high = dag.get_node(ISD::Shl, vt, &[op0, high]);
            let low = dag.get_node(ISD::Srl, vt, &[op1, low]);
            return Some(dag.get_node(ISD::Or, vt, &[high, low]));
        }
        let wide = EVT::I32;
        let mask = dag.get_constant(u128::from(bits - 1), amount_vt);
        let shift = dag.get_constant(u128::from(bits), amount_vt);
        let hi = dag.get_node(ISD::AnyExtend, wide, &[op0]);
        let lo = dag.get_zext_or_trunc(op1, wide);
        let amount = dag.get_node(ISD::And, amount_vt, &[amount, mask]);
        let hi = dag.get_node(ISD::Shl, wide, &[hi, shift]);
        let mut result = dag.get_node(ISD::Or, wide, &[hi, lo]);
        if is_fshr {
            result = dag.get_node(ISD::Srl, wide, &[result, amount]);
        } else {
            result = dag.get_node(ISD::Shl, wide, &[result, amount]);
            result = dag.get_node(ISD::Srl, wide, &[result, shift]);
        }
        return Some(dag.get_node(ISD::Truncate, vt, &[result]));
    }
    if vt == EVT::I16 {
        let mask = dag.get_constant(15, amount_vt);
        let amount = dag.get_node(ISD::And, amount_vt, &[amount, mask]);
        let op = if is_fshr { x86isd::FSHR } else { x86isd::FSHL };
        return Some(dag.get_node(op, vt, &[op0, op1, amount]));
    }
    None
}

/// `LowerShiftParts` (`TargetLowering::expandShiftParts`): a double-width
/// shift by a variable amount as two shifts, a funnel shift and selects on
/// bit 5 of the amount.
fn lower_shift_parts(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> SDValue {
    let (lo, hi, amount) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    let vt = dag.value_type(lo);
    let bits = u128::from(vt.size_in_bits());
    let amount_vt = dag.value_type(amount);
    let is_shl = dag.opcode(node) == ISD::ShlParts;
    let is_sra = dag.opcode(node) == ISD::SraParts;
    let mask = dag.get_constant(bits - 1, amount_vt);
    let safe = dag.get_node(ISD::And, amount_vt, &[amount, mask]);
    let tmp1 = if is_sra {
        let sign = dag.get_constant(bits - 1, amount_vt);
        dag.get_node(ISD::Sra, vt, &[hi, sign])
    } else {
        dag.get_constant(0, vt)
    };
    let (tmp2, tmp3) = if is_shl {
        (dag.get_node(ISD::FShl, vt, &[hi, lo, amount]), dag.get_node(ISD::Shl, vt, &[lo, safe]))
    } else {
        (
            dag.get_node(ISD::FShr, vt, &[hi, lo, amount]),
            dag.get_node(if is_sra { ISD::Sra } else { ISD::Srl }, vt, &[hi, safe]),
        )
    };
    let width = dag.get_constant(bits, amount_vt);
    let and = dag.get_node(ISD::And, amount_vt, &[amount, width]);
    let zero = dag.get_constant(0, amount_vt);
    let cond = dag.get_setcc(EVT::I8, and, zero, CondCode::SetNe);
    let (out_lo, out_hi) = if is_shl {
        (dag.get_select(vt, cond, tmp1, tmp3), dag.get_select(vt, cond, tmp3, tmp2))
    } else {
        (dag.get_select(vt, cond, tmp3, tmp2), dag.get_select(vt, cond, tmp1, tmp3))
    };
    dag.get_node_multi(ISD::MergeValues, &[vt, vt], &[out_lo, out_hi])
}

/// `isKnownNeverZero`, the part known bits answer: some bit is known set.
/// DEVIATE SD304: the pin also looks through `or`, `shl`, `zext`, `smax` and
/// the like; a value they prove non-zero costs one `cmov` more here. Reason:
/// no general query yet. Measured 2026-11-06 12:3xZ: a counter for what the
/// wider query proves beyond known bits (or, select, shl, extensions, max) saw
/// 0 hits in the 10 corpus programs that lower ctlz/cttz (m16/m32/m64 -O2), and
/// a probe with a umax and an `or` argument already dropped the guard. No cell;
/// port with the combiner's `isKnownNeverZero` when one needs it. Owner sdag-c.
/// Review 2026-12-10.
fn is_known_never_zero(
    dag: &SelectionDAG,
    value: SDValue,
) -> bool {
    llrm_codegen::backend::selectiondag::known_bits::known_bits(dag, value).one != 0
}

/// `KnownBits::countMinLeadingZeros`.
fn min_leading_zeros(known: &llrm_codegen::backend::selectiondag::known_bits::KnownBits) -> u32 {
    (!known.zero & llrm_codegen::backend::selectiondag::fold::mask(known.width)).leading_zeros() - (128 - known.width)
}

/// `LowerFABSorFNEG` for a scalar or a register of floats: no scalar bitwise
/// SSE instruction exists, so the sign bit is cleared (`FAND`), flipped
/// (`FXOR`) or set (`FOR`, for `fneg (fabs x)`) by a 16-byte pool mask, the
/// sign mask in every lane.
fn lower_fabs_or_fneg(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let lane_bits = match vt {
        EVT::Simple(MVT::F32 | MVT::V4F32) => 32,
        EVT::Simple(MVT::F64 | MVT::V2F64) => 64,
        _ => return None,
    };
    let sign = 1u128 << (lane_bits - 1);
    let is_fabs = dag.opcode(node) == ISD::FAbs;
    // `fabs` under an `fneg` is left to the `fneg`, which sets the sign.
    if is_fabs && dag.users(node).any(|user| dag.opcode(SDValue { node: user, res: 0 }) == ISD::FNeg) {
        return Some(node);
    }
    let mut x = dag.operand(node, 0);
    let negated_abs = !is_fabs && dag.opcode(x) == ISD::FAbs;
    if negated_abs {
        x = dag.operand(x, 0);
    }
    let (op, mask) = match (is_fabs, negated_abs) {
        (true, _) => (x86isd::FAND, sign - 1),
        (false, true) => (x86isd::FOR, sign),
        (false, false) => (x86isd::FXOR, sign),
    };
    let address = mask_address(dag, mask, lane_bits);
    Some(dag.get_node(op, vt, &[x, address]))
}

/// The address of the 16-byte constant `mask` of `lane` bits repeated in each
/// lane: the pin's `getConstantFP` of a `v4f32` or `v2f64` splat, a pool entry
/// the bitwise instruction reads whole.
fn mask_address(
    dag: &mut SelectionDAG,
    mask: u128,
    lane: u32,
) -> SDValue {
    let splat = (0..128 / lane).fold(0u128, |all, at| all | mask << (at * lane));
    let pointer = dag.config().pointer;
    let pool = dag.get_constant_pool(pointer, splat, EVT::Simple(MVT::I128), true);
    dag.get_node(wrapper_kind(dag, pointer), pointer, &[pool])
}

/// `LowerFCOPYSIGN` for a scalar: `(mag & ~sign) | (sgn & sign)`, the sign
/// operand first extended or rounded to the magnitude's type.
fn lower_fcopysign(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let sign = match vt {
        EVT::Simple(MVT::F32) => 1u128 << 31,
        EVT::Simple(MVT::F64) => 1u128 << 63,
        _ => return None,
    };
    let (mag, mut sgn) = (dag.operand(node, 0), dag.operand(node, 1));
    let sgn_vt = dag.value_type(sgn);
    if sgn_vt != vt {
        sgn = if sgn_vt.size_in_bits() < vt.size_in_bits() {
            dag.get_node(ISD::FpExtend, vt, &[sgn])
        } else {
            let zero = dag.get_constant_with(0, EVT::I32, true, false);
            dag.get_node(ISD::FpRound, vt, &[sgn, zero])
        };
    }
    let masked = |dag: &mut SelectionDAG, op, value, mask| {
        let address = mask_address(dag, mask, vt.size_in_bits());
        dag.get_node(op, vt, &[value, address])
    };
    let magnitude = masked(dag, x86isd::FAND, mag, sign - 1);
    let sign_bit = masked(dag, x86isd::FAND, sgn, sign);
    Some(dag.get_node(x86isd::FOR, vt, &[magnitude, sign_bit]))
}

/// The stack pointer a pointer of type `vt` is saved from and restored to
/// (`getStackPointerRegisterToSaveRestore`): `rsp` at 64 bits.
fn stack_register(vt: EVT) -> llrm_lir::registers::RegId {
    use llrm_lir::registers::RegId;
    match vt {
        EVT::I64 => RegId::RSP,
        EVT::I32 => RegId::ESP,
        _ => RegId::SP,
    }
}

/// `LowerDYNAMIC_STACKALLOC` without probes or split stacks: the stack pointer
/// lowered by the size, rounded down to the alignment when that is more than
/// the stack's (operand 2, else 0), is the address. Bracketed by a
/// `CALLSEQ` pair so nothing else moves the stack pointer meanwhile.
fn lower_dynamic_stackalloc(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let (chain, size) = (dag.operand(node, 0), dag.operand(node, 1));
    let alignment = dag.constant(dag.operand(node, 2)).unwrap_or(0);
    let start = dag.get_callseq_start(chain, 0);
    let sp = dag.get_copy_from_phys_reg_plain(SDValue { node: start.node, res: 0 }, stack_register(vt), vt);
    let mut result = dag.get_node(ISD::Sub, vt, &[sp, size]);
    let mut chain = SDValue { node: sp.node, res: 1 };
    if alignment != 0 {
        let mask = dag.get_constant(!(alignment - 1) & ((1u128 << vt.size_in_bits()) - 1), vt);
        result = dag.get_node(ISD::And, vt, &[result, mask]);
    }
    chain = dag.get_copy_to_phys_reg(chain, stack_register(vt), result, None);
    let chain = SDValue { node: chain.node, res: 0 };
    let end = dag.get_callseq_end(chain, 0, 0, SDValue { node: chain.node, res: 1 });
    Some(dag.get_node_multi(ISD::MergeValues, &[vt, EVT::OTHER], &[result, SDValue { node: end.node, res: 0 }]))
}

/// `LowerBUILD_VECTOR`, a splat of one scalar (`v4i32`, `v2i64`): `movd`/`movq`
/// into the low lane, then `pshufd` (`punpcklqdq` for quadwords) copies it
/// ([L12031][pin], `X86ISD::VBROADCAST` with AVX). Any other build is left to
/// the expansion.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L12031
fn lower_build_vector_splat(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let lanes = dag.node(node).ops.clone();
    // `ISD::isBuildVectorAllZeros`: legal as it is; isel selects `V_SET0`
    // (`xorps`), no pool entry.
    if lanes.iter().all(|lane| dag.is_undef(*lane) || dag.constant(*lane) == Some(0)) {
        return Some(node);
    }
    // `getOnesVector`: all ones is the `v4i32` isel selects as `V_SETALLONES`
    // (`pcmpeqd`), bit cast to the type.
    if vt.size_in_bits() == 128 && dag.is_build_vector_all(node, true) {
        let four = EVT::Simple(MVT::V4I32);
        let ones = dag.get_constant(u128::MAX, four);
        return Some(if vt == four { ones } else { dag.get_node(ISD::BitCast, vt, &[ones]) });
    }
    let first = *lanes.first()?;
    // `LowerBUILD_VECTOR`, one non-zero lane and it is lane 0: `movd`/`movq`
    // with the rest zeroed (`VZEXT_MOVL`); what `insertelement` of a scalar
    // into a zero vector becomes once combined.
    let is_zero = |dag: &SelectionDAG, lane: SDValue| dag.is_undef(lane) || dag.constant(lane) == Some(0);
    if dag.constant(first).is_none()
        && !dag.is_undef(first)
        && lanes[1..].iter().all(|lane| is_zero(dag, *lane))
        && let Some(lane_vt) = integer_lane_of_v128(vt)
        && dag.value_type(first) == lane_vt
    {
        return Some(scalar_in_lane0(dag, vt, lane_vt, first, true));
    }
    if lanes.iter().any(|lane| *lane != first) || dag.constant(first).is_some() || dag.is_undef(first) {
        return lower_build_vector_unpack(dag, vt, &lanes);
    }
    // Words: `movd`, `pshuflw` then `pshufd` of the low word's dword
    // (`LowerBUILD_VECTOR`'s splat of a 16-bit lane).
    if vt == EVT::Simple(MVT::V8I16) && dag.value_type(first) == EVT::I16 {
        let (four, eight) = (EVT::Simple(MVT::V4I32), EVT::Simple(MVT::V8I16));
        let wide = dag.get_node(ISD::AnyExtend, EVT::I32, &[first]);
        let low = dag.get_node(ISD::ScalarToVector, four, &[wide]);
        let by = dag.get_constant_with(0, EVT::I8, true, false);
        let words = dag.get_node(ISD::BitCast, eight, &[low]);
        let words = dag.get_node(x86isd::PSHUFLW, eight, &[words, by]);
        let dwords = dag.get_node(ISD::BitCast, four, &[words]);
        let dwords = dag.get_node(x86isd::PSHUFD, four, &[dwords, by]);
        return Some(dag.get_node(ISD::BitCast, eight, &[dwords]));
    }
    // `v4f32`: a splat of a float is the scalar in lane 0 and `shufps $0`
    // (a constant one is the pool load).
    if vt == EVT::Simple(MVT::V4F32) {
        if dag.value_type(first) != EVT::Simple(MVT::F32) || dag.fp_constant(first).is_some() {
            return None;
        }
        let low = dag.get_node(ISD::ScalarToVector, vt, &[first]);
        let by = dag.get_constant_with(0, EVT::I8, true, false);
        return Some(dag.get_node(x86isd::SHUFP, vt, &[low, low, by]));
    }
    // `v2f64`: the scalar in lane 0 and `unpcklpd` with itself (a constant one
    // is the pool load).
    if vt == EVT::Simple(MVT::V2F64) {
        if dag.value_type(first) != EVT::Simple(MVT::F64) || dag.fp_constant(first).is_some() {
            return None;
        }
        let low = dag.get_node(ISD::ScalarToVector, vt, &[first]);
        return Some(dag.get_node(x86isd::UNPCKL, vt, &[low, low]));
    }
    let lane_vt = match vt {
        EVT::Simple(MVT::V4I32) => EVT::I32,
        EVT::Simple(MVT::V2I64) => EVT::I64,
        _ => return None,
    };
    let value = if dag.value_type(first) == lane_vt { first } else { dag.get_sext_or_trunc(first, lane_vt) };
    let low = dag.get_node(ISD::ScalarToVector, vt, &[value]);
    // A pair of quadwords: `punpcklqdq` with itself.
    if lane_vt == EVT::I64 {
        return Some(dag.get_node(x86isd::UNPCKL, vt, &[low, low]));
    }
    let by = dag.get_constant_with(0, EVT::I8, true, false);
    Some(dag.get_node(x86isd::PSHUFD, vt, &[low, by]))
}

/// `LowerBUILD_VECTOR`'s closing expansion for scalar lanes ([L9914][pin]):
/// every lane goes to the bottom of a vector (`movd`), then neighbours are
/// interleaved: lane pairs, pairs of pairs (`punpcklwd`, `punpckldq`,
/// `punpcklqdq`); the four floats of a `<4 x float>` join by `unpcklps`, then
/// a 64-bit unpack. Only all-variable lanes: a constant lane (integer or
/// float) keeps the expansion through the stack.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L9914
fn lower_build_vector_unpack(
    dag: &mut SelectionDAG,
    vt: EVT,
    lanes: &[SDValue],
) -> Option<SDValue> {
    let lane_vt = match vt {
        EVT::Simple(MVT::V8I16) => EVT::I16,
        EVT::Simple(MVT::V4I32) => EVT::I32,
        EVT::Simple(MVT::V2I64) => EVT::I64,
        EVT::Simple(MVT::V4F32) => EVT::Simple(MVT::F32),
        EVT::Simple(MVT::V2F64) => EVT::Simple(MVT::F64),
        _ => return None,
    };
    if lanes.iter().any(|lane| {
        dag.constant(*lane).is_some() || dag.opcode(*lane) == ISD::ConstantFP || dag.value_type(*lane) != lane_vt
    }) {
        return None;
    }
    let mut parts: Vec<SDValue> = lanes
        .iter()
        .map(
            |lane| {
                if dag.is_undef(*lane) { dag.get_undef(vt) } else { scalar_in_lane0(dag, vt, lane_vt, *lane, false) }
            },
        )
        .collect();
    // Each step reads the vectors as lanes twice as wide as the last.
    let mut width = lane_vt.size_in_bits();
    while parts.len() > 1 {
        // Floats stay in their domain (`unpcklps`, then `movlhps`).
        let wide = match (lane_vt, width) {
            (EVT::Simple(MVT::F32), 32) => EVT::Simple(MVT::V4F32),
            (EVT::Simple(MVT::F32), _) | (EVT::Simple(MVT::F64), _) => EVT::Simple(MVT::V2F64),
            _ => v128(width),
        };
        parts = parts
            .chunks(2)
            .map(|pair| {
                // An undef group is not read: the shuffle of the pin's tail
                // folds it, and an unpack of one reads a register no path
                // wrote (`LLRM_VERIFY`: "fill reads xmm1 before any path
                // writes it").
                if dag.is_undef(pair[1]) {
                    return pair[0];
                }
                let first = if dag.is_undef(pair[0]) { pair[1] } else { pair[0] };
                let low = dag.get_node(ISD::BitCast, wide, &[first]);
                let high = dag.get_node(ISD::BitCast, wide, &[pair[1]]);
                let joined = dag.get_node(x86isd::UNPCKL, wide, &[low, high]);
                dag.get_node(ISD::BitCast, vt, &[joined])
            })
            .collect();
        width *= 2;
    }
    parts.pop()
}

/// `combineArithReduction`, a `v16i8` sum folded as shuffles and adds
/// (`getShuffleReduction`: `x + x[1..]` over halves 1, 2, 4, 8) and read at
/// lane 0: of four or eight bytes the `psadbw` against zero sums them (the
/// bytes above are zero from `movd`/`movq`); of sixteen the upper half is added
/// onto the lower first.
fn combine_byte_sum_chain(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (vector, index) = (dag.operand(node, 0), dag.operand(node, 1));
    let bytes = EVT::Simple(MVT::V16I8);
    if dag.constant(index)? != 0 || dag.value_type(vector) != bytes {
        return None;
    }
    // `source + source[half..]`, the shuffle's lanes below `half` read `half`
    // up.
    let steps = |dag: &SelectionDAG, shuffle: SDValue, source: SDValue, half: u32| {
        dag.opcode(shuffle) == ISD::VectorShuffle
            && dag.operand(shuffle, 0) == source
            && dag
                .shuffle_mask(shuffle)
                .iter()
                .take(half as usize)
                .enumerate()
                .all(|(lane, &from)| from == (lane as u32 + half) as i32)
    };
    let (mut current, mut half, mut levels) = (vector, 1u32, 0u32);
    while half <= 8 && dag.opcode(current) == ISD::Add {
        let (a, b) = (dag.operand(current, 0), dag.operand(current, 1));
        let source = if steps(dag, b, a, half) {
            a
        } else if steps(dag, a, b, half) {
            b
        } else {
            break;
        };
        current = source;
        half *= 2;
        levels += 1;
    }
    if levels < 2 {
        return None;
    }
    let (four, two) = (EVT::Simple(MVT::V4I32), EVT::Simple(MVT::V2I64));
    let summed = match levels {
        2 | 3 => {
            let (lanes, lane) = if levels == 2 { (four, EVT::I32) } else { (two, EVT::I64) };
            let whole = dag.get_node(ISD::BitCast, lanes, &[current]);
            let zero = dag.get_constant(0, EVT::I64);
            let low = dag.get_node(ISD::ExtractElement, lane, &[whole, zero]);
            let moved = dag.get_node(ISD::ScalarToVector, lanes, &[low]);
            dag.get_node(ISD::BitCast, bytes, &[moved])
        }
        _ => {
            let by = dag.get_constant_with(0xEE, EVT::I8, true, false);
            let whole = dag.get_node(ISD::BitCast, four, &[current]);
            let shuffled = dag.get_node(x86isd::PSHUFD, four, &[whole, by]);
            let high = dag.get_node(ISD::BitCast, bytes, &[shuffled]);
            dag.get_node(ISD::Add, bytes, &[current, high])
        }
    };
    let zero = dag.get_constant(0, bytes);
    let sums = dag.get_node(x86isd::PSADBW, two, &[summed, zero]);
    let result = dag.get_node(ISD::BitCast, bytes, &[sums]);
    let zero = dag.get_constant(0, EVT::I64);
    let lane = dag.get_node(ISD::ExtractElement, EVT::I8, &[result, zero]);
    Some(dag.get_any_ext_or_trunc(lane, dag.value_type(node)))
}

/// `ExpandReductions` (`getShuffleReduction`) then `LowerVECTOR_SHUFFLE`: a
/// sum, `and`, `or`, `xor` or (where an instruction has it) min or max of a
/// 128-bit vector folds the upper half onto the
/// lower with one shuffle and one vector operation a step, then lane 0 is read
/// (`movd`/`movq`). The half moves down by `pshufd` (64 or 32 bits), `psrld`
/// (16) or `psrlw` (8); lanes above the result are never read.
fn lower_shuffle_reduction(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let base = dag.opcode(node).vec_reduce_base_opcode()?;
    let vector = dag.operand(node, 0);
    let vt = dag.value_type(vector);
    let element = vt.element();
    let (four, eight) = (EVT::Simple(MVT::V4I32), EVT::Simple(MVT::V8I16));
    let mut current = vector;
    let mut half_bits = vt.size_in_bits() / 2;
    // `combineArithReduction`, a `v16i8` sum: the upper half is added onto the
    // lower, then `psadbw` against zero sums the eight bytes left.
    if base == ISD::Add && vt == EVT::Simple(MVT::V16I8) {
        let by = dag.get_constant_with(0xEE, EVT::I8, true, false);
        let whole = dag.get_node(ISD::BitCast, four, &[current]);
        let shuffled = dag.get_node(x86isd::PSHUFD, four, &[whole, by]);
        let high = dag.get_node(ISD::BitCast, vt, &[shuffled]);
        let halves = dag.get_node(ISD::Add, vt, &[current, high]);
        let zero = dag.get_constant(0, vt);
        let sums = dag.get_node(x86isd::PSADBW, EVT::Simple(MVT::V2I64), &[halves, zero]);
        let bytes = dag.get_node(ISD::BitCast, vt, &[sums]);
        let index = dag.get_constant(0, EVT::I64);
        let lane = dag.get_node(ISD::ExtractElement, EVT::I8, &[bytes, index]);
        return Some(dag.get_any_ext_or_trunc(lane, dag.value_type(node)));
    }
    while half_bits >= element.size_in_bits() {
        let moved = match half_bits {
            64 | 32 => {
                let by = dag.get_constant_with(if half_bits == 64 { 0xEE } else { 0x55 }, EVT::I8, true, false);
                let whole = dag.get_node(ISD::BitCast, four, &[current]);
                let shuffled = dag.get_node(x86isd::PSHUFD, four, &[whole, by]);
                dag.get_node(ISD::BitCast, vt, &[shuffled])
            }
            16 | 8 => {
                let (lanes, width) = if half_bits == 16 { (four, 16) } else { (eight, 8) };
                let by = dag.get_constant_with(width, EVT::I8, true, false);
                let whole = dag.get_node(ISD::BitCast, lanes, &[current]);
                let shifted = dag.get_node(x86isd::VSRLI, lanes, &[whole, by]);
                dag.get_node(ISD::BitCast, vt, &[shifted])
            }
            _ => return None,
        };
        current = dag.get_node(base, vt, &[current, moved]);
        half_bits /= 2;
    }
    // Lane 0 of a narrow-lane vector is the low bits of the `movd` of lane 0 of
    // the `v4i32`.
    let (whole, lane_vt) = if element.size_in_bits() < 32 { (four, EVT::I32) } else { (vt, element) };
    let current = if whole == vt { current } else { dag.get_node(ISD::BitCast, whole, &[current]) };
    let zero = dag.get_constant(0, EVT::I64);
    let lane = dag.get_node(ISD::ExtractElement, lane_vt, &[current, zero]);
    Some(dag.get_any_ext_or_trunc(lane, dag.value_type(node)))
}

/// Whether one store is all that reads `value`, or a lane of it.
pub(super) fn only_stored(
    dag: &SelectionDAG,
    value: SDValue,
) -> bool {
    dag.has_one_use_of_value(value)
        && dag.users(value).any(|user| {
            let user = SDValue { node: user, res: 0 };
            match dag.opcode(user) {
                ISD::Store => dag.operand(user, 1) == value,
                ISD::ExtractElement => only_stored(dag, user),
                _ => false,
            }
        })
}

/// `LowerEXTRACT_VECTOR_ELT`, a constant lane of a 128-bit integer vector
/// without SSE4.1: a word is `pextrw` (lane 0, `movd`, unless a zero extension
/// reads it); another lane's dword is shuffled to lane 0 (`pshufd`) and moved
/// out (`movd`/`movq`), then shifted and narrowed for a byte. A variable lane
/// is the pin's too: through memory.
///
/// DEVIATE X86V6 (owner x86, exit 2027-03-31): the pin reads a byte outside the
/// low dword as half of a `pextrw` word where the vector's other extracts
/// allow.
fn lower_extract_vector_elt(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (vector, index) = (dag.operand(node, 0), dag.operand(node, 1));
    let vt = dag.value_type(vector);
    // `LowerEXTRACT_VECTOR_ELT` of float lanes: lane 0 is the register's low
    // part (selected as it is); another lane is brought down by `pshufd`
    // (the pin's `shufps`/`unpckhpd`/`movshdup` pick the same lane). A high
    // double only a store reads is the pin's `unpckhpd`, which `movhpd` stores
    // from where it is.
    if matches!(vt, EVT::Simple(MVT::V4F32 | MVT::V2F64)) {
        let lane = u32::try_from(dag.constant(index)?).ok().filter(|&lane| lane < vt.lanes())?;
        if lane == 0 {
            return Some(node);
        }
        let zero = dag.get_constant(0, EVT::I64);
        if vt.lanes() == 2 && only_stored(dag, node) {
            let high = dag.get_node(x86isd::UNPCKH, vt, &[vector, vector]);
            return Some(dag.get_node(ISD::ExtractElement, dag.value_type(node), &[high, zero]));
        }
        let four = EVT::Simple(MVT::V4I32);
        let by =
            dag.get_constant_with(if vt.lanes() == 2 { 0xEE } else { u128::from(0x55 * lane) }, EVT::I8, true, false);
        let whole = dag.get_node(ISD::BitCast, four, &[vector]);
        let shuffled = dag.get_node(x86isd::PSHUFD, four, &[whole, by]);
        let moved = dag.get_node(ISD::BitCast, vt, &[shuffled]);
        return Some(dag.get_node(ISD::ExtractElement, dag.value_type(node), &[moved, zero]));
    }
    let lane_vt = integer_lane_of_v128(vt)?;
    let lane = u32::try_from(dag.constant(index)?).ok().filter(|&lane| lane < vt.lanes())?;
    let bits = lane_vt.size_in_bits();
    let (four, zero) = (EVT::Simple(MVT::V4I32), dag.get_constant(0, EVT::I64));
    // Lane 0 of a dword or quadword lane is what isel selects as `movd`/`movq`.
    if lane == 0 && bits >= 32 {
        return Some(node);
    }
    let result = dag.value_type(node);
    // `mayFoldIntoZeroExtend`: its one reader is a zero extension.
    let extended = dag.has_one_use_of_value(node)
        && dag.users(node).all(|user| dag.opcode(SDValue { node: user, res: 0 }) == ISD::ZeroExtend);
    if bits == 16 && (lane != 0 || extended) {
        let at = dag.get_constant_with(u128::from(lane), EVT::I8, true, false);
        let word = dag.get_node(x86isd::PEXTRW, EVT::I32, &[vector, at]);
        // `computeKnownBitsForTargetNode`: `pextrw` clears the high half.
        let narrow = dag.get_value_type_node(EVT::I16);
        let word = dag.get_node(ISD::AssertZext, EVT::I32, &[word, narrow]);
        return Some(dag.get_any_ext_or_trunc(word, result));
    }
    if bits == 64 {
        let by = dag.get_constant_with(0xEE, EVT::I8, true, false);
        let whole = dag.get_node(ISD::BitCast, four, &[vector]);
        let shuffled = dag.get_node(x86isd::PSHUFD, four, &[whole, by]);
        let moved = dag.get_node(ISD::BitCast, vt, &[shuffled]);
        return Some(dag.get_node(ISD::ExtractElement, result, &[moved, zero]));
    }
    let (dword, shift) = (lane * bits / 32, lane * bits % 32);
    let mut whole = dag.get_node(ISD::BitCast, four, &[vector]);
    if dword != 0 {
        let by = dag.get_constant_with(u128::from(0x55 * dword), EVT::I8, true, false);
        whole = dag.get_node(x86isd::PSHUFD, four, &[whole, by]);
    }
    let mut value = dag.get_node(ISD::ExtractElement, EVT::I32, &[whole, zero]);
    if shift != 0 {
        let by = dag.get_constant(u128::from(shift), EVT::I8);
        value = dag.get_node(ISD::Srl, EVT::I32, &[value, by]);
    }
    Some(dag.get_any_ext_or_trunc(value, result))
}

/// `LowerINSERT_VECTOR_ELT`, lane 0 of an undefined or all-zero 128-bit integer
/// vector (a scalar broadcast or a reduction seed): `movd`/`movq`, a
/// zero-extending one when the rest is zero. Narrow lanes go through an `i32`
/// and a `v4i32`. Other positions are not handled yet.
fn lower_insert_vector_elt(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let (vector, element, index) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    // `v2f64`: a lane replaced is the shuffle of the vector and the scalar in
    // lane 0 (`movsd` or `unpcklpd`).
    if vt == EVT::Simple(MVT::V2F64) {
        let at = dag.constant(index)?;
        if at > 1 || dag.value_type(element) != EVT::Simple(MVT::F64) {
            return None;
        }
        let scalar = dag.get_node(ISD::ScalarToVector, vt, &[element]);
        let mask = if at == 0 { [2, 1] } else { [0, 2] };
        return Some(dag.get_vector_shuffle(vt, vector, scalar, &mask));
    }
    let lane_vt = match vt {
        EVT::Simple(MVT::V16I8) => EVT::I8,
        EVT::Simple(MVT::V8I16) => EVT::I16,
        EVT::Simple(MVT::V4I32) => EVT::I32,
        EVT::Simple(MVT::V2I64) => EVT::I64,
        _ => return None,
    };
    if dag.constant(index) != Some(0) || dag.value_type(element) != lane_vt {
        return None;
    }
    let zero_rest = dag.opcode(vector) == ISD::BuildVector
        && dag.node(vector).ops.clone().iter().all(|lane| dag.is_undef(*lane) || dag.constant(*lane) == Some(0));
    if !zero_rest && !dag.is_undef(vector) {
        return None;
    }
    Some(scalar_in_lane0(dag, vt, lane_vt, element, zero_rest))
}

/// `LowerSCALAR_TO_VECTOR` for byte and word lanes: the scalar any-extended to
/// an `i32`, moved to lane 0 of a `v4i32` (`movd`) and bitcast.
fn lower_scalar_to_vector(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let lane_vt = integer_lane_of_v128(vt)?;
    Some(scalar_in_lane0(dag, vt, lane_vt, dag.operand(node, 0), false))
}

/// A scalar as lane 0 of a 128-bit integer vector: `movd`/`movq`, with
/// `VZEXT_MOVL` when the rest is zero (a zero-extended byte or word goes
/// through an `i32` and a `v4i32`).
pub(crate) fn scalar_in_lane0(
    dag: &mut SelectionDAG,
    vt: EVT,
    lane_vt: EVT,
    element: SDValue,
    zero_rest: bool,
) -> SDValue {
    let (wide_vt, wide) = match lane_vt {
        EVT::I8 | EVT::I16 => {
            let wide = if zero_rest {
                dag.get_zext_or_trunc(element, EVT::I32)
            } else {
                dag.get_any_ext_or_trunc(element, EVT::I32)
            };
            (EVT::Simple(MVT::V4I32), wide)
        }
        _ => (vt, element),
    };
    let mut low = dag.get_node(ISD::ScalarToVector, wide_vt, &[wide]);
    if zero_rest {
        low = dag.get_node(x86isd::VZEXT_MOVL, wide_vt, &[low]);
    }
    if wide_vt == vt { low } else { dag.get_node(ISD::BitCast, vt, &[low]) }
}

/// The lane type of a 128-bit integer vector.
fn integer_lane_of_v128(vt: EVT) -> Option<EVT> {
    Some(match vt {
        EVT::Simple(MVT::V16I8) => EVT::I8,
        EVT::Simple(MVT::V8I16) => EVT::I16,
        EVT::Simple(MVT::V4I32) => EVT::I32,
        EVT::Simple(MVT::V2I64) => EVT::I64,
        _ => return None,
    })
}

/// The 128-bit integer vector of `bits`-bit lanes.
pub(crate) fn v128(bits: u32) -> EVT {
    let lane = match bits {
        8 => MVT::I8,
        16 => MVT::I16,
        32 => MVT::I32,
        _ => MVT::I64,
    };
    EVT::Simple(MVT::vector(lane, 128 / bits).expect("a 128-bit integer vector"))
}

/// A value with the lanes of `vt`, as `vt`.
pub(crate) fn reinterpreted(
    dag: &mut SelectionDAG,
    vt: EVT,
    value: SDValue,
) -> SDValue {
    if dag.value_type(value) == vt { value } else { dag.get_node(ISD::BitCast, vt, &[value]) }
}

/// `LowerEXTEND_VECTOR_INREG` ([pin]) for a 128-bit integer source. A zero
/// extension interleaves the lanes with zeros (`punpckl*`, `punpckh*`) at each
/// width. A sign extension interleaves them up to the result's width, 32 bits
/// at most, which leaves each source lane in the high bits; one `psra` brings
/// it down, and a 64-bit lane, with no `psraq`, takes its high half from
/// `pcmpgtd` against zero. The halves, low first, are the parts of the result.
/// A `BUILD_VECTOR` source is split first, as `SplitVecRes_UnaryOp` splits it:
/// each half is built (and made a shuffle) alone and unpacked low.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L26176
fn lower_vector_extend(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (vt, source) = (dag.value_type(node), dag.operand(node, 0));
    let svt = dag.value_type(source);
    let (from, to) = (svt.element().size_in_bits(), vt.element().size_in_bits());
    let signed = dag.opcode(node) == ISD::SignExtend;
    // Half a register zero extended to more than twice its lanes: one step to
    // double lanes in a register, which both halves of the result then read
    // (pin llc's code, as `SplitVecRes_ExtendOp`'s incremental extend).
    if !signed && svt.size_in_bits() == 64 && to >= 4 * from && vt.size_in_bits() > 128 {
        let poison = dag.get_poison(svt);
        let wide = dag.get_node(ISD::ConcatVectors, v128(from), &[source, poison]);
        let zero = dag.get_constant(0, v128(from).element());
        let zeros = dag.get_splat_build_vector(v128(from), zero);
        let pairs = dag.get_node(x86isd::UNPCKL, v128(from), &[wide, zeros]);
        let doubled = reinterpreted(dag, v128(from * 2), pairs);
        return Some(dag.get_node(dag.opcode(node), vt, &[doubled]));
    }
    if svt != v128(from) || from == to || !to.is_power_of_two() || to > 64 {
        return None;
    }
    let mut parts = vec![source];
    let mut lane = from;
    let unpacked = if signed { to.min(32) } else { to };
    while lane < unpacked {
        let step = v128(lane);
        // The other lane of each pair: zero, or for a sign extension an
        // undefined one below the source lane, which the shift drops.
        let zeros = (!signed).then(|| {
            let zero_lane = dag.get_constant(0, step.element());
            dag.get_splat_build_vector(step, zero_lane)
        });
        let split = (lane == from && dag.opcode(source) == ISD::BuildVector).then(|| built_halves(dag, source));
        parts = parts
            .into_iter()
            .flat_map(|part| {
                let halves = match split {
                    Some(halves) => halves.map(|half| (x86isd::UNPCKL, half)),
                    None => [(x86isd::UNPCKL, part), (x86isd::UNPCKH, part)],
                };
                halves.map(|(unpack, first)| {
                    let (first, second) = match zeros {
                        Some(zeros) => (first, zeros),
                        None => (dag.get_undef(step), first),
                    };
                    let half = dag.get_node(unpack, step, &[first, second]);
                    reinterpreted(dag, v128(lane * 2), half)
                })
            })
            .collect();
        lane *= 2;
    }
    if signed {
        let shift = unpacked - from;
        let dwords = v128(32);
        parts = parts
            .into_iter()
            .flat_map(|part| {
                let down = match shift {
                    0 => part,
                    _ => {
                        let by = dag.get_constant_with(u128::from(shift), EVT::I8, true, false);
                        dag.get_node(x86isd::VSRAI, v128(unpacked), &[part, by])
                    }
                };
                if to <= 32 {
                    return vec![down];
                }
                let zero_lane = dag.get_constant(0, dwords.element());
                let zeros = dag.get_splat_build_vector(dwords, zero_lane);
                let sign = dag.get_node(x86isd::PCMPGT, dwords, &[zeros, part]);
                [x86isd::UNPCKL, x86isd::UNPCKH]
                    .map(|unpack| {
                        let pair = dag.get_node(unpack, dwords, &[down, sign]);
                        reinterpreted(dag, v128(64), pair)
                    })
                    .to_vec()
            })
            .collect();
    }
    Some(if parts.len() == 1 { parts[0] } else { dag.get_node(ISD::ConcatVectors, vt, &parts) })
}

/// The two halves of a `BUILD_VECTOR`, each in the low lanes of its own, the
/// rest undefined.
fn built_halves(
    dag: &mut SelectionDAG,
    vector: SDValue,
) -> [SDValue; 2] {
    let vt = dag.value_type(vector);
    let lanes = dag.node(vector).ops.clone();
    let undef = dag.get_undef(dag.value_type(lanes[0]));
    let (low, high) = lanes.split_at(lanes.len() / 2);
    [low, high].map(|half| {
        let mut ops = half.to_vec();
        ops.resize(lanes.len(), undef);
        dag.get_build_vector(vt, &ops)
    })
}

/// `LowerTRUNCATE` / `truncateVectorWithPACK` ([pin]) of a vector of whole
/// 128-bit parts to one 128-bit result:
///
/// - to bytes: each lane masked to its low byte, then `packuswb` of the pairs
///   (the lanes viewed as words) until one register is left; the mask makes the
///   unsigned saturation exact for any source lane;
/// - 32 to 16 bits: `pslld 16` and `psrad 16` (a sign-extended word), then
///   `packssdw`;
/// - 64 to 32 bits: the shuffle of the even doublewords of a pair of parts
///   (`shufps`).
///
/// A result narrower than a register, from a source of at most one
/// (`ReplaceNodeResults`): a shuffle of the narrow lanes, of the wide type.
/// Its `matchTruncateWithPACK` first (a source with enough leading bits) is
/// not translated.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L21400
fn lower_vector_truncate(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (vt, source) = (dag.value_type(node), dag.operand(node, 0));
    let svt = dag.value_type(source);
    let (from, to) = (svt.element().size_in_bits(), vt.element().size_in_bits());
    if vt.size_in_bits() < 128 && 128 % svt.size_in_bits() == 0 && from % to == 0 {
        let wide_in = if svt.size_in_bits() == 128 {
            source
        } else {
            let poison = dag.get_poison(svt);
            let mut parts = vec![poison; (128 / svt.size_in_bits()) as usize];
            parts[0] = source;
            dag.get_node(ISD::ConcatVectors, v128(from), &parts)
        };
        let wide_vt = v128(to);
        let lanes = reinterpreted(dag, wide_vt, wide_in);
        let scale = (from / to) as i32;
        let mask: Vec<i32> =
            (0..wide_vt.lanes() as i32).map(|at| if at < vt.lanes() as i32 { at * scale } else { -1 }).collect();
        return Some(dag.get_vector_shuffle(wide_vt, lanes, lanes, &mask));
    }
    let parts = svt.size_in_bits() / 128;
    if vt != v128(to)
        || svt.size_in_bits() % 128 != 0
        || parts < 2
        || from <= to
        || !matches!((from, to), (16 | 32 | 64, 8) | (32, 16) | (64, 32))
    {
        return None;
    }
    let per_part = 128 / from;
    let mut regs: Vec<SDValue> = (0..parts)
        .map(|at| {
            let (part_vt, index) = (v128(from), dag.get_constant(u128::from(at * per_part), EVT::I64));
            dag.get_node(ISD::ExtractSubvector, part_vt, &[source, index])
        })
        .collect();
    let by = |dag: &mut SelectionDAG, amount: u128| dag.get_constant_with(amount, EVT::I8, true, false);
    if let Some(pack) = pack_that_truncates(dag, &regs, from, to) {
        regs = packed(dag, regs, from, to, pack);
    } else if to == 8 {
        let mask = dag.get_constant(0xff, v128(from).element());
        let mask = dag.get_splat_build_vector(v128(from), mask);
        regs = regs.into_iter().map(|reg| dag.get_node(ISD::And, v128(from), &[reg, mask])).collect();
        let mut lane = from;
        while lane > 8 {
            // The words of two registers, saturated to bytes.
            let words = v128(16);
            regs = regs
                .chunks(2)
                .map(|pair| {
                    let (a, b) = (reinterpreted(dag, words, pair[0]), reinterpreted(dag, words, pair[1]));
                    dag.get_node(x86isd::PACKUS, v128(8), &[a, b])
                })
                .collect();
            lane /= 2;
        }
    } else if (from, to) == (32, 16) {
        regs = regs
            .into_iter()
            .map(|reg| {
                let left = by(dag, 16);
                let shifted = dag.get_node(x86isd::VSHLI, v128(32), &[reg, left]);
                let right = by(dag, 16);
                dag.get_node(x86isd::VSRAI, v128(32), &[shifted, right])
            })
            .collect();
        regs = regs.chunks(2).map(|pair| dag.get_node(x86isd::PACKSS, v128(16), &[pair[0], pair[1]])).collect();
    } else {
        // The pin splits `trunc v4i64` and concatenates the halves, which
        // combines to the shuffle `[0, 2, 4, 6]` of the halves: one `shufps`.
        let doublewords = v128(32);
        regs = regs
            .chunks(2)
            .map(|pair| {
                let (a, b) = (reinterpreted(dag, doublewords, pair[0]), reinterpreted(dag, doublewords, pair[1]));
                dag.get_vector_shuffle(doublewords, a, b, &[0, 2, 4, 6])
            })
            .collect();
    }
    (regs.len() == 1).then(|| reinterpreted(dag, vt, regs[0]))
}

/// `matchTruncateWithPACK` without SSE4.1: the saturating pack that keeps
/// every lane of `regs`, so truncating them needs no mask or shift.
fn pack_that_truncates(
    dag: &SelectionDAG,
    regs: &[SDValue],
    from: u32,
    to: u32,
) -> Option<ISD> {
    if !matches!(from, 16 | 32) || !matches!(to, 8 | 16) {
        return None;
    }
    let zeros = |reg: &SDValue| {
        let high = ((1u128 << from) - 1) & !0xff;
        masked_value_is_zero(dag, *reg, high)
    };
    if regs.iter().all(zeros) {
        return Some(x86isd::PACKUS);
    }
    regs.iter().all(|reg| num_sign_bits(dag, *reg) > from - to).then_some(x86isd::PACKSS)
}

/// `truncateVectorWithPACK`: pairs of registers packed until the lanes are
/// `to` wide. `packusdw` needs SSE4.1, so an unsigned pack is `packuswb` at
/// every step.
fn packed(
    dag: &mut SelectionDAG,
    mut regs: Vec<SDValue>,
    from: u32,
    to: u32,
    pack: ISD,
) -> Vec<SDValue> {
    let mut lane = from;
    while lane > to {
        let (source, result) = match pack == x86isd::PACKSS {
            true => (v128(lane), v128(lane / 2)),
            false => (v128(16), v128(8)),
        };
        regs = regs
            .chunks(2)
            .map(|pair| {
                let (a, b) = (reinterpreted(dag, source, pair[0]), reinterpreted(dag, source, pair[1]));
                dag.get_node(pack, result, &[a, b])
            })
            .collect();
        lane /= 2;
    }
    regs
}

/// `X86TargetLowering::ComputeNumSignBitsForTargetNode`.
pub(crate) fn num_sign_bits_for_target_node(
    dag: &SelectionDAG,
    value: SDValue,
    operand: &dyn Fn(usize) -> u32,
) -> Option<u32> {
    let opcode = dag.opcode(value);
    if !matches!(
        opcode,
        x86isd::PCMPGT | x86isd::PCMPEQ | x86isd::CMPP | x86isd::PACKSS | x86isd::VSRAI | x86isd::VSHLI | x86isd::ANDNP
    ) {
        return None;
    }
    let lane = |value: SDValue| {
        let vt = dag.value_type(value);
        if vt.is_vector() { vt.element().size_in_bits() } else { vt.size_in_bits() }
    };
    let width = lane(value);
    let amount = || dag.constant(dag.operand(value, 1)).map(|by| by.min(u128::from(width)) as u32);
    match opcode {
        x86isd::PCMPGT | x86isd::PCMPEQ | x86isd::CMPP => Some(width),
        x86isd::PACKSS => {
            let source = lane(dag.operand(value, 0));
            let signs = operand(0).min(operand(1));
            Some(signs.saturating_sub(source - width).max(1))
        }
        x86isd::VSRAI => Some((operand(0) + amount()?).min(width)),
        x86isd::VSHLI => Some(match amount()? {
            by if by >= width => width,
            by => operand(0).saturating_sub(by).max(1),
        }),
        x86isd::ANDNP => Some(operand(0).min(operand(1))),
        _ => None,
    }
}

/// The odd lanes down to the even places, `pshufd` {1, 1, 3, 3}; of a splat
/// build vector the splat itself (`getVectorShuffle` of one). The lanes of a
/// widened constant past the original are undefined: only the first two, the
/// ones the shuffle reads, must be the splat.
fn odd_lanes_down(
    dag: &mut SelectionDAG,
    value: SDValue,
) -> SDValue {
    let splat = dag.opcode(value) == ISD::BuildVector && {
        let ops = &dag.node(value).ops;
        !dag.is_undef(ops[0]) && !dag.is_undef(ops[1]) && ops.iter().all(|lane| *lane == ops[0] || dag.is_undef(*lane))
    };
    if splat {
        return value;
    }
    let by = dag.get_constant_with(0xF5, EVT::I8, true, false);
    dag.get_node(x86isd::PSHUFD, EVT::Simple(MVT::V4I32), &[value, by])
}

/// `LowerMUL` for `v4i32` without `pmulld` ([L30010][pin]): `pmuludq` of the
/// even lanes and of the odd lanes (moved down by `pshufd`), then the two
/// products' low halves interleaved by `pshufd` and `punpckldq`.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L30010
fn lower_mul_v4i32(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> SDValue {
    let (four, two) = (EVT::Simple(MVT::V4I32), EVT::Simple(MVT::V2I64));
    let (a, b) = (dag.operand(node, 0), dag.operand(node, 1));
    let shuffle = |dag: &mut SelectionDAG, value: SDValue, order: u128| {
        let by = dag.get_constant_with(order, EVT::I8, true, false);
        dag.get_node(x86isd::PSHUFD, four, &[value, by])
    };
    // The odd lanes down to the even places: {1, 1, 3, 3}.
    let (a_odd, b_odd) = (odd_lanes_down(dag, a), odd_lanes_down(dag, b));
    let product = |dag: &mut SelectionDAG, x: SDValue, y: SDValue| {
        let (x, y) = (dag.get_node(ISD::BitCast, two, &[x]), dag.get_node(ISD::BitCast, two, &[y]));
        let wide = dag.get_node(x86isd::PMULUDQ, two, &[x, y]);
        dag.get_node(ISD::BitCast, four, &[wide])
    };
    let (evens, odds) = (product(dag, a, b), product(dag, a_odd, b_odd));
    // The low half of each 64-bit product: {0, 2, 2, 3}, then the evens' and
    // the odds' first two lanes interleaved.
    let (evens, odds) = (shuffle(dag, evens, 0xE8), shuffle(dag, odds, 0xE8));
    dag.get_node(x86isd::UNPCKL, four, &[evens, odds])
}

/// `LowerMULH` for `v4i32` ([L30668][pin]): `pmuludq` of the even lanes and of
/// the odd ones moved down, the high half of each 64-bit product shuffled back
/// into place. Without SSE4.1's `pmuldq` the signed high half is the unsigned
/// one less `(0 > a ? b : 0) + (0 > b ? a : 0)`.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L30668
fn lower_mulh_v4i32(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> SDValue {
    let (four, two) = (EVT::Simple(MVT::V4I32), EVT::Simple(MVT::V2I64));
    let (a, b) = (dag.operand(node, 0), dag.operand(node, 1));
    let shuffle = |dag: &mut SelectionDAG, value: SDValue, order: u128| {
        let by = dag.get_constant_with(order, EVT::I8, true, false);
        dag.get_node(x86isd::PSHUFD, four, &[value, by])
    };
    let (a_odd, b_odd) = (odd_lanes_down(dag, a), odd_lanes_down(dag, b));
    let product = |dag: &mut SelectionDAG, x: SDValue, y: SDValue| {
        let (x, y) = (dag.get_node(ISD::BitCast, two, &[x]), dag.get_node(ISD::BitCast, two, &[y]));
        let wide = dag.get_node(x86isd::PMULUDQ, two, &[x, y]);
        dag.get_node(ISD::BitCast, four, &[wide])
    };
    let (evens, odds) = (product(dag, a, b), product(dag, a_odd, b_odd));
    // The shuffle {1, 5, 3, 7} of the two products: each one's lanes {1, 3}
    // (the high halves), then interleaved.
    let (evens, odds) = (shuffle(dag, evens, 0xED), shuffle(dag, odds, 0xED));
    let high = dag.get_node(x86isd::UNPCKL, four, &[evens, odds]);
    if dag.opcode(node) == ISD::MulHU {
        return high;
    }
    // `getSetCC(0, x, SETGT)`: the lanes of a constant are folded here, as the
    // legalizer has made a constant vector a pool load by the time the compare
    // is lowered.
    let negative = |dag: &mut SelectionDAG, value: SDValue| match constant_lanes(dag, value) {
        Some(lanes) => {
            let lanes: Vec<Option<u128>> = lanes
                .iter()
                .map(|lane| Some(u128::from(lane.is_some_and(|x| (x as u32 as i32) < 0)) * u128::from(u32::MAX)))
                .collect();
            constant_vector(dag, four, &lanes)
        }
        None => {
            let zero = dag.get_constant(0, four);
            dag.get_setcc(four, zero, value, CondCode::SetGt)
        }
    };
    let (a_negative, b_negative) = (negative(dag, a), negative(dag, b));
    let (from_b, from_a) =
        (dag.get_node(ISD::And, four, &[a_negative, b]), dag.get_node(ISD::And, four, &[b_negative, a]));
    let fixup = dag.get_node(ISD::Add, four, &[from_b, from_a]);
    dag.get_node(ISD::Sub, four, &[high, fixup])
}

/// `LowerMULH` for `v16i8` ([L30668][pin], `LowervXi8MulWithUNPCK`): the bytes
/// are unpacked to words (the byte below a zero byte for the unsigned high
/// half, in the high byte for the signed one, so `pmulhw` gives the full
/// product), multiplied, and the high bytes of the products are packed back.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L30668
fn lower_mulh_v16i8(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> SDValue {
    let (bytes, words) = (EVT::Simple(MVT::V16I8), EVT::Simple(MVT::V8I16));
    let signed = dag.opcode(node) == ISD::MulHS;
    let (a, b) = (dag.operand(node, 0), dag.operand(node, 1));
    let zero = dag.get_constant(0, bytes);
    let halves = |dag: &mut SelectionDAG, value: SDValue| -> [SDValue; 2] {
        if dag.opcode(value) == ISD::BuildVector {
            let lanes = dag.node(value).ops.clone();
            if lanes.iter().all(|lane| dag.constant(*lane).is_some() || dag.is_undef(*lane)) {
                let widen = |dag: &mut SelectionDAG, lanes: &[SDValue]| {
                    let lane_words: Vec<SDValue> = lanes
                        .iter()
                        .map(|lane| match dag.constant(*lane) {
                            Some(byte) => dag.get_constant_with(
                                (byte & 0xFF) << if signed { 8 } else { 0 },
                                EVT::I16,
                                false,
                                false,
                            ),
                            None => dag.get_undef(EVT::I16),
                        })
                        .collect();
                    dag.get_build_vector(words, &lane_words)
                };
                return [widen(dag, &lanes[..8]), widen(dag, &lanes[8..])];
            }
        }
        let (first, second) = if signed { (zero, value) } else { (value, zero) };
        let low = dag.get_node(x86isd::UNPCKL, bytes, &[first, second]);
        let high = dag.get_node(x86isd::UNPCKH, bytes, &[first, second]);
        [dag.get_node(ISD::BitCast, words, &[low]), dag.get_node(ISD::BitCast, words, &[high])]
    };
    let ([a_low, a_high], [b_low, b_high]) = (halves(dag, a), halves(dag, b));
    let op = if signed { ISD::MulHS } else { ISD::Mul };
    let (low, high) = (dag.get_node(op, words, &[a_low, b_low]), dag.get_node(op, words, &[a_high, b_high]));
    // `getPack(..., PackHiHalf)`: the high byte of each product, shifted down.
    let eight = dag.get_constant(8, words);
    let (low, high) = (dag.get_node(ISD::Srl, words, &[low, eight]), dag.get_node(ISD::Srl, words, &[high, eight]));
    dag.get_node(x86isd::PACKUS, bytes, &[low, high])
}

/// `LowerMUL` for `v2i64` without `pmullq` ([L30470][pin]): the 64-bit product
/// is `AloBlo + ((AloBhi + AhiBlo) << 32)`, each partial a `pmuludq`; a half
/// known to be zero drops its partial (a multiply by a constant that fits 32
/// bits has no `AloBhi`).
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L30470
fn lower_mul_v2i64(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> SDValue {
    let vt = EVT::Simple(MVT::V2I64);
    let (a, b) = (dag.operand(node, 0), dag.operand(node, 1));
    let zeros = |dag: &SelectionDAG, value: SDValue| {
        llrm_codegen::backend::selectiondag::known_bits::known_bits(dag, value).zero as u64
    };
    let (low, high) = (0xFFFF_FFFFu64, !0xFFFF_FFFFu64);
    let (a_zero, b_zero) = (zeros(dag, a), zeros(dag, b));
    let (a_lo_zero, b_lo_zero) = (a_zero & low == low, b_zero & low == low);
    let (a_hi_zero, b_hi_zero) = (a_zero & high == high, b_zero & high == high);
    let by = dag.get_constant_with(32, EVT::I8, true, false);
    let (mut lo_lo, mut lo_hi, mut hi_lo) = (None, None, None);
    if !a_lo_zero && !b_lo_zero {
        lo_lo = Some(dag.get_node(x86isd::PMULUDQ, vt, &[a, b]));
    }
    if !a_lo_zero && !b_hi_zero {
        let b_high = dag.get_node(x86isd::VSRLI, vt, &[b, by]);
        lo_hi = Some(dag.get_node(x86isd::PMULUDQ, vt, &[a, b_high]));
    }
    if !a_hi_zero && !b_lo_zero {
        let a_high = dag.get_node(x86isd::VSRLI, vt, &[a, by]);
        hi_lo = Some(dag.get_node(x86isd::PMULUDQ, vt, &[a_high, b]));
    }
    let high_half = match (lo_hi, hi_lo) {
        (Some(x), Some(y)) => Some(dag.get_node(ISD::Add, vt, &[x, y])),
        (x, y) => x.or(y),
    }
    .map(|sum| dag.get_node(x86isd::VSHLI, vt, &[sum, by]));
    match (lo_lo, high_half) {
        (Some(x), Some(y)) => dag.get_node(ISD::Add, vt, &[x, y]),
        (x, y) => x.or(y).unwrap_or_else(|| dag.get_constant_with(0, vt, false, false)),
    }
}

/// `LowerMUL` for `v16i8` without SSSE3 ([L30470][pin]): each half is unpacked
/// to `v8i16` (the high bytes are whatever the unpack leaves, the low byte of a
/// product does not depend on them), multiplied by `pmullw`, masked to its low
/// bytes and packed. A constant multiplier is unpacked at compile time.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L30470
fn lower_mul_v16i8(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> SDValue {
    let (bytes, words) = (EVT::Simple(MVT::V16I8), EVT::Simple(MVT::V8I16));
    let (a, b) = (dag.operand(node, 0), dag.operand(node, 1));
    // `getUnpackl/h(A, undef)`: the operand serves as its own undef half, as
    // the pin's allocator makes it.
    let halves = |dag: &mut SelectionDAG, value: SDValue| -> [SDValue; 2] {
        if dag.opcode(value) == ISD::BuildVector {
            let lanes = dag.node(value).ops.clone();
            let widen = |dag: &mut SelectionDAG, lanes: &[SDValue]| {
                let words_of: Vec<SDValue> = lanes
                    .iter()
                    .map(|lane| match dag.constant(*lane) {
                        Some(byte) => dag.get_constant_with(byte & 0xFF, EVT::I16, false, false),
                        None => dag.get_undef(EVT::I16),
                    })
                    .collect();
                dag.get_build_vector(words, &words_of)
            };
            if lanes.iter().all(|lane| dag.constant(*lane).is_some() || dag.is_undef(*lane)) {
                return [widen(dag, &lanes[..8]), widen(dag, &lanes[8..])];
            }
        }
        let low = dag.get_node(x86isd::UNPCKL, bytes, &[value, value]);
        let high = dag.get_node(x86isd::UNPCKH, bytes, &[value, value]);
        [dag.get_node(ISD::BitCast, words, &[low]), dag.get_node(ISD::BitCast, words, &[high])]
    };
    let ([a_low, a_high], [b_low, b_high]) = (halves(dag, a), halves(dag, b));
    let low = dag.get_node(ISD::Mul, words, &[a_low, b_low]);
    let high = dag.get_node(ISD::Mul, words, &[a_high, b_high]);
    get_pack_bytes(dag, low, high)
}

/// `getPack` of two `v8i16` into a `v16i8` (SSE2: `UsePackUS` for bytes):
/// packed as is when both halves already fit a byte, else masked to their low
/// bytes first.
fn get_pack_bytes(
    dag: &mut SelectionDAG,
    low: SDValue,
    high: SDValue,
) -> SDValue {
    let (bytes, words) = (EVT::Simple(MVT::V16I8), EVT::Simple(MVT::V8I16));
    let active = |dag: &SelectionDAG, value: SDValue| {
        let known = known_bits(dag, value);
        known.width - (known.zero << (128 - known.width)).leading_ones().min(known.width)
    };
    if active(dag, low) <= 8 && active(dag, high) <= 8 {
        return dag.get_node(x86isd::PACKUS, bytes, &[low, high]);
    }
    if max_significant_bits(dag, low) <= 8 && max_significant_bits(dag, high) <= 8 {
        return dag.get_node(x86isd::PACKSS, bytes, &[low, high]);
    }
    let mask = dag.get_constant_with(0xFF, words, false, false);
    let (low, high) = (dag.get_node(ISD::And, words, &[low, mask]), dag.get_node(ISD::And, words, &[high, mask]));
    dag.get_node(x86isd::PACKUS, bytes, &[low, high])
}

/// `LowerABS` for `i16`/`i32`: `x < 0 ? -x : x` as `cmov` on the flags of `0 -
/// x`.
fn lower_abs(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> SDValue {
    let vt = dag.value_type(node);
    let x = dag.operand(node, 0);
    let zero = dag.get_constant(0, vt);
    let neg = dag.get_node_multi(x86isd::SUB, &[vt, EVT::I32], &[zero, x]);
    let flags = SDValue { node: neg.node, res: 1 };
    let code = cond_code(dag, cond::NS);
    dag.get_node(x86isd::CMOV, vt, &[x, neg, code, flags])
}

/// `LowerADDSAT_SUBSAT` for a scalar `SSUBSAT` ([L29900][pin]): the signed
/// difference with overflow, and on overflow the maximum if the wrapped
/// difference is negative, else the minimum.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L29900
fn lower_ssubsat(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> SDValue {
    let vt = dag.value_type(node);
    let (x, y) = (dag.operand(node, 0), dag.operand(node, 1));
    let min = 1u128 << (vt.size_in_bits() - 1);
    let zero = dag.get_constant(0, vt);
    let result = dag.get_node_multi(ISD::SSubO, &[vt, EVT::I8], &[x, y]);
    let (difference, overflow) = (result, SDValue { node: result.node, res: 1 });
    let sat_min = dag.get_constant(min, vt);
    let sat_max = dag.get_constant(min - 1, vt);
    let negative = dag.get_setcc(EVT::I8, difference, zero, CondCode::SetLt);
    let saturated = dag.get_select(vt, negative, sat_max, sat_min);
    dag.get_select(vt, overflow, saturated, difference)
}

/// `LowerCTLZ` ([L29730][pin]): `bsr` and `xor bits-1`. A zero source is `bits`
/// through the pass-through operand of `bsr` (`hasBitScanPassThrough`,
/// `is64Bit`: `bsr` leaves its destination alone for a zero source, so `mov
/// eax, 2*bits-1; bsr eax, src`), or through a `cmov` where there is no
/// pass-through.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L29730
fn lower_ctlz(
    dag: &mut SelectionDAG,
    node: SDValue,
    bit_scan_pass_through: bool,
) -> SDValue {
    let vt = dag.value_type(node);
    let bits = u128::from(vt.size_in_bits());
    let mut op = dag.operand(node, 0);
    let mut op_vt = vt;
    if vt == EVT::I8 {
        // There is no 8-bit bsr.
        op_vt = EVT::I32;
        op = dag.get_node(ISD::ZeroExtend, op_vt, &[op]);
    }
    let is_ctlz = dag.opcode(node) == ISD::CtLz;
    let zero_answer = bits + bits - 1;
    // Check if we can safely pass a result though BSR for zero sources.
    let passes = is_ctlz && bit_scan_pass_through && !is_known_never_zero(dag, op);
    let pass_through = if passes { dag.get_constant(zero_answer, op_vt) } else { dag.get_undef(op_vt) };
    let scan = dag.get_node_multi(x86isd::BSR, &[op_vt, EVT::I32], &[pass_through, op]);
    let mut result = SDValue { node: scan.node, res: 0 };
    // Skip the CMOV where a pass-through value is used.
    if is_ctlz && !passes {
        // A zero source sets ZF: the answer is `bits`, which the xor leaves.
        let zero_answer = dag.get_constant(zero_answer, op_vt);
        let code = cond_code(dag, cond::E);
        let flags = SDValue { node: scan.node, res: 1 };
        result = dag.get_node(x86isd::CMOV, op_vt, &[result, zero_answer, code, flags]);
    }
    let last = dag.get_constant(bits - 1, op_vt);
    result = dag.get_node(ISD::Xor, op_vt, &[result, last]);
    if vt == EVT::I8 { dag.get_node(ISD::Truncate, EVT::I8, &[result]) } else { result }
}

/// `LowerCTTZ` ([L29776][pin]) for scalars: `bsf`, with `bits` for a zero
/// source passed through it (`hasBitScanPassThrough`) or selected by a `cmov`,
/// unless the source cannot be zero.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L29776
fn lower_cttz(
    dag: &mut SelectionDAG,
    node: SDValue,
    bit_scan_pass_through: bool,
) -> SDValue {
    let vt = dag.value_type(node);
    let src = dag.operand(node, 0);
    let non_zero = is_known_never_zero(dag, src);
    // Check if we can safely pass a result though BSF for zero sources.
    let passes = !non_zero && bit_scan_pass_through;
    let pass_through = if passes { dag.get_constant(u128::from(vt.size_in_bits()), vt) } else { dag.get_undef(vt) };
    let scan = dag.get_node_multi(x86isd::BSF, &[vt, EVT::I32], &[pass_through, src]);
    // Skip the CMOV if the source is never zero or a pass-through value is
    // used.
    if non_zero || passes {
        return SDValue { node: scan.node, res: 0 };
    }
    let zero_answer = dag.get_constant(u128::from(vt.size_in_bits()), vt);
    let code = cond_code(dag, cond::E);
    let flags = SDValue { node: scan.node, res: 1 };
    dag.get_node(x86isd::CMOV, vt, &[SDValue { node: scan.node, res: 0 }, zero_answer, code, flags])
}

/// `LowerPARITY` ([L33977][pin]) without POPCNT: the parity flag of an
/// 8-bit `test`, or of the xor of the two low bytes after folding the rest.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L33977
fn lower_parity(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> SDValue {
    let vt = dag.value_type(node);
    let mut x = dag.operand(node, 0);
    let known = llrm_codegen::backend::selectiondag::known_bits::known_bits(dag, x);
    let active = known.width - min_leading_zeros(&known);
    let not_parity = |dag: &mut SelectionDAG, flags: SDValue| {
        let code = cond_code(dag, cond::NP);
        let setnp = dag.get_node(x86isd::SETCC, EVT::I8, &[code, flags]);
        if vt == EVT::I8 { setnp } else { dag.get_node(ISD::ZeroExtend, vt, &[setnp]) }
    };
    if vt == EVT::I8 || active <= 8 {
        x = dag.get_zext_or_trunc(x, EVT::I8);
        let zero = dag.get_constant(0, EVT::I8);
        let flags = dag.get_node(x86isd::CMP, EVT::I32, &[x, zero]);
        return not_parity(dag, flags);
    }
    if vt != EVT::I16 {
        let sixteen = dag.get_constant(16, EVT::I8);
        let hi16 = dag.get_node(ISD::Srl, EVT::I32, &[x, sixteen]);
        x = dag.get_node(ISD::Xor, EVT::I32, &[x, hi16]);
    } else {
        x = dag.get_node(ISD::AnyExtend, EVT::I32, &[x]);
    }
    let eight = dag.get_constant(8, EVT::I8);
    let shifted = dag.get_node(ISD::Srl, EVT::I32, &[x, eight]);
    let hi = dag.get_node(ISD::Truncate, EVT::I8, &[shifted]);
    let lo = dag.get_node(ISD::Truncate, EVT::I8, &[x]);
    let xor = dag.get_node_multi(x86isd::XOR, &[EVT::I8, EVT::I32], &[lo, hi]);
    not_parity(dag, SDValue { node: xor.node, res: 1 })
}

/// `LowerCTPOP` ([L33649][pin]) for scalars: a constant source, or a value
/// with few active bits, gets a short sequence; anything else is `None`,
/// the generic expansion.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L33649
fn lower_ctpop(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let mut op = dag.operand(node, 0);
    let known = llrm_codegen::backend::selectiondag::known_bits::known_bits(dag, op);
    if known.is_constant() {
        return Some(dag.get_constant(u128::from(known.one.count_ones()), vt));
    }
    let width = known.width;
    let leading = min_leading_zeros(&known);
    let trailing = known.zero.trailing_ones();
    let active = width - leading;
    let shifted_active = width - (leading + trailing);
    let i8_amount = |dag: &mut SelectionDAG, n: u32| dag.get_constant(u128::from(n), EVT::I8);
    let shift_down = |dag: &mut SelectionDAG, op: SDValue| {
        let amount = i8_amount(dag, trailing);
        dag.get_node(ISD::Srl, vt, &[op, amount])
    };
    if shifted_active <= 2 {
        if active > 2 {
            op = shift_down(dag, op);
        }
        op = dag.get_zext_or_trunc(op, EVT::I32);
        let one = i8_amount(dag, 1);
        let half = dag.get_node(ISD::Srl, EVT::I32, &[op, one]);
        op = dag.get_node(ISD::Sub, EVT::I32, &[op, half]);
        return Some(dag.get_zext_or_trunc(op, vt));
    }
    if shifted_active <= 3 {
        if active > 3 {
            op = shift_down(dag, op);
        }
        op = dag.get_zext_or_trunc(op, EVT::I32);
        let one = i8_amount(dag, 1);
        op = dag.get_node(ISD::Shl, EVT::I32, &[op, one]);
        let table = dag.get_constant(0b1110_1001_1001_0100, EVT::I32);
        op = dag.get_node(ISD::Srl, EVT::I32, &[table, op]);
        let three = dag.get_constant(3, EVT::I32);
        op = dag.get_node(ISD::And, EVT::I32, &[op, three]);
        return Some(dag.get_zext_or_trunc(op, vt));
    }
    // The 4-bit table is an `i64` lookup, and `i64` is not legal here.
    if shifted_active <= 8 {
        let mask11 = dag.get_constant(0x1111_1111, EVT::I32);
        if active > 8 {
            op = shift_down(dag, op);
        }
        op = dag.get_zext_or_trunc(op, EVT::I32);
        let magic = dag.get_constant(0x0804_0201, EVT::I32);
        op = dag.get_node(ISD::Mul, EVT::I32, &[op, magic]);
        let three = i8_amount(dag, 3);
        op = dag.get_node(ISD::Srl, EVT::I32, &[op, three]);
        op = dag.get_node(ISD::And, EVT::I32, &[op, mask11]);
        op = dag.get_node(ISD::Mul, EVT::I32, &[op, mask11]);
        let top = i8_amount(dag, 28);
        op = dag.get_node(ISD::Srl, EVT::I32, &[op, top]);
        return Some(dag.get_zext_or_trunc(op, vt));
    }
    None
}

/// `combineFMinNumFMaxNum`, scalars: SSE's `minss`/`maxss` (`PSEUDO_FMIN`,
/// `PSEUDO_FMAX`) return the second operand when either is a NaN, so an
/// operand known to be a number goes second; else a NaN first operand is
/// selected away. Under `min_size` that takes the routine instead.
fn combine_fmin_num_fmax_num(
    dag: &mut SelectionDAG,
    node: SDValue,
    min_size: bool,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    if !matches!(vt, EVT::Simple(MVT::F32 | MVT::F64)) {
        return None;
    }
    let (first, second) = (dag.operand(node, 0), dag.operand(node, 1));
    let op = if dag.opcode(node) == ISD::FMaxNum { ISD::PseudoFMax } else { ISD::PseudoFMin };
    let flags = dag.node(node).flags;
    if flags.has(SDNodeFlags::NO_NANS) || dag.is_known_never_nan(second, false) {
        return Some(dag.get_node_flags(op, vt, &[first, second], flags));
    }
    if dag.is_known_never_nan(first, false) {
        return Some(dag.get_node_flags(op, vt, &[second, first], flags));
    }
    if min_size {
        return None;
    }
    let min_or_max = dag.get_node(op, vt, &[second, first]);
    let first_is_nan = dag.get_setcc(EVT::I8, first, first, CondCode::SetUo);
    Some(dag.get_select(vt, first_is_nan, second, min_or_max))
}

/// DEVIATE X87-SHARE (owner x87, exit 2027-03-24, checked 2026-12-24; the pin
/// canonicalizes `-X * C` to `X * -C`, [InstCombineMulDivRem.cpp#L1036][canon],
/// and shares only equal products): `a + v*(-C)` is `a - v*C` and `a - v*(-C)`
/// is `a + v*C`, exact in IEEE (`v*(-C)` is `-(v*C)`, the add of a negated
/// value the subtract). Where the product with the positive constant is already
/// in the DAG the negative one is not made, so `c*v` and `(-c)*v` are one
/// multiply on the x87 stack, not two. Off: jpeg_single +4.8% clk at -O2 and
/// +5.0% at -O3 (vsgcc harness); no other m32 program changes.
///
/// [canon]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/InstCombine/InstCombineMulDivRem.cpp#L1036
fn combine_shared_product(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let sign: u128 = match vt {
        EVT::Simple(MVT::F32) => 1 << 31,
        EVT::Simple(MVT::F64) => 1 << 63,
        _ => return None,
    };
    let add = dag.opcode(node) == ISD::FAdd;
    // `x - v*C` has the product in operand 1 only.
    let products: &[usize] = if add { &[0, 1] } else { &[1] };
    for &at in products {
        let product = dag.operand(node, at);
        if dag.opcode(product) != ISD::FMul {
            continue;
        }
        let ops = [dag.operand(product, 0), dag.operand(product, 1)];
        for k in 0..2 {
            let NodeData::ConstFp { bits } = dag.node(ops[k]).data else { continue };
            if bits & sign == 0 || dag.opcode(ops[k]) != ISD::ConstantFP {
                continue;
            }
            let mut positive = ops;
            positive[k] = dag.get_constant_fp(bits ^ sign, vt);
            let Some(twin) = dag.find_node(ISD::FMul, vt, &positive) else { continue };
            if twin.node == product.node || !dag.has_users(twin) {
                continue;
            }
            let other = dag.operand(node, 1 - at);
            let opposite = if add { ISD::FSub } else { ISD::FAdd };
            return Some(dag.get_node(opposite, vt, &[other, twin]));
        }
    }
    None
}

/// Whether `and (shift x, |c1 - c2|), mask` is no more bytes than the pair
/// `shift x, c1; shift ., c2` on a target whose own operand size is `native`
/// bits (the other of 16 and 32 pays a prefix byte). `inner_is_shl`: the pair
/// is `srl (shl x, c1), c2`, else `shl (srl x, c1), c2`.
pub(crate) fn mask_form_is_no_larger(
    inner_is_shl: bool,
    c1: u32,
    c2: u32,
    bits: u32,
    native: u32,
) -> bool {
    if c1 >= bits || c2 >= bits || bits > 32 {
        return true;
    }
    let all = (1u128 << bits) - 1;
    let mask = if inner_is_shl { ((all << c1) & all) >> c2 } else { ((all >> c1) << c2) & all };
    // Encodings, from the m16 runtime's objects: `shl cx,4` c1 e1 04, `shr
    // cx,1` d1 e9, `and cx,0x7ff8` 81 e1 f8 7f, `shl edx,16` 66 c1 e2 10,
    // `and edx,0xffff0` 66 81 e2 f0 ff 0f 00. No encoder is reachable from
    // the combiner, so the model is these forms.
    let prefix = u32::from(bits != 8 && bits != native);
    let shift = |amount: u32| if amount == 1 { 2 } else { 3 } + prefix;
    let narrow = mask < 0x80 || mask >= all - 0x7f;
    let and = if narrow || (mask == 0xff && bits > 8) || (mask == 0xffff && bits == 32) {
        3 + prefix
    } else {
        2 + if bits == 16 { 2 } else { 4 } + prefix
    };
    let diff = c1.abs_diff(c2);
    let folded = if diff == 0 { 0 } else { shift(diff) } + and;
    folded <= shift(c1) + shift(c2)
}

#[cfg(test)]
#[path = "x86_shift_pair_tests.rs"]
mod shift_pair_tests;
