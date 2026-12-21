//! `VectorUtils`: which intrinsic calls a vectorizer may widen.
//!
//! A translation of LLVM `d1106deb71cc` `VectorUtils.cpp`:
//! `getVectorIntrinsicIDForCall`
//! ([L234](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Analysis/VectorUtils.cpp#L234)),
//! `isTriviallyVectorizable` (L46) and `isVectorIntrinsicWithScalarOpAtArg`
//! (L142), and `processShuffleMasks`
//! ([L708](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Analysis/VectorUtils.cpp#L708)).
//! Users: `LoopAccessInfo` (a widenable call reads no memory the
//! analysis must order) and `LoopVectorizationLegality` (the call arm of
//! `canVectorizeInstrs`).
//!
//! # Example
//! `%m = call i16 @llvm.smax.i16(i16 %v, i16 7)` is trivially vectorizable;
//! `llvm.ctlz.i32(%v, i1 false)` is too, its second argument staying scalar.
//!
//! # DEVIATE rows
//! - VU1 `llvm.powi` and `llvm.ldexp` (a scalar operand that is not an
//!   immediate): MIR has no intrinsic for them, so a call of either is not an
//!   intrinsic here. Exit: when MIR names them.
//! - VU2 the `VFDatabase` and `isTLIScalarize` ways of accepting a call: no
//!   vector function mappings exist.

use llrm_mir::intrinsics::{BitCount, Intrinsic};
use llrm_mir::module::InstId;
use llrm_mir::opcode::Opcode;

use crate::scev::Cx;

/// `getVectorIntrinsicIDForCall(Call, TLI) != not_intrinsic`, as the
/// intrinsic: a call of one that is trivially vectorizable, or
/// `lifetime.start`/`end`, `assume` or `noalias.scope.decl`, which the pin lets
/// through the same way (`sideeffect` and `pseudoprobe` are not in MIR).
pub fn get_vector_intrinsic_id_for_call(
    cx: &Cx,
    inst: InstId,
) -> Option<Intrinsic> {
    if !matches!(cx.function.instruction(inst).opcode, Opcode::Call(_)) {
        return None;
    }
    cx.query(None)
        .intrinsic(inst)
        .filter(
            |&id| is_trivially_vectorizable(id)
                || matches!(
                    id,
                    Intrinsic::LifetimeStart | Intrinsic::LifetimeEnd | Intrinsic::Assume | Intrinsic::NoAliasScopeDecl
                ),
        )
}

/// `isTriviallyVectorizable`: the intrinsic computes each lane from the same
/// lane of its arguments.
pub fn is_trivially_vectorizable(id: Intrinsic) -> bool {
    matches!(
        id,
        Intrinsic::WithOverflow { .. }
            | Intrinsic::Saturating { .. }
            | Intrinsic::MinMax { .. }
            | Intrinsic::Fixed { divide: false }
            | Intrinsic::FixedMul { .. }
            | Intrinsic::BitCount(_)
            | Intrinsic::ByteSwap
            | Intrinsic::BitReverse
            | Intrinsic::FunnelShift { .. }
            | Intrinsic::Abs
            | Intrinsic::Compare { .. }
            | Intrinsic::FMulAdd
            | Intrinsic::Fma
            | Intrinsic::Ldexp
            | Intrinsic::Frexp
            | Intrinsic::CopySign
            | Intrinsic::Unary(_)
            | Intrinsic::Binary(_)
            | Intrinsic::LRint
            | Intrinsic::LLRint
            | Intrinsic::LRound
            | Intrinsic::LLRound
    )
}

/// `isVectorIntrinsicWithScalarOpAtArg`: the argument at `index` stays a
/// scalar in the vector call (the zero-poison flag of `ctlz`, `cttz` and `abs`,
/// the scale of the fixed-point operations).
pub fn is_vector_intrinsic_with_scalar_op_at_arg(
    id: Intrinsic,
    index: usize,
) -> bool {
    match id {
        Intrinsic::BitCount(BitCount::LeadingZeros | BitCount::TrailingZeros) | Intrinsic::Abs => index == 1,
        Intrinsic::Fixed { divide: false } | Intrinsic::FixedMul { .. } => index == 2,
        _ => false,
    }
}

/// One action of `processShuffleMasks`, in the order the pin calls it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShuffleStep {
    /// `NoInputAction`: the destination reads no source.
    NoInput,
    /// `SingleInputAction`: a permutation of source `src`.
    Single { mask: Vec<i32>, src: usize },
    /// `ManyInputsAction`: a shuffle of sources `first` and `second` (the
    /// second index of a source is `src_regs` more for the second operand of
    /// the shuffle); `new_reg` marks the first step of a destination. A later
    /// step reads the result of the earlier one at `first`.
    Many { mask: Vec<i32>, first: usize, second: usize, new_reg: bool },
}

