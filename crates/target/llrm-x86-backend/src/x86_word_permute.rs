//! `lowerV8I16GeneralSingleInputShuffle` ([L14263][pin]): any permute of the
//! eight words of one vector as `pshuflw`, `pshufhw` and `pshufd` steps. The
//! steps are planned apart from the nodes, so that every mask can be checked.
//!
//! # Example
//!
//! ```text
//! shuffle <8 x i16> a, <3,2,1,0,4,5,6,7>   =>  pshuflw $0x1b
//! shuffle <8 x i16> a, <0,0,0,0,0,0,0,0>   =>  pshuflw $0, pshufd $0x44
//! ```
//!
//! [pin]:
//! https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelLowering.cpp#L14263

/// One shuffle instruction with its four-lane mask (`-1`: any).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    /// `pshuflw`: the low four words.
    Low([i32; 4]),
    /// `pshufhw`: the high four words, numbered from 0.
    High([i32; 4]),
    /// `pshufd`: the doublewords.
    Dwords([i32; 4]),
}

/// The steps that give `mask` (a lane of the input, or `-1`) of one vector.
pub(super) fn word_permute(mask: [i32; 8]) -> Vec<Step> {
    let mut steps = Vec::new();
    plan(mask, &mut steps);
    steps
}

fn in_range(
    mask: &[i32],
    low: i32,
) -> bool {
    mask.iter().all(|&at| at < 0 || (low..low + 4).contains(&at))
}

fn sequential(
    mask: &[i32],
    low: i32,
) -> bool {
    mask.iter().zip(low..).all(|(&at, want)| at < 0 || at == want)
}

fn distinct(half: &[i32]) -> Vec<i32> {
    let mut inputs: Vec<i32> = half.iter().copied().filter(|&at| at >= 0).collect();
    inputs.sort_unstable();
    inputs.dedup();
    inputs
}

fn splat(mask: &[i32; 4]) -> Option<i32> {
    let first = mask.iter().copied().find(|&at| at >= 0)?;
    mask.iter().all(|&at| at < 0 || at == first).then_some(first)
}

fn swap_values(
    mask: &mut [i32],
    one: i32,
    other: i32,
) {
    for at in mask {
        if *at == one {
            *at = other;
        } else if *at == other {
            *at = one;
        }
    }
}

fn replace(
    mask: &mut [i32],
    from: i32,
    to: i32,
) {
    for at in mask {
        if *at == from {
            *at = to;
        }
    }
}

/// The inputs of one half that cross: `AToA` and `BToA` feed half A.
struct Sides<'a> {
    a_to_a: &'a [i32],
    b_to_a: &'a [i32],
    b_to_b: &'a [i32],
    a_to_b: &'a [i32],
    a_offset: i32,
    b_offset: i32,
}

/// `balanceSides`: a 3:1 split of a half's inputs becomes 2:2 by a doubleword
/// swap, and the permute starts over.
fn balance_sides(
    mut mask: [i32; 8],
    sides: &Sides<'_>,
    steps: &mut Vec<Step>,
) {
    let three_a = sides.a_to_a.len() == 3;
    let triple_offset = if three_a { sides.a_offset } else { sides.b_offset };
    let triple = if three_a { sides.a_to_a } else { sides.b_to_a };
    let one = if three_a { sides.b_to_a[0] } else { sides.a_to_a[0] };
    let non_input = 6 + 4 * triple_offset - triple.iter().sum::<i32>();
    let (triple_dword, one_dword) = (non_input / 2, (one / 2) ^ 1);
    let (a_dword, b_dword) = if three_a { (triple_dword, one_dword) } else { (one_dword, triple_dword) };
    if sides.b_to_b.len() == 2 && sides.a_to_b.len() == 2 {
        let count = |inputs: &[i32], dword: i32| {
            inputs.iter().filter(|&&at| at == 2 * dword || at == 2 * dword + 1).count()
        };
        let (flipped_a, flipped_b) = (count(sides.a_to_b, a_dword), count(sides.b_to_b, b_dword));
        if (flipped_a == 1 && (flipped_b == 0 || flipped_b == 2))
            || (flipped_b == 1 && (flipped_a == 0 || flipped_a == 2))
        {
            let mut fix = |pinned: i32, dword: i32, inputs: &[i32]| {
                let adjacent = pinned ^ 1;
                let adjacent_is_input = inputs.contains(&adjacent);
                let mut free = 2 * (dword ^ i32::from(pinned / 2 == dword));
                if adjacent_is_input == inputs.contains(&free) {
                    free += 1;
                }
                let mut half = [0, 1, 2, 3];
                half.swap((free % 4) as usize, (adjacent % 4) as usize);
                steps.push(if adjacent < 4 { Step::Low(half) } else { Step::High(half) });
                swap_values(&mut mask, adjacent, free);
            };
            if flipped_b != 0 {
                let pinned = if sides.b_to_a.len() == 3 { non_input } else { one };
                fix(pinned, b_dword, sides.b_to_b);
            } else {
                let pinned = if three_a { non_input } else { one };
                fix(pinned, a_dword, sides.a_to_b);
            }
        }
    }
    let mut dwords = [0, 1, 2, 3];
    dwords[a_dword as usize] = b_dword;
    dwords[b_dword as usize] = a_dword;
    steps.push(Step::Dwords(dwords));
    for at in &mut mask {
        if *at >= 0 && *at / 2 == a_dword {
            *at = 2 * b_dword + *at % 2;
        } else if *at >= 0 && *at / 2 == b_dword {
            *at = 2 * a_dword + *at % 2;
        }
    }
    plan(mask, steps);
}

