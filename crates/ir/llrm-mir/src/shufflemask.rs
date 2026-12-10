// SPDX-License-Identifier: GPL-3.0-or-later
//! The kind of a `shufflevector` for the cost hooks. Translated from LLVM's
//! `ShuffleVectorInst::is*Mask`
//! ([Instructions.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/IR/Instructions.cpp#L1958))
//! and the `ShuffleVector` arm of
//! `TargetTransformInfoImplBase::getInstructionCost`
//! ([TargetTransformInfoImpl.h](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/include/llvm/Analysis/TargetTransformInfoImpl.h#L1638)).
//!
//! # How it works
//! A mask names, per result lane, a lane of the two sources (`-1`: poison).
//! `classify` is the arm: an all-poison mask, an identity and a widening that
//! pads with poison are free; otherwise the first of extract-subvector,
//! insert-subvector, reverse, transpose, broadcast, single-source, select,
//! splice, else two-source is the kind the target prices.
//!
//! ```text
//! <4 x float> a, b;  mask <3,2,1,0>  -> Reverse
//!                    mask <0,4,2,6>   -> Transpose
//!                    mask <0,5,2,7>   -> Select
//!                    mask <1,2,3,4>   -> Splice
//! ```
//!
//! # Limits
//! A replication mask (`getReplicationShuffleCost`) is not classified: it has
//! no hook here, the instruction stays unpriced.

use crate::tti::ShuffleKind;

/// What the target is asked to price.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Priced {
    /// No cost (`TCC_Free`).
    Free,
    /// `getShuffleCost(kind, ty, mask)` of the source vector (`wide`: the
    /// result's width instead).
    Shuffle { kind: ShuffleKind, mask: Vec<i32>, wide: bool },
    /// Two shuffles: `PermuteSingleSrc`/`PermuteTwoSrc` of the source at its
    /// own width, then the extract of the low lanes.
    Narrowing { first: ShuffleKind, mask: Vec<i32>, extract: Vec<i32> },
    /// A replication mask: not priced here.
    Unpriced,
}

fn single_source(
    mask: &[i32],
    lanes: i32,
) -> bool {
    let (mut lhs, mut rhs) = (false, false);
    for &lane in mask.iter().filter(|&&lane| lane != -1) {
        lhs |= lane < lanes;
        rhs |= lane >= lanes;
        if lhs && rhs {
            return false;
        }
    }
    lhs || rhs
}

fn identity(
    mask: &[i32],
    lanes: i32,
) -> bool {
    single_source(mask, lanes)
        && mask.iter().enumerate().all(|(at, &lane)| lane == -1 || lane == at as i32 || lane == lanes + at as i32)
}

fn reverse(
    mask: &[i32],
    lanes: i32,
) -> bool {
    mask.len() as i32 == lanes
        && single_source(mask, lanes)
        && lanes >= 2
        && mask
            .iter()
            .enumerate()
            .all(|(at, &lane)| lane == -1 || lane == lanes - 1 - at as i32 || lane == 2 * lanes - 1 - at as i32)
}

fn zero_splat(
    mask: &[i32],
    lanes: i32,
) -> bool {
    mask.len() as i32 == lanes
        && single_source(mask, lanes)
        && mask.iter().all(|&lane| lane == -1 || lane == 0 || lane == lanes)
}

fn select(
    mask: &[i32],
    lanes: i32,
) -> bool {
    mask.len() as i32 == lanes
        && !single_source(mask, lanes)
        && mask.iter().enumerate().all(|(at, &lane)| lane == -1 || lane == at as i32 || lane == lanes + at as i32)
}

fn transpose(
    mask: &[i32],
    lanes: i32,
) -> bool {
    let size = mask.len();
    size as i32 == lanes
        && size >= 2
        && size.is_power_of_two()
        && (mask[0] == 0 || mask[0] == 1)
        && mask[1] - mask[0] == lanes
        && (2..size).all(|at| mask[at] != -1 && mask[at] - mask[at - 2] == 2)
}

fn splice(
    mask: &[i32],
    lanes: i32,
) -> bool {
    if mask.len() as i32 != lanes {
        return false;
    }
    let mut start = -1;
    for (at, &lane) in mask.iter().enumerate() {
        let at = at as i32;
        if lane == -1 {
            continue;
        }
        if start == -1 {
            if lane < at || lanes <= lane - at {
                return false;
            }
            start = lane - at;
        } else if lane != start + at {
            return false;
        }
    }
    start != -1
}

fn extract_subvector(
    mask: &[i32],
    lanes: i32,
) -> bool {
    if !single_source(mask, lanes) || lanes <= mask.len() as i32 {
        return false;
    }
    let mut start = -1;
    for (at, &lane) in mask.iter().enumerate() {
        if lane < 0 {
            continue;
        }
        let offset = lane % lanes - at as i32;
        if start >= 0 && start != offset {
            return false;
        }
        start = offset;
    }
    0 <= start && start + mask.len() as i32 <= lanes
}

fn insert_subvector(
    mask: &[i32],
    lanes: i32,
) -> bool {
    let size = mask.len() as i32;
    if size < lanes || single_source(mask, lanes) {
        return false;
    }
    let (mut lo0, mut hi0, mut lo1, mut hi1) = (size, 0, size, 0);
    let (mut identity0, mut identity1) = (true, true);
    for (at, &lane) in mask.iter().enumerate() {
        let at = at as i32;
        if lane < 0 {
            continue;
        }
        if lane < lanes {
            (lo0, hi0) = (lo0.min(at), hi0.max(at + 1));
            identity0 &= lane == at;
        } else {
            (lo1, hi1) = (lo1.min(at), hi1.max(at + 1));
            identity1 &= lane == at + lanes;
        }
    }
    let in_place = |lo: i32, hi: i32| identity_slice(&mask[lo as usize..hi as usize], lanes);
    (identity0 && in_place(lo1, hi1)) || (identity1 && in_place(lo0, hi0))
}

