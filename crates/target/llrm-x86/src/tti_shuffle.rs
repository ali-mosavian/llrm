//! `X86TTIImpl::getShuffleCost` at `-mcpu=x86-64` (SSE2: no SSSE3, SSE4.1 or
//! AVX) of a vector one register holds: 2 or 4 lanes of 32 or 64 bits
//! (`<2 x float>` and `<2 x i32>` are widened to the register, as the pin's
//! `getTypeLegalizationCost` does).
//!
//! DEVIATE X86SHUF-SPLIT (owner x86, exit 2026-12-31): a vector of several
//! registers, a shuffle of another length and a lane of 8 or 16 bits are not
//! priced (the pin splits them by register, `processShuffleMasks`), nor is a
//! `<2 x double>` (the target's wiring: its shuffle's store is refused).
//!
//! # How it works
//! The pin's order: the kind the mask is (`improveShuffleKindFromMask`), the
//! `SK_InsertSubvector` rules (an aligned subvector, `movss`), a single defined
//! lane in a register (`TCC_Basic`), `SSE2ShuffleTbl`, then SSE1: a four-lane
//! float mask whose pairs each read one source is `shufps`, else
//! `SSE1ShuffleTbl`. `tti_shuffle_oracle.txt` (`tti_shuffle_oracle.py`) is the
//! pin's cost of every mask of every type priced here; a test compares them.
//!
//! # Example
//! `<4 x float>` by `<0, 0, 0, 0>` is a broadcast, 1; by `<0, 4, 1, 5>` two
//! sources, 2 (the pairs `0, 4` read different ones, so not `shufps`).

use llrm_mir::tti::{Cost, CostKind, ShuffleKind, Ty, VectorTy};

const POISON: i32 = -1;

/// Whether every defined lane of `mask` reads one source of `n` lanes, and at
/// least one is defined (`isSingleSourceMask`).
pub(crate) fn single_source(
    mask: &[i32],
    n: i32,
) -> bool {
    let lower = mask.iter().any(|&m| (0..n).contains(&m));
    let upper = mask.iter().any(|&m| m >= n);
    lower != upper
}

/// `isIdentityMaskImpl`.
#[cfg(test)]
pub(crate) fn identity(
    mask: &[i32],
    n: i32,
) -> bool {
    single_source(mask, n) && mask.iter().enumerate().all(|(i, &m)| m == POISON || m == i as i32 || m == n + i as i32)
}

/// `isReverseMask`.
pub(crate) fn is_reverse(
    mask: &[i32],
    n: i32,
) -> bool {
    n >= 2
        && single_source(mask, n)
        && mask.iter().enumerate().all(|(i, &m)| m == POISON || m == n - 1 - i as i32 || m == 2 * n - 1 - i as i32)
}

/// `isZeroEltSplatMask`.
pub(crate) fn is_zero_splat(
    mask: &[i32],
    n: i32,
) -> bool {
    single_source(mask, n) && mask.iter().all(|&m| m == POISON || m == 0 || m == n)
}

/// `isSelectMask`.
pub(crate) fn select(
    mask: &[i32],
    n: i32,
) -> bool {
    !single_source(mask, n) && mask.iter().enumerate().all(|(i, &m)| m == POISON || m == i as i32 || m == n + i as i32)
}

/// `isTransposeMask`.
pub(crate) fn transpose(
    mask: &[i32],
    n: i32,
) -> bool {
    n >= 2
        && (n as u32).is_power_of_two()
        && matches!(mask[0], 0 | 1)
        && mask[1] - mask[0] == n
        && (2..mask.len()).all(|i| mask[i] != POISON && mask[i] - mask[i - 2] == 2)
}

/// `isSpliceMask`: lanes `start..start + n` of the two sources side by side.
pub(crate) fn splice(
    mask: &[i32],
    n: i32,
) -> bool {
    let mut start = None;
    for (i, &m) in mask.iter().enumerate() {
        match (m, start) {
            (POISON, _) => {}
            (m, None) => {
                if m < i as i32 || n <= m - i as i32 {
                    return false;
                }
                start = Some(m - i as i32);
            }
            (m, Some(start)) if m != start + i as i32 => return false,
            _ => {}
        }
    }
    start.is_some()
}

/// `isInsertSubvectorMask` of a two-source mask of `n` lanes: the length and
/// index of the run of one source's low lanes laid over the other source,
/// which stays in place.
pub(crate) fn insert_subvector(
    mask: &[i32],
    n: i32,
) -> Option<(i32, i32)> {
    if single_source(mask, n) {
        return None;
    }
    let lane_of = |source_1: bool| move |&(_, &m): &(usize, &i32)| m != POISON && (m >= n) == source_1;
    let in_place = |source_1: bool| {
        mask.iter().enumerate().filter(lane_of(source_1)).all(|(i, &m)| m == i as i32 + if source_1 { n } else { 0 })
    };
    let span = |source_1: bool| {
        let at: Vec<usize> = mask.iter().enumerate().filter(lane_of(source_1)).map(|(i, _)| i).collect();
        (at[0], at[at.len() - 1] + 1)
    };
    let low_lanes = |source_1: bool| {
        let (lo, hi) = span(source_1);
        let run = &mask[lo..hi];
        let placed = single_source(run, n)
            && run.iter().enumerate().all(|(j, &m)| m == POISON || m == j as i32 || m == n + j as i32);
        placed.then_some(((hi - lo) as i32, lo as i32))
    };
    if in_place(false)
        && let Some(found) = low_lanes(true)
    {
        return Some(found);
    }
    if in_place(true) { low_lanes(false) } else { None }
}

