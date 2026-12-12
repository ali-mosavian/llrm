//! The shuffle costs against the pinned `opt -passes='print<cost-model>'`:
//! every mask of every type of `tti_shuffle_oracle.txt`
//! (`tti_shuffle_oracle.py`).

use llrm_mir::tti::*;

use crate::tti::X86;
use crate::tti_shuffle::{identity, is_reverse, is_zero_splat, shuffle_cost, single_source};

const ORACLE: &str = include_str!("tti_shuffle_oracle.txt");

/// The m64 target's model: the float vector rows are on.
fn x86_64() -> X86 {
    let tuning = llrm_mir::target::Tuning { vector_float_costs: true, ..llrm_mir::target::Tuning::PIN };
    X86::of_cpu("x86-64").unwrap().with_tuning(tuning)
}

fn vector(
    count: u32,
    lane: &str,
) -> VectorTy {
    let lane = match lane {
        "float" => Ty::Float,
        "double" => Ty::Double,
        int => Ty::Int(int[1..].parse().unwrap()),
    };
    VectorTy { lane, count }
}

/// The oracle's masks of a type, each with the pin's cost: the mask of index
/// `i` has lane `k` at digit `k` of `i` in base `2 * count + 1`, less one.
fn masks(shape: &str) -> (VectorTy, Vec<(Vec<i32>, i64)>) {
    let line = ORACLE.lines().find(|line| line.starts_with(shape)).unwrap();
    let (name, digits) = line.split_once(' ').unwrap();
    let (count, lane) = name.split_once('x').unwrap();
    let ty = vector(count.parse().unwrap(), lane);
    let base = 2 * ty.count as usize + 1;
    let masks = digits
        .bytes()
        .enumerate()
        .map(|(index, digit)| {
            let mask =
                (0..ty.count as usize).rev().map(|lane| (index / base.pow(lane as u32) % base) as i32 - 1).collect();
            (mask, i64::from(digit - b'0'))
        })
        .collect();
    (ty, masks)
}

/// What the cost model asks of the target for a `shufflevector`'s mask
/// (`TargetTransformInfoImpl::getInstructionCost`): the kind the model
/// then finds in the mask itself.
fn asked(
    mask: &[i32],
    n: i32,
) -> ShuffleKind {
    if is_reverse(mask, n) || is_zero_splat(mask, n) || single_source(mask, n) {
        ShuffleKind::PermuteSingleSrc
    } else {
        ShuffleKind::PermuteTwoSrc
    }
}

/// Every mask the pin's cost model prices of a vector of one register:
/// the port took a pair of lanes of `shufps` for a broadcast, an in-place
/// insert for a blend, the wrong table row. The all-poison and identity masks
/// are free in the model and the callers (`slpgather::shuffle_cost`), so the
/// target is not asked. a two-lane insert is a kind the
/// model alone names (`isInsertSubvectorMask` has no minimum length there).
#[test]
fn a_shuffle_of_one_register_costs_what_the_pinned_cost_model_says() {
    let mut compared = 0;
    for shape in ["2xfloat", "4xfloat", "2xdouble", "2xi32", "4xi32", "2xi64"] {
        let (ty, rows) = masks(shape);
        let n = ty.count as i32;
        for (mask, want) in rows {
            if mask.iter().all(|&m| m < 0) || (identity(&mask, n) && single_source(&mask, n)) {
                assert_eq!(want, 0, "{shape} {mask:?}");
                continue;
            }
            if n == 2 && !single_source(&mask, n) && crate::tti_shuffle::insert_subvector(&mask, n).is_some() {
                continue;
            }
            let got = shuffle_cost(asked(&mask, n), ty, &mask, CostKind::RecipThroughput);
            assert_eq!(got.map(|cost| cost.value), Some(want), "{shape} by {mask:?}");
            compared += 1;
        }
    }
    assert!(compared > 13_000, "{compared} masks");
}

/// The pin splits a vector of several registers by register
/// (`processShuffleMasks`) and prices 8 and 16-bit lanes and masks by their
/// own rows: `<8 x float>` and `<16 x i8>` gathers were not priced, so the SLP
/// tree of jpeg_single's IDCT (`FMulAdd x8`, `Gather x8: not priced`) was
/// dropped. Every row of `tti_shuffle_wide_oracle.txt` (shaped and sampled
/// masks, four cost kinds): equal to the pin, or not priced where the pin
/// prices a mask past 16 lanes by its base model.
#[test]
fn a_shuffle_of_several_registers_or_narrow_lanes_costs_what_the_pinned_cost_model_says() {
    let rows = include_str!("tti_shuffle_wide_oracle.txt");
    let (mut compared, mut unpriced) = (0, Vec::new());
    for line in rows.lines().filter(|line| !line.starts_with('#')) {
        let parts: Vec<&str> = line.split(' ').collect();
        let (shape, mask, cost) = (parts[0], parts[1], &parts[2..]);
        let (count, lane) = shape.split_once('x').unwrap();
        let ty = vector(count.parse().unwrap(), lane);
        let mask: Vec<i32> = mask.split(',').map(|lane| lane.parse().unwrap()).collect();
        // An identity is free in the model and never asked of the target.
        if identity(&mask, ty.count as i32) {
            assert!(cost.iter().all(|&want| want == "0"), "{shape} by {mask:?}");
            continue;
        }
        for (kind, want) in [CostKind::RecipThroughput, CostKind::Latency, CostKind::CodeSize, CostKind::SizeAndLatency]
            .into_iter()
            .zip(cost.iter())
        {
            let want: i64 = want.parse().unwrap();
            match shuffle_cost(asked(&mask, ty.count as i32), ty, &mask, kind) {
                Some(got) => {
                    assert_eq!(got.value, want, "{shape} by {mask:?} at {kind:?}");
                    compared += 1;
                }
                None => unpriced.push(shape),
            }
        }
    }
    unpriced.sort();
    unpriced.dedup();
    assert!(compared > 60_000, "{compared} costs");
    assert_eq!(unpriced, ["32xi1"], "shapes left unpriced");
}

