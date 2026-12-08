use super::{Step, word_permute};

/// The words `steps` leave in each lane; an undefined selector keeps the
/// lane, as the immediate does (`getV4X86ShuffleImm`).
fn run(steps: &[Step]) -> [i32; 8] {
    let mut words = [0, 1, 2, 3, 4, 5, 6, 7];
    for step in steps {
        let old = words;
        let mut take = |mask: &[i32; 4], base: usize, width: usize| {
            let splat =
                mask.iter().copied().find(|&at| at >= 0).filter(|&first| mask.iter().all(|&at| at < 0 || at == first));
            for lane in 0..4 {
                let from = splat.unwrap_or(if mask[lane] < 0 { lane as i32 } else { mask[lane] }) as usize;
                for part in 0..width {
                    words[base + lane * width + part] = old[base + from * width + part];
                }
            }
        };
        match step {
            Step::Low(mask) => take(mask, 0, 1),
            Step::High(mask) => take(mask, 4, 1),
            Step::Dwords(mask) => take(mask, 0, 2),
        }
    }
    words
}

fn check(mask: [i32; 8]) {
    let words = run(&word_permute(mask));
    for lane in 0..8 {
        assert!(mask[lane] < 0 || words[lane] == mask[lane], "{mask:?} gave {words:?} by {:?}", word_permute(mask));
    }
}

/// Every mask whose number is a multiple of `stride`, a lane being a word or
/// undefined (9^8 masks).
fn sweep(stride: u64) {
    let mut number = 0;
    while number < 9u64.pow(8) {
        let mut rest = number;
        check(std::array::from_fn(|_| {
            let lane = (rest % 9) as i32 - 1;
            rest /= 9;
            lane
        }));
        number += stride;
    }
}

/// A wrong step in this long translation gives wrong words, not a failure.
#[test]
fn sampled_word_permutes_put_every_word_where_the_mask_says() {
    sweep(97);
}

#[test]
#[ignore = "all 43M masks: a minute in release"]
fn every_word_permute_puts_every_word_where_the_mask_says() {
    sweep(1);
}