/// `processShuffleMasks`: splits `mask` over `src_regs` sources and
/// `dest_regs` destinations and lists, for each of the first `used_regs`
/// destinations, the shuffles of at most two registers that build it. The pin
/// calls back; the steps are returned, as `(destination, step)`, in call order.
pub fn process_shuffle_masks(
    mask: &[i32],
    src_regs: usize,
    dest_regs: usize,
    used_regs: usize,
) -> Vec<(usize, ShuffleStep)> {
    let size = mask.len() as i32;
    let dest_size = mask.len() / dest_regs;
    let src_size = mask.len() / src_regs;
    // `Res[dest][slot]`: the mask of the slice of the destination that reads
    // the source `slot`; empty if it reads none.
    let mut res: Vec<Vec<Vec<i32>>> = vec![vec![Vec::new(); 2 * src_regs]; dest_regs];
    for (dest, reg_masks) in res.iter_mut().enumerate() {
        for k in 0..dest_size {
            let at = dest * dest_size + k;
            if at == mask.len() {
                break;
            }
            if mask[at] >= 2 * size || mask[at] < 0 {
                continue;
            }
            let mask_idx = (mask[at] % size) as usize;
            let slot = mask_idx / src_size + if mask[at] >= size { src_regs } else { 0 };
            if reg_masks[slot].is_empty() {
                reg_masks[slot] = vec![-1; dest_size];
            }
            reg_masks[slot][k] = (mask_idx % src_size) as i32;
        }
    }
    let mut steps = Vec::new();
    for (dest, regs) in res.iter_mut().enumerate().take(used_regs) {
        let used: Vec<usize> = (0..regs.len()).filter(|&slot| !regs[slot].is_empty()).collect();
        match used.len() {
            0 => steps.push((dest, ShuffleStep::NoInput)),
            1 => steps.push((dest, ShuffleStep::Single { mask: regs[used[0]].clone(), src: used[0] })),
            _ => {
                // The first two registers merge into one shuffle of two, which
                // the next register joins, and so on.
                let combine = |first: &mut Vec<i32>, second: &[i32]| {
                    let width = first.len() as i32;
                    for (lane, &value) in second.iter().enumerate() {
                        if value >= 0 {
                            debug_assert!(first[lane] < 0, "an undefined mask element");
                            first[lane] = value + width;
                        }
                    }
                };
                let normalize = |mask: &mut [i32]| {
                    for (lane, value) in mask.iter_mut().enumerate() {
                        if *value >= 0 {
                            *value = lane as i32;
                        }
                    }
                };
                let mut new_reg = true;
                loop {
                    let (mut first, mut second): (Option<usize>, Option<usize>) = (None, None);
                    for slot in 0..regs.len() {
                        if regs[slot].is_empty() {
                            continue;
                        }
                        if first == second {
                            first = Some(slot);
                            continue;
                        }
                        let (f, s) = (first.expect("a first register"), slot);
                        let second_mask = regs[s].clone();
                        combine(&mut regs[f], &second_mask);
                        steps.push((dest, ShuffleStep::Many { mask: regs[f].clone(), first: f, second: s, new_reg }));
                        new_reg = false;
                        normalize(&mut regs[f]);
                        regs[s].clear();
                        second = first;
                    }
                    if let (Some(f), Some(s)) = (first, second)
                        && f != s
                    {
                        let first_mask = regs[f].clone();
                        combine(&mut regs[s], &first_mask);
                        steps.push((dest, ShuffleStep::Many { mask: regs[s].clone(), first: s, second: f, new_reg }));
                        new_reg = false;
                        regs[f].clear();
                        normalize(&mut regs[s]);
                    }
                    if second.is_none() {
                        break;
                    }
                }
            }
        }
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flag_of_a_count_and_the_scale_of_a_fixed_multiply_stay_scalar() {
        assert!(is_vector_intrinsic_with_scalar_op_at_arg(Intrinsic::BitCount(BitCount::LeadingZeros), 1));
        assert!(is_vector_intrinsic_with_scalar_op_at_arg(Intrinsic::Abs, 1));
        assert!(is_vector_intrinsic_with_scalar_op_at_arg(Intrinsic::Fixed { divide: false }, 2));
        assert!(!is_vector_intrinsic_with_scalar_op_at_arg(Intrinsic::MinMax { signed: true, max: true }, 1));
        assert!(!is_vector_intrinsic_with_scalar_op_at_arg(Intrinsic::BitCount(BitCount::Population), 0));
    }

    #[test]
    fn a_memory_intrinsic_is_not_trivially_vectorizable() {
        assert!(!is_trivially_vectorizable(Intrinsic::MemCpy));
        assert!(is_trivially_vectorizable(Intrinsic::MinMax { signed: false, max: false }));
        assert!(is_trivially_vectorizable(Intrinsic::FixedMul { signed: false, saturating: false }));
        // `sdiv.fix` is not in the pin's list.
        assert!(!is_trivially_vectorizable(Intrinsic::Fixed { divide: true }));
    }

    #[test]
    fn a_destination_reading_three_sources_is_two_shuffles_of_two() {
        // Four-lane registers; the first reads lane 0 and 3 of source 0, and
        // one lane each of sources 1 and 2.
        let mut mask = vec![-1; 16];
        mask[..4].copy_from_slice(&[0, 4, 8, 1]);
        assert_eq!(
            process_shuffle_masks(&mask, 4, 4, 1),
            [
                (0, ShuffleStep::Many { mask: vec![0, 4, -1, 1], first: 0, second: 1, new_reg: true }),
                (0, ShuffleStep::Many { mask: vec![0, 1, 4, 3], first: 0, second: 2, new_reg: false }),
            ]
        );
    }

    #[test]
    fn a_destination_reading_one_source_is_one_permutation_and_none_reads_nothing() {
        let mut mask = vec![-1; 16];
        mask[..4].copy_from_slice(&[7, -1, 5, 4]);
        assert_eq!(
            process_shuffle_masks(&mask, 4, 4, 1),
            [(0, ShuffleStep::Single { mask: vec![3, -1, 1, 0], src: 1 })]
        );
        assert_eq!(process_shuffle_masks(&[-1; 16], 4, 4, 1), [(0, ShuffleStep::NoInput)]);
    }
}
