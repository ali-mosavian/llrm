//! `X86TTIImpl::getShuffleCost` at `-mcpu=x86-64` (SSE2: no SSSE3, SSE4.1 or
//! AVX) of a vector of lanes of 8 to 64 bits, or of `i1` up to 16 lanes, of
//! one register or more (a vector under a register widens to it, a longer one
//! splits into registers, as the pin's `getTypeLegalizationCost` does).
//!
//! DEVIATE X86SHUF-SPLIT (owner x86, exit 2026-12-31): a shuffle whose mask
//! is not the vector's length (other than an extract of a run or a
//! concatenation) and a mask of more than 16 `i1` lanes are not priced.
//!
//! # How it works
//! The pin's order: the kind the mask is (`improveShuffleKindFromMask`), the
//! `SK_InsertSubvector` rules (an aligned subvector, `movss`), the sub-register
//! tables of 8 and 16-bit lanes, the split by register (`processShuffleMasks`:
//! each destination register is one source's permute, or the merge of two), a
//! single defined lane in a register (`TCC_Basic`), `SSE2ShuffleTbl`, then
//! SSE1: a four-lane float mask whose pairs each read one source is `shufps`,
//! else `SSE1ShuffleTbl`. `tti_shuffle_oracle.txt` (every mask of the one-
//! register types) and `tti_shuffle_wide_oracle.txt` (shaped and sampled masks
//! of the rest) are the pin's cost of each, in every cost kind; tests compare
//! them.
//!
//! # Example
//! `<4 x float>` by `<0, 0, 0, 0>` is a broadcast, 1; by `<0, 4, 1, 5>` two
//! sources, 2 (the pairs `0, 4` read different ones, so not `shufps`). A
//! broadcast of `<8 x float>` is 1 too (every destination register is the
//! same one); its reverse is 2 (one permute for each register).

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

/// `isIdentityMask`.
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

/// What `getTypeLegalizationCost` makes of a vector: `registers` registers
/// (`LT.first`) of `lanes` lanes of `bits` bits (`LT.second`).
#[derive(Clone, Copy)]
struct Legal {
    registers: u32,
    lanes: u32,
    bits: u32,
}

/// The width of a lane the tables have rows for.
fn lane_bits(lane: Ty) -> Option<u32> {
    match lane {
        Ty::Int(8) => Some(8),
        Ty::Int(16) => Some(16),
        Ty::Float | Ty::Int(32) => Some(32),
        Ty::Double | Ty::Int(64) => Some(64),
        _ => None,
    }
}

/// The legal form of a vector of `count` lanes: an odd length widens to the
/// next power of two, one within a register widens to it, and one past a
/// register splits into whole registers. A mask (`i1` lanes up to 16) is
/// promoted to lanes that fill the register; a wider one is not priced.
fn legalize(
    lane: Ty,
    count: u32,
) -> Option<Legal> {
    if count < 2 {
        return None;
    }
    if lane == Ty::Int(1) {
        let width = count.next_power_of_two();
        return (width <= 16).then(|| Legal { registers: 1, lanes: width, bits: 128 / width });
    }
    let bits = lane_bits(lane)?;
    let total = count.next_power_of_two() * bits;
    Some(Legal { registers: total.div_ceil(128).max(1), lanes: 128 / bits, bits })
}

/// The column of a cost row the cost kind reads.
fn column(kind: CostKind) -> usize {
    match kind {
        CostKind::RecipThroughput => 0,
        CostKind::Latency => 1,
        CostKind::CodeSize => 2,
        CostKind::SizeAndLatency => 3,
    }
}

/// `SSE2ShuffleTbl` and `SSE1ShuffleTbl`: the row of a register of 8 to 64-bit
/// lanes. One instruction moves a lane of 32 or 64 bits (`shufpd`, `pshufd`,
/// `shufps`) and two blend or splice two registers; the narrower lanes go by
/// `pshuflw`, `pshufhw`, `pshufd` and unpacks.
fn table(
    kind: ShuffleKind,
    bits: u32,
) -> Option<[i64; 4]> {
    use ShuffleKind as K;
    Some(match (bits, kind) {
        (64, K::Broadcast | K::Reverse | K::Select | K::Splice | K::PermuteSingleSrc | K::PermuteTwoSrc) => [1; 4],
        (32, K::Broadcast | K::Reverse | K::PermuteSingleSrc) => [1; 4],
        (32, K::Select | K::Splice | K::PermuteTwoSrc) => [2; 4],
        (16, K::Broadcast) => [1, 2, 2, 2],
        (16, K::Reverse) => [2, 3, 3, 3],
        (16, K::Select) => [2, 2, 3, 3],
        (16, K::Splice) => [3; 4],
        (16, K::PermuteSingleSrc) => [3, 5, 5, 5],
        (16, K::PermuteTwoSrc) => [6, 8, 8, 8],
        (8, K::Broadcast) => [2, 3, 3, 4],
        (8, K::Reverse) => [5, 6, 11, 11],
        (8, K::Select) => [2, 2, 3, 3],
        (8, K::Splice) => [3; 4],
        (8, K::PermuteSingleSrc) => [8, 10, 10, 10],
        (8, K::PermuteTwoSrc) => [11, 13, 13, 13],
        _ => return None,
    })
}