/// `fixInPlaceInputs`: pins the words that stay in their half.
fn fix_in_place(
    in_place: &[i32],
    incoming: &[i32],
    source_half: &mut [i32; 4],
    half: &mut [i32],
    offset: i32,
    dwords: &mut [i32; 4],
) {
    if in_place.is_empty() {
        return;
    }
    if in_place.len() == 1 || incoming.is_empty() {
        for &input in in_place {
            source_half[(input - offset) as usize] = input - offset;
            dwords[(input / 2) as usize] = input / 2;
        }
        return;
    }
    source_half[(in_place[0] - offset) as usize] = in_place[0] - offset;
    let adjacent = in_place[0] ^ 1;
    source_half[(adjacent - offset) as usize] = in_place[1] - offset;
    replace(half, in_place[1], adjacent);
    dwords[(adjacent / 2) as usize] = adjacent / 2;
}

/// `moveInputsToRightHalf`: gathers the words crossing into one half into
/// whole doublewords that `pshufd` can carry over.
#[allow(clippy::too_many_arguments)]
fn move_to_right_half(
    incoming: &mut [i32],
    existing: &[i32],
    source_half: &mut [i32; 4],
    half: &mut [i32; 4],
    final_source_half: &mut [i32; 4],
    source: i32,
    destination: i32,
    dwords: &mut [i32; 4],
) {
    let clobbered = |mask: &[i32; 4], word: i32| mask[word as usize] >= 0 && mask[word as usize] != word;
    let dword_clobbered = |mask: &[i32; 4], word: i32| clobbered(mask, word & !1) || clobbered(mask, word | 1);
    if incoming.is_empty() {
        return;
    }
    if existing.is_empty() {
        for &input in incoming.iter() {
            let mut input = input;
            if clobbered(source_half, input - source) {
                let moved = source_half[(input - source) as usize];
                if source_half[moved as usize] < 0 {
                    source_half[moved as usize] = input - source;
                    let partner = source_half[(input - source) as usize] + source;
                    swap_values(half, partner, input);
                }
                input = source_half[(input - source) as usize] + source;
            }
            let slot = ((input - source + destination) / 2) as usize;
            if dwords[slot] < 0 {
                dwords[slot] = input / 2;
            }
        }
        for at in half {
            if (source..source + 4).contains(at) {
                *at = *at - source + destination;
            }
        }
        return;
    }
    if incoming.len() == 1 {
        if clobbered(source_half, incoming[0] - source) {
            let free = source_half.iter().position(|&at| at == -1).expect("a free word") as i32 + source;
            source_half[(free - source) as usize] = incoming[0] - source;
            replace(half, incoming[0], free);
            incoming[0] = free;
        }
    } else if incoming[0] / 2 != incoming[1] / 2 || dword_clobbered(source_half, incoming[0] - source) {
        let mut fixed = [incoming[0] - source, incoming[1] - source];
        let other_dword = 2 * ((fixed[0] / 2) ^ 1);
        if !clobbered(source_half, fixed[0]) && source_half[(fixed[0] ^ 1) as usize] < 0 {
            source_half[fixed[0] as usize] = fixed[0];
            source_half[(fixed[0] ^ 1) as usize] = fixed[1];
            fixed[1] = fixed[0] ^ 1;
        } else if !clobbered(source_half, fixed[1]) && source_half[(fixed[1] ^ 1) as usize] < 0 {
            source_half[fixed[1] as usize] = fixed[1];
            source_half[(fixed[1] ^ 1) as usize] = fixed[0];
            fixed[0] = fixed[1] ^ 1;
        } else if source_half[other_dword as usize] < 0 && source_half[other_dword as usize + 1] < 0 {
            source_half[other_dword as usize] = fixed[0];
            source_half[other_dword as usize + 1] = fixed[1];
            fixed[0] = other_dword;
            fixed[1] = 2 * ((fixed[0] / 2) ^ 1) + 1;
        } else {
            let adjacent = fixed[0] ^ 1;
            source_half[adjacent as usize] = fixed[1];
            source_half[fixed[1] as usize] = adjacent;
            swap_values(final_source_half, adjacent + source, fixed[1] + source);
            fixed[1] = adjacent;
        }
        for at in half.iter_mut() {
            if *at == incoming[0] {
                *at = fixed[0] + source;
            } else if *at == incoming[1] {
                *at = fixed[1] + source;
            }
        }
        incoming[0] = fixed[0] + source;
        incoming[1] = fixed[1] + source;
    }
    let free = i32::from(dwords[(destination / 2) as usize] >= 0) + destination / 2;
    dwords[free as usize] = incoming[0] / 2;
    for at in half.iter_mut() {
        for &input in incoming.iter() {
            if *at == input {
                *at = free * 2 + input % 2;
            }
        }
    }
}