/// `improveShuffleKindFromMask` of a shuffle of `n`-lane vectors by a mask
/// of `n` lanes: the kind, and for an insert of a subvector its length and
/// index.
fn improved(
    kind: ShuffleKind,
    mask: &[i32],
    n: i32,
) -> (ShuffleKind, Option<(i32, i32)>) {
    use ShuffleKind as K;
    match kind {
        K::PermuteSingleSrc => {
            let defined: Vec<i32> = mask.iter().copied().filter(|&m| m != POISON).collect();
            // `isSplatMask`: one lane, read at least twice.
            let splat = defined.len() >= 2 && defined.iter().all(|&m| m == defined[0]);
            let reverse = is_reverse(mask, n);
            let zero_splat = is_zero_splat(mask, n);
            if reverse {
                (K::Reverse, None)
            } else if zero_splat || splat {
                (K::Broadcast, None)
            } else {
                (kind, None)
            }
        }
        K::PermuteTwoSrc => {
            if mask.iter().all(|&m| m < n) {
                return improved(K::PermuteSingleSrc, mask, n);
            }
            if n > 2
                && let Some((len, at)) = insert_subvector(mask, n)
                && at + len <= n
            {
                return (K::InsertSubvector, Some((len, at)));
            }
            let kind = if select(mask, n) {
                K::Select
            } else if transpose(mask, n) {
                K::Transpose
            } else if splice(mask, n) {
                K::Splice
            } else {
                kind
            };
            (kind, None)
        }
        other => (other, None),
    }
}

/// `SSE2ShuffleTbl` and `SSE1ShuffleTbl` of a register of `lanes` 32 or 64-bit
/// lanes: one instruction where a lane is moved (`shufpd`, `pshufd`,
/// `shufps`), two where the lanes of two registers are blended or spliced.
fn table(
    kind: ShuffleKind,
    lanes: u32,
) -> Option<i64> {
    use ShuffleKind as K;
    Some(match (kind, lanes) {
        (K::Broadcast | K::Reverse | K::PermuteSingleSrc, _) => 1,
        (K::Select | K::Splice | K::PermuteTwoSrc, 2) => 1,
        (K::Select | K::Splice | K::PermuteTwoSrc, 4) => 2,
        _ => return None,
    })
}

/// `X86TTIImpl::getShuffleCost` of a `kind` shuffle of `ty` by `mask` (empty:
/// the table's row of the kind). `None`: not priced.
pub(crate) fn shuffle_cost(
    kind: ShuffleKind,
    ty: VectorTy,
    mask: &[i32],
    _cost_kind: CostKind,
) -> Option<Cost> {
    use ShuffleKind as K;
    let bits = match ty.lane {
        Ty::Float | Ty::Int(32) => 32,
        Ty::Double | Ty::Int(64) => 64,
        _ => return None,
    };
    let n = ty.count as i32;
    if !matches!(ty.count, 2 | 4) || ty.count * bits > 128 {
        return None;
    }
    if (!mask.is_empty() && mask.len() != ty.count as usize) || mask.iter().any(|&m| m < POISON || m >= 2 * n) {
        return None;
    }
    // The register: 128 bits of lanes (a `<2 x float>` is widened to it).
    let lanes = 128 / bits;
    let float = ty.lane == Ty::Float;
    let (mut kind, subvector) = if mask.is_empty() { (kind, None) } else { improved(kind, mask, n) };
    if matches!(kind, K::ExtractSubvector | K::InsertSubvector) && subvector.is_none() {
        return None;
    }
    if kind == K::Transpose {
        kind = K::PermuteTwoSrc;
    }
    if let (K::InsertSubvector, Some((len, at))) = (kind, subvector) {
        // The subvector widens to a register unless it is one lane.
        if len > 1 && at % lanes as i32 == 0 {
            return Some(Cost::of(1));
        }
        // `movss`, or `insertps` with SSE4.1.
        if float && len == 1 && at == 0 && ty.count == 4 {
            return Some(Cost::of(1));
        }
        kind = if at == 0 { K::Select } else { K::PermuteTwoSrc };
    }
    // A single lane of a register moved around.
    if ty.count * bits == 128
        && mask.len() == ty.count as usize
        && mask.iter().filter(|&&m| m == POISON).count() == mask.len() - 1
    {
        return Some(Cost::of(1));
    }
    // `shufps`: both pairs of lanes come from one source each.
    if float && mask.len() == 4 {
        let pair = |x: i32, y: i32| x < 0 || y < 0 || (x & 4) == (y & 4);
        if pair(mask[0], mask[1]) && pair(mask[2], mask[3]) {
            return Some(Cost::of(1));
        }
    }
    table(kind, lanes).map(Cost::of)
}