/// `isIdentityMaskImpl` of a slice: each lane is its own index, from one
/// source.
fn identity_slice(
    mask: &[i32],
    lanes: i32,
) -> bool {
    identity(mask, lanes)
}

/// The arm of `getInstructionCost` for a `shufflevector` of `lanes`-lane
/// sources by `mask`; `unary`: the second source is undef or poison.
pub fn classify(
    mask: &[i32],
    lanes: i32,
    unary: bool,
) -> Priced {
    use ShuffleKind::*;
    let shuffle = |kind, mask: &[i32], wide| Priced::Shuffle { kind, mask: mask.to_vec(), wide };
    if mask.iter().all(|&lane| lane < 0) {
        return Priced::Free;
    }
    let size = mask.len() as i32;
    if size != lanes {
        let padded = size > lanes
            && identity(&mask[..lanes as usize], lanes)
            && mask[lanes as usize..].iter().all(|&lane| lane == -1);
        if padded {
            return Priced::Free;
        }
        if extract_subvector(mask, lanes) {
            return shuffle(ExtractSubvector, mask, false);
        }
        if insert_subvector(mask, lanes) {
            return shuffle(InsertSubvector, mask, false);
        }
        if is_replication(mask) {
            return Priced::Unpriced;
        }
        let kind = if unary { PermuteSingleSrc } else { PermuteTwoSrc };
        if size > lanes {
            // Widening: the sources are padded to the result's width.
            let adjusted: Vec<i32> =
                mask.iter().map(|&lane| if lane >= lanes { lane + (size - lanes) } else { lane }).collect();
            return shuffle(kind, &adjusted, true);
        }
        // Narrowing: shuffle at the source's width, then extract the low lanes.
        let mut first = mask.to_vec();
        first.resize(lanes as usize, -1);
        return Priced::Narrowing { first: kind, mask: first, extract: (0..size).collect() };
    }
    if identity(mask, lanes) {
        return Priced::Free;
    }
    if reverse(mask, lanes) {
        return shuffle(Reverse, mask, false);
    }
    if transpose(mask, lanes) {
        return shuffle(Transpose, mask, false);
    }
    if zero_splat(mask, lanes) {
        return shuffle(Broadcast, mask, false);
    }
    if single_source(mask, lanes) {
        return shuffle(PermuteSingleSrc, mask, false);
    }
    if insert_subvector(mask, lanes) {
        return shuffle(InsertSubvector, mask, false);
    }
    if select(mask, lanes) {
        return shuffle(Select, mask, false);
    }
    if splice(mask, lanes) {
        return shuffle(Splice, mask, false);
    }
    shuffle(PermuteTwoSrc, mask, false)
}

/// `isReplicationMask`: each of `VF` source lanes repeated `factor` times in
/// order (poison lanes allowed).
fn is_replication(mask: &[i32]) -> bool {
    let size = mask.len();
    (2..=size)
        .filter(|factor| size % factor == 0)
        .any(
            |factor| {
                let vf = size / factor;
                mask.iter().enumerate().all(|(at, &lane)| lane == -1 || lane == (at / factor) as i32) && vf >= 1
            },
        )
}

#[cfg(test)]
mod tests {
    use ShuffleKind::*;

    use super::*;

    fn kind(
        mask: &[i32],
        lanes: i32,
    ) -> Option<ShuffleKind> {
        match classify(mask, lanes, false) {
            Priced::Shuffle { kind, .. } => Some(kind),
            _ => None,
        }
    }

    #[test]
    fn the_same_width_masks_are_the_pins_kinds() {
        assert_eq!(kind(&[3, 2, 1, 0], 4), Some(Reverse));
        assert_eq!(kind(&[0, 4, 2, 6], 4), Some(Transpose));
        assert_eq!(kind(&[0, 0, 0, 0], 4), Some(Broadcast));
        assert_eq!(kind(&[2, 0, 3, 1], 4), Some(PermuteSingleSrc));
        assert_eq!(kind(&[0, 5, 2, 7], 4), Some(Select));
        assert_eq!(kind(&[1, 2, 3, 4], 4), Some(Splice));
        assert_eq!(kind(&[0, 1, 4, 6], 4), Some(PermuteTwoSrc));
    }

    #[test]
    fn identity_poison_and_padding_are_free() {
        assert_eq!(classify(&[0, 1, 2, 3], 4, true), Priced::Free);
        assert_eq!(classify(&[-1, -1, -1, -1], 4, true), Priced::Free);
        assert_eq!(classify(&[0, 1, 2, 3, -1, -1, -1, -1], 4, true), Priced::Free);
    }

    #[test]
    fn a_changed_width_is_a_subvector_or_a_permute_at_the_wider_width() {
        assert_eq!(
            classify(&[2, 3], 4, true),
            Priced::Shuffle { kind: ExtractSubvector, mask: vec![2, 3], wide: false }
        );
        assert_eq!(kind(&[0, 1, 4, 5], 2), Some(InsertSubvector));
        assert_eq!(
            classify(&[1, 0, 3, 2, 5, 4, 7, 6], 4, false),
            Priced::Shuffle { kind: PermuteTwoSrc, mask: vec![1, 0, 3, 2, 9, 8, 11, 10], wide: true }
        );
        assert!(matches!(classify(&[3, 1], 4, true), Priced::Narrowing { .. }));
    }
}