/// `SSE2SubVectorShuffleTbl`: the vectors of 8 and 16-bit lanes under a
/// register, which are cheap to shuffle where there is no `pshufb`.
fn sub_vector_table(
    kind: ShuffleKind,
    bits: u32,
    count: u32,
) -> Option<i64> {
    use ShuffleKind as K;
    Some(match (kind, bits, count) {
        (K::Broadcast, 16, 4 | 2) | (K::Broadcast, 8, 2) => 1,
        (K::Broadcast, 8, 8 | 4) => 2,
        (K::Reverse, 16, 4 | 2) | (K::Reverse, 8, 2) => 1,
        (K::Reverse, 8, 4) => 3,
        (K::Splice, 16, 4 | 2) | (K::Splice, 8, 4 | 2) => 2,
        (K::PermuteTwoSrc, 16, 4 | 2) | (K::PermuteTwoSrc, 8, 2) => 2,
        (K::PermuteTwoSrc, 8, 8) => 7,
        (K::PermuteTwoSrc, 8, 4) => 4,
        (K::PermuteSingleSrc, 16, 4 | 2) | (K::PermuteSingleSrc, 8, 2) => 1,
        (K::PermuteSingleSrc, 8, 8) => 5,
        (K::PermuteSingleSrc, 8, 4) => 3,
        _ => return None,
    })
}

/// What `processShuffleMasks` hands its callbacks for a mask split by register.
enum Piece {
    /// One source register builds the destination: its mask and source
    /// register.
    Single(Vec<i32>, usize),
    /// Two registers are merged: the mask over both.
    Two(Vec<i32>),
}

/// `llvm::processShuffleMasks` (`VectorUtils.cpp`): the mask of `regs`
/// registers split by destination register, the pieces in the order the pin's
/// callbacks see them.
fn split_by_register(
    mask: &[i32],
    regs: usize,
) -> Vec<Piece> {
    let size = mask.len();
    let reg_size = size / regs;
    let mut per_dest: Vec<Vec<Vec<i32>>> = vec![vec![Vec::new(); 2 * regs]; regs];
    for (d, from) in per_dest.iter_mut().enumerate() {
        for k in 0..reg_size {
            let at = d * reg_size + k;
            if at == size {
                break;
            }
            let m = mask[at];
            if m >= 2 * size as i32 || m == POISON {
                continue;
            }
            let lane = m as usize % size;
            let src = lane / reg_size + if m as usize >= size { regs } else { 0 };
            if from[src].is_empty() {
                from[src] = vec![POISON; reg_size];
            }
            from[src][k] = (lane % reg_size) as i32;
        }
    }
    let mut pieces = Vec::new();
    for from in &mut per_dest {
        let used: Vec<usize> = (0..from.len()).filter(|&i| !from[i].is_empty()).collect();
        match used.len() {
            0 => {}
            1 => pieces.push(Piece::Single(from[used[0]].clone(), used[0])),
            _ => merge_registers(from, &mut pieces),
        }
    }
    pieces
}

/// The `default` arm of `processShuffleMasks`: registers merged two at a time,
/// the merged one taking part in the next pass.
fn merge_registers(
    from: &mut [Vec<i32>],
    pieces: &mut Vec<Piece>,
) {
    let combine = |first: &mut Vec<i32>, second: &[i32]| {
        let width = first.len() as i32;
        for (lane, &m) in second.iter().enumerate() {
            if m != POISON {
                first[lane] = m + width;
            }
        }
    };
    let normalize = |mask: &mut Vec<i32>| {
        for (lane, m) in mask.iter_mut().enumerate() {
            if *m != POISON {
                *m = lane as i32;
            }
        }
    };
    loop {
        let (mut first, mut second): (i32, i32) = (-1, -1);
        for i in 0..from.len() {
            if from[i].is_empty() {
                continue;
            }
            if first == second {
                first = i as i32;
                continue;
            }
            let other = from[i].clone();
            combine(&mut from[first as usize], &other);
            pieces.push(Piece::Two(from[first as usize].clone()));
            normalize(&mut from[first as usize]);
            from[i].clear();
            second = first;
        }
        if first != second && second >= 0 {
            let other = from[first as usize].clone();
            combine(&mut from[second as usize], &other);
            pieces.push(Piece::Two(from[second as usize].clone()));
            from[first as usize].clear();
            normalize(&mut from[second as usize]);
        }
        if second < 0 {
            break;
        }
    }
}

