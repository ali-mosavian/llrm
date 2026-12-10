use super::{Candidate, Trials, run};

/// A module priced in bytes alone: each trial saves a fixed number, and a
/// trial's saving is lost where it is built on code that holds one `clash`ed
/// with it.
struct Mock {
    saves: Vec<i64>,
    clash: Vec<(usize, usize)>,
    built: usize,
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

    fn rank(
        &self,
        _trial: usize,
        built: &(State, i64),
    ) -> (i64, f64) {
        (built.1, 0.0)
    }
}

fn mock(saves: &[i64], clash: &[(usize, usize)]) -> Mock {
    Mock { saves: saves.to_vec(), clash: clash.to_vec(), built: 0 }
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