fn is_noop(mask: &[i32; 4]) -> bool {
    mask.iter().zip(0..).all(|(&at, lane)| at < 0 || at == lane)
}

fn plan(
    mask: [i32; 8],
    steps: &mut Vec<Step>,
) {
    let mut low: [i32; 4] = mask[..4].try_into().expect("four");
    let mut high: [i32; 4] = mask[4..].try_into().expect("four");
    let from_zero = |half: [i32; 4]| half.map(|at| if at < 0 { at } else { at - 4 });
    if in_range(&low, 0) && sequential(&high, 4) {
        steps.push(Step::Low(low));
        return;
    }
    if in_range(&high, 4) && sequential(&low, 0) {
        steps.push(Step::High(from_zero(high)));
        return;
    }
    let (low_inputs, high_inputs) = (distinct(&low), distinct(&high));
    let split = |inputs: &[i32]| inputs.partition_point(|&at| at < 4);
    let (l_to_l, h_to_l) = low_inputs.split_at(split(&low_inputs));
    let (l_to_h, h_to_h) = high_inputs.split_at(split(&high_inputs));
    // All the inputs of one half: two word pairs and a `pshufd` may do.
    if h_to_l.len() + h_to_h.len() == 0 || l_to_l.len() + l_to_h.len() == 0 {
        let mut dwords = [-1; 4];
        let mut pairs: Vec<(i32, i32)> = Vec::new();
        let offset = if h_to_l.len() + h_to_h.len() == 0 { 0 } else { 2 };
        for dword in 0..4 {
            let within = |at: i32| if at >= 0 { at % 4 } else { at };
            let (first, second) = (within(mask[2 * dword]), within(mask[2 * dword + 1]));
            if first < 0 && second < 0 {
                continue;
            }
            let fits = |have: i32, want: i32| want < 0 || have < 0 || have == want;
            match pairs.iter().position(|pair| fits(pair.0, first) && fits(pair.1, second)) {
                Some(at) => {
                    if first >= 0 {
                        pairs[at].0 = first;
                    }
                    if second >= 0 {
                        pairs[at].1 = second;
                    }
                    dwords[dword] = offset + at as i32;
                }
                None => {
                    dwords[dword] = offset + pairs.len() as i32;
                    pairs.push((first, second));
                }
            }
        }
        if pairs.len() <= 2 {
            pairs.resize(2, (-1, -1));
            let mut half = [pairs[0].0, pairs[0].1, pairs[1].0, pairs[1].1];
            if let (Some(_), Some(index)) = (splat(&dwords), splat(&half)) {
                half = [index; 4];
                dwords = [offset, offset + 1, offset, offset + 1];
            }
            steps.push(if offset == 0 { Step::Low(half) } else { Step::High(half) });
            steps.push(Step::Dwords(dwords));
            return;
        }
    }
    let uneven = |one: usize, other: usize| (one == 3 && other == 1) || (one == 1 && other == 3);
    if uneven(l_to_l.len(), h_to_l.len()) {
        let sides =
            Sides { a_to_a: l_to_l, b_to_a: h_to_l, b_to_b: h_to_h, a_to_b: l_to_h, a_offset: 0, b_offset: 4 };
        return balance_sides(mask, &sides, steps);
    }
    if uneven(h_to_h.len(), l_to_h.len()) {
        let sides =
            Sides { a_to_a: h_to_h, b_to_a: l_to_h, b_to_b: l_to_l, a_to_b: h_to_l, a_offset: 4, b_offset: 0 };
        return balance_sides(mask, &sides, steps);
    }
    let (mut first_low, mut first_high, mut dwords) = ([-1; 4], [-1; 4], [-1; 4]);
    fix_in_place(l_to_l, h_to_l, &mut first_low, &mut low, 0, &mut dwords);
    fix_in_place(h_to_h, l_to_h, &mut first_high, &mut high, 4, &mut dwords);
    let (mut h_to_l, mut l_to_h) = (h_to_l.to_vec(), l_to_h.to_vec());
    move_to_right_half(&mut h_to_l, l_to_l, &mut first_high, &mut low, &mut high, 4, 0, &mut dwords);
    move_to_right_half(&mut l_to_h, h_to_h, &mut first_low, &mut high, &mut low, 0, 4, &mut dwords);
    if !is_noop(&first_low) {
        steps.push(Step::Low(first_low));
    }
    if !is_noop(&first_high) {
        steps.push(Step::High(first_high));
    }
    if !is_noop(&dwords) {
        steps.push(Step::Dwords(dwords));
    }
    if !is_noop(&low) {
        steps.push(Step::Low(low));
    }
    let high = from_zero(high);
    if !is_noop(&high) {
        steps.push(Step::High(high));
    }
}

#[cfg(test)]
#[path = "x86_word_permute_tests.rs"]
mod tests;