/// `X86TTIImpl::getShuffleCost` of a `kind` shuffle of `ty` by `mask` (empty:
/// the table's row of the kind). `None`: not priced.
pub(crate) fn shuffle_cost(
    kind: ShuffleKind,
    ty: VectorTy,
    mask: &[i32],
    cost_kind: CostKind,
) -> Option<Cost> {
    cost(kind, ty, mask, cost_kind).map(Cost::of)
}

fn cost(
    kind: ShuffleKind,
    ty: VectorTy,
    mask: &[i32],
    cost_kind: CostKind,
) -> Option<i64> {
    use ShuffleKind as K;
    let lt = legalize(ty.lane, ty.count)?;
    let n = ty.count as i32;
    // `getInstructionCost` of a concatenation (the identity of twice the
    // source's lanes, `isInsertSubvectorMask`) asks for `SK_InsertSubvector`
    // of the source over the high half: an aligned one is the registers it
    // takes, else a two-source permute of the source's own type.
    let concat = matches!(kind, K::PermuteTwoSrc | K::InsertSubvector)
        && mask.len() == 2 * ty.count as usize
        && mask.iter().enumerate().all(|(i, &m)| m == i as i32);
    let kind = if concat {
        let (dst, sub) = (legalize(ty.lane, 2 * ty.count)?, legalize(ty.lane, ty.count)?);
        if ty.count % sub.lanes == 0 && dst.lanes % sub.lanes == 0 {
            return Some(if dst.lanes == sub.lanes { 0 } else { i64::from(sub.registers) });
        }
        K::PermuteTwoSrc
    } else {
        kind
    };
    // `getInstructionCost` of a narrowing `shufflevector` asks for the low
    // lanes (`ExtractMask`, `Index` 0): the subvector at the start of a
    // vector is free, an aligned one the registers it takes, else a
    // single-source permute (X86TargetTransformInfo.cpp:2061).
    // `improveShuffleKindFromMask` first turns a permute that takes a run of
    // one source's lanes into this extract (`isExtractSubvectorMask`).
    let takes_a_run = matches!(kind, K::PermuteSingleSrc | K::PermuteTwoSrc)
        && mask.len() >= 2
        && mask.iter().all(|&m| (0..n).contains(&m))
        && mask.windows(2).all(|pair| pair[1] == pair[0] + 1);
    if (kind == K::ExtractSubvector || takes_a_run) && mask.len() < ty.count as usize {
        let at = mask.iter().position(|&m| m != POISON)?;
        let start = mask[at] - at as i32;
        if start < 0 || mask.iter().enumerate().any(|(i, &m)| m != POISON && m != start + i as i32) {
            return None;
        }
        if start % lt.lanes as i32 == 0 {
            return Some(0);
        }
        let sub = legalize(ty.lane, mask.len() as u32)?;
        if start % sub.lanes as i32 == 0 && lt.lanes % sub.lanes == 0 {
            return Some(i64::from(sub.registers));
        }
        // The subvector widens to a register of `sub.lanes`: extract that
        // register's start, then one `pshufd` (32 bits or more) to place it.
        let lanes = mask.len() as u32;
        let wide_bits = lanes * lane_bits(ty.lane)?;
        if sub.lanes > lanes && start % lanes as i32 == 0 && sub.lanes % lanes == 0 && wide_bits >= 32 {
            let from = start - start % sub.lanes as i32;
            return Some(if from % lt.lanes as i32 == 0 { 0 } else { i64::from(sub.registers) } + 1);
        }
        return table(ShuffleKind::PermuteSingleSrc, lt.bits)
            .map(|row| i64::from(lt.registers) * row[column(cost_kind)]);
    }
    if mask.iter().any(|&m| m < POISON || m >= 2 * n) {
        return None;
    }
    // A mask of fewer lanes than the source (`getShuffleCost(Kind, SrcTy,
    // Mask)` of a gather of extracts): the table's row of the kind, as when
    // the mask is not known, unless it takes a run of lanes (a subvector).
    let run = mask.windows(2).all(|pair| pair[1] == pair[0] + 1);
    if !concat && !mask.is_empty() && mask.len() != ty.count as usize {
        if run || !matches!(kind, K::PermuteSingleSrc | K::PermuteTwoSrc) {
            return None;
        }
        return cost(kind, ty, &[], cost_kind);
    }
    let src_bits = if ty.lane == Ty::Int(1) { 1 } else { lt.bits };
    let float = ty.lane == Ty::Float;
    let (mut kind, subvector) = if mask.is_empty() || concat { (kind, None) } else { improved(kind, mask, n) };
    if matches!(kind, K::ExtractSubvector | K::InsertSubvector) && subvector.is_none() {
        return None;
    }
    if kind == K::Transpose {
        kind = K::PermuteTwoSrc;
    }
    // A broadcast reads the first lane of the first register: every
    // destination register is the same one.
    let registers = if kind == K::Broadcast { 1 } else { lt.registers };
    // A single defined lane of whole registers, each lane in its register.
    let single_lane = (ty.count * src_bits) % 128 == 0 && src_bits == lt.bits && mask.len() == ty.count as usize && {
        let lanes = ty.count * src_bits / 128;
        let per_lane = mask.len() / lanes as usize;
        mask.len() % lanes as usize == 0
            && mask
                .iter()
                .enumerate()
                .all(|(i, &m)| m == POISON || (m as usize % mask.len()) / per_lane == i / per_lane)
            && mask.iter().filter(|&&m| m == POISON).count() == mask.len() - 1
    };
    if let (K::InsertSubvector, Some((len, at))) = (kind, subvector) {
        // An aligned subvector of whole registers is free, or one register's
        // move.
        if len > 1 {
            let sub = legalize(ty.lane, len as u32)?;
            let (reg_lanes, sub_lanes) = (lt.lanes as i32, sub.lanes as i32);
            if at % sub_lanes == 0 && reg_lanes % sub_lanes == 0 {
                return Some(if reg_lanes == sub_lanes && len % sub_lanes == 0 { 0 } else { i64::from(sub.registers) });
            }
        }
        // `movss`, or `insertps` with SSE4.1.
        if lt.registers == 1 && float && lt.lanes == 4 && len == 1 && at == 0 {
            return Some(1);
        }
        kind = if at == 0 && registers == 1 { K::Select } else { K::PermuteTwoSrc };
    }
    // `SSE2SubVectorShuffleTbl`: a vector of 8 or 16-bit lanes under a
    // register.
    if matches!(ty.lane, Ty::Int(8 | 16))
        && ty.count * src_bits < 128
        && let Some(each) = sub_vector_table(kind, src_bits, ty.count)
    {
        return Some(i64::from(registers) * each);
    }
    if registers != 1 {
        return split_cost(ty, mask, cost_kind, lt, src_bits);
    }
    if single_lane {
        return Some(1);
    }
    // `shufps`: both pairs of lanes come from one source each.
    if float && lt.lanes == 4 && mask.len() == 4 {
        let pair = |x: i32, y: i32| x < 0 || y < 0 || (x & 4) == (y & 4);
        if pair(mask[0], mask[1]) && pair(mask[2], mask[3]) {
            return Some(1);
        }
    }
    table(kind, lt.bits).map(|row| i64::from(registers) * row[column(cost_kind)])
}

