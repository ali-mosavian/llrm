use super::{Candidate, Trials, run};

/// A module priced in bytes alone: each trial saves a fixed number, and a
/// trial's saving is lost where it is built on code that holds one `clash`ed
/// with it.
struct Mock {
    saves: Vec<i64>,
    clash: Vec<(usize, usize)>,
    built: usize,
    /// The target orders by trial index, not by bytes.
    by_trial: bool,
    /// The rank of each trial: decided after the lower ones.
    ranks: Vec<u8>,
}

type State = Vec<usize>;

impl Mock {
    fn bytes(
        &self,
        state: &State,
    ) -> i64 {
        let kept: i64 = state
            .iter()
            .enumerate()
            .filter(|(at, one)| !state[..*at].iter().any(|before| self.clash.contains(&(*before, **one))))
            .map(|(_, one)| self.saves[*one])
            .sum();
        1000 - kept
    }
}

impl Trials for Mock {
    type Trial = usize;
    type State = State;
    type Built = (State, i64);

    fn extend(
        &mut self,
        trial: usize,
        state: &State,
        _best: &(State, i64),
        _alone: bool,
    ) -> Result<Option<Candidate<State, (State, i64)>>, String> {
        self.built += 1;
        let mut next = state.clone();
        next.push(trial);
        let bytes = self.bytes(&next);
        Ok(Some(Candidate { state: next.clone(), built: (next, bytes) }))
    }

    fn keeps(
        &self,
        _trial: usize,
        kept: &(State, i64),
        now: &(State, i64),
        _alone: bool,
    ) -> bool {
        now.1 < kept.1
    }

    fn order(
        &self,
        first: (usize, &(State, i64)),
        second: (usize, &(State, i64)),
    ) -> std::cmp::Ordering {
        if self.by_trial { first.0.cmp(&second.0) } else { first.1.1.cmp(&second.1.1) }
    }

    fn rank(
        &self,
        trial: usize,
    ) -> u8 {
        self.ranks.get(trial).copied().unwrap_or(0)
    }
}

fn mock(
    saves: &[i64],
    clash: &[(usize, usize)],
) -> Mock {
    Mock { saves: saves.to_vec(), clash: clash.to_vec(), built: 0, by_trial: false, ranks: Vec::new() }
}

/// Where no trial pays there is no code of the others to retry on: each
/// trial is built once, the bound a quiet module's Os compile keeps.
#[test]
fn a_module_no_trial_pays_on_is_built_once_per_trial() {
    let mut target = mock(&[0, 0, 0, 0], &[]);
    let (state, best) = run(&mut target, &[0, 1, 2, 3], Vec::new(), (Vec::new(), 1000), 100).expect("runs");
    assert_eq!((target.built, state, best.1), (4, Vec::new(), 1000));
}

/// The first trial kept is the best alone, the rest are added largest saving
/// first, and a trial the kept ones clash with is put back: the result is
/// never larger than the best trial alone.
#[test]
fn the_best_trial_alone_is_kept_first_and_a_clash_is_put_back() {
    let mut target = mock(&[10, 30, 20], &[(1, 2)]);
    let (state, best) = run(&mut target, &[0, 1, 2], Vec::new(), (Vec::new(), 1000), 100).expect("runs");
    assert_eq!((state, best.1), (vec![1, 0], 960));
}

/// The cap counts builds: a trial past it is not built, and the first in the
/// order is the one kept.
#[test]
fn a_trial_past_the_build_cap_is_not_built() {
    let mut target = mock(&[10, 30, 20], &[]);
    let (state, _) = run(&mut target, &[0, 1, 2], Vec::new(), (Vec::new(), 1000), 2).expect("runs");
    assert_eq!((target.built, state), (2, vec![1]));
}

/// The order is the target's: x86 adds the least bytes over the base and the
/// most work saved, arm64 the fewest bytes. A runner that ranked by the
/// bytes alone put the trial of fewer bytes first where the target said the
/// other, and the Os bytes of a tie moved.
#[test]
fn the_trials_that_paid_are_added_in_the_targets_order() {
    let mut target = mock(&[10, 30], &[(0, 1), (1, 0)]);
    target.by_trial = true;
    let (state, _) = run(&mut target, &[0, 1], Vec::new(), (Vec::new(), 1000), 100).expect("runs");
    assert_eq!(state, vec![0]);
}

/// The outline trials are decided last, the sites in a loop after the cold
/// ones (OS-OUTLINE-HOT): a runner that knew only "last" added the larger
/// saving first and the two outlines were priced in the wrong order.
#[test]
fn ranked_trials_are_added_after_the_others_lowest_rank_first() {
    let mut target = mock(&[50, 30, 10], &[]);
    target.ranks = vec![2, 1, 0];
    let (state, _) = run(&mut target, &[0, 1, 2], Vec::new(), (Vec::new(), 1000), 100).expect("runs");
    assert_eq!(state, vec![2, 1, 0]);
}