/// The SLP vectorizer's gather of four floats asked the target for a broadcast
/// and got `None` (the trait default), so `Gather x4: not priced` dropped the
/// tree. Through the target: the pin's costs, and `None` where the vector costs
/// do not price the type, are off, or the vector spans registers.
#[test]
fn the_target_prices_a_broadcast_and_a_blend_of_four_floats() {
    let tti = x86_64();
    let cost = |kind, count, lane, mask: &[i32]| {
        tti.shuffle_cost(kind, vector(count, lane), mask, CostKind::RecipThroughput).map(|cost| cost.value)
    };
    assert_eq!(cost(ShuffleKind::PermuteSingleSrc, 4, "float", &[0, 0, 0, 0]), Some(1));
    assert_eq!(cost(ShuffleKind::PermuteTwoSrc, 4, "float", &[0, 4, 1, 5]), Some(2));
    assert_eq!(cost(ShuffleKind::PermuteSingleSrc, 2, "float", &[0, 0]), Some(1), "a broadcast of half a register");
    assert_eq!(cost(ShuffleKind::PermuteSingleSrc, 8, "float", &[0; 8]), Some(1), "a broadcast of two registers");
    assert_eq!(cost(ShuffleKind::PermuteSingleSrc, 2, "double", &[1, 0]), Some(1), "`shufpd`");
    let off = X86::of_cpu("x86-64").unwrap();
    assert_eq!(
        off.shuffle_cost(ShuffleKind::PermuteSingleSrc, vector(4, "float"), &[0; 4], CostKind::RecipThroughput),
        None
    );
}

/// matmul -O3 (x86_64): a `<2 x i16>` shuffle of `<8 x i16>` that takes a run
/// of lanes was priced as a gather (cost 16), so SLP dropped 8 of the pin's 15
/// store trees. `improveShuffleKindFromMask` makes it an extract-subvector:
/// lane 0 free, an aligned subvector one register, else a permute. Pin: `opt
/// -passes='print<cost-model>' -cost-kind=size-latency` of `<0,1>`, `<2,3>`,
/// `<1,2>` of `<8 x i16>` gives 0, 1, 5.
#[test]
fn a_permute_taking_a_run_of_lanes_is_priced_as_an_extract_subvector() {
    let ty = vector(8, "i16");
    for (mask, want, why) in
        [([0, 1], 0, "lane 0 is free"), ([2, 3], 1, "an aligned subvector"), ([1, 2], 5, "a permute")]
    {
        for kind in [ShuffleKind::PermuteSingleSrc, ShuffleKind::PermuteTwoSrc, ShuffleKind::ExtractSubvector] {
            let got = shuffle_cost(kind, ty, &mask, CostKind::SizeAndLatency).map(|cost| cost.value);
            assert_eq!(got, Some(want), "{mask:?} as {kind:?}: {why}");
        }
    }
}

/// A concatenation of two sources (the identity mask of twice the lanes) was
/// not priced (`None`), so SLP gathered `<2 x i32>` pairs it could have joined
/// (synth.c: five queries). The pin's `opt -passes='print<cost-model>'` of
/// `shufflevector <N x T> %a, <N x T> %b, <2N x i32> <0..2N-1>`: the same in
/// every cost kind.
#[test]
fn a_concatenation_costs_what_the_pinned_cost_model_says() {
    let tti = x86_64();
    let pinned = [
        (2, "i32", 2),
        (2, "float", 1),
        (2, "i64", 0),
        (2, "double", 0),
        (4, "i16", 2),
        (2, "i16", 2),
        (4, "float", 0),
        (4, "i32", 0),
        (8, "i16", 0),
        (4, "i64", 0),
        (4, "double", 0),
        (8, "i8", 7),
        (4, "i8", 4),
        (2, "i8", 2),
        (16, "i8", 0),
        (8, "float", 0),
        (8, "i32", 0),
    ];
    for (count, lane, want) in pinned {
        let mask: Vec<i32> = (0..2 * count).collect();
        for kind in [ShuffleKind::PermuteTwoSrc, ShuffleKind::InsertSubvector] {
            for cost_kind in [CostKind::RecipThroughput, CostKind::CodeSize] {
                let got = tti.shuffle_cost(kind, vector(count as u32, lane), &mask, cost_kind).map(|cost| cost.value);
                assert_eq!(got, Some(want), "{count} x {lane} {kind:?} {cost_kind:?}");
            }
        }
    }
}