/// The cost of a shuffle of more than one register, register by register: the
/// lanes keep their size, and each destination register is built from the
/// source registers its lanes read.
fn split_cost(
    ty: VectorTy,
    mask: &[i32],
    cost_kind: CostKind,
    lt: Legal,
    src_bits: u32,
) -> Option<i64> {
    use ShuffleKind as K;
    if lt.bits != src_bits || lt.lanes >= ty.count {
        return None;
    }
    let register = VectorTy { lane: ty.lane, count: lt.lanes };
    let sources = (ty.count * src_bits / 8).div_ceil(16);
    if mask.is_empty() {
        return Some(
            i64::from(sources - 1) * i64::from(lt.registers) * cost(K::PermuteTwoSrc, register, &[], cost_kind)?,
        );
    }
    let dests = legalize(ty.lane, mask.len() as u32)?.registers;
    let regs = sources.max(dests) as usize;
    let mut normalized = mask.to_vec();
    normalized.resize(lt.lanes as usize * regs, POISON);
    let mut total = 0;
    let mut previous: Option<(usize, Vec<i32>)> = None;
    for piece in split_by_register(&normalized, regs) {
        match piece {
            Piece::Two(reg_mask) => total += cost(K::PermuteTwoSrc, register, &reg_mask, cost_kind)?,
            Piece::Single(reg_mask, src) => {
                let lanes = reg_mask.len() as i32;
                if !identity(&reg_mask, lanes) {
                    // The permute of the previous register is a copy of this
                    // one's when it is the same.
                    total += if previous.as_ref().is_none_or(|(s, m)| *s != src || *m != reg_mask) {
                        cost(K::PermuteSingleSrc, register, &reg_mask, cost_kind)?
                    } else {
                        1
                    };
                    continue;
                }
                previous = Some((src, reg_mask));
            }
        }
    }
    Some(total)
}
