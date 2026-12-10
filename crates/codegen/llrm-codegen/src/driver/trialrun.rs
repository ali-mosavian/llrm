//! The -Os trial runner: the search the targets' size trials share.
//!
//! A trial reverses one decision of the compile (an unrotated loop, a call
//! the size guard refused, ...) and the finished module decides whether it
//! stays. The order is fixed:
//!
//! 1. each trial is built against the base alone and priced against it;
//! 2. the trials that pay are ordered as the target says (`Trials::order`); the
//!    first is the new code, and each later one is built on the code so far and
//!    kept only where it is chosen again, so the result is never larger than
//!    any one trial alone;
//! 3. a trial that paid nothing alone is built once more on that code (it may
//!    pay on what the others made).
//!
//! `Tuning::trial_builds` caps the builds: a trial past it is not tried.
//!
//! What a target supplies is [`Trials`]: how to build a trial on a state and
//! what the build is worth. The search, the cap and the order are here, once.
//!
//! # Used by
//! `llrm_arm64::driver::compiled`; `driver::trial::compiled_module_at_size`
//! (x86).

use std::cmp::Ordering;

/// A built trial: the state that made it and the module.
pub struct Candidate<S, B> {
    pub state: S,
    pub built: B,
}

/// What a target gives the runner.
pub trait Trials {
    type Trial: Copy + PartialEq;
    /// The decisions in force: the trials kept so far.
    type State: Clone;
    /// A finished module and what it is priced at.
    type Built;

    /// The builds `trial` makes (the cap counts them).
    fn builds(
        &self,
        _trial: Self::Trial,
    ) -> usize {
        1
    }

    /// Builds `trial` on `state`, whose finished code is `best`; `alone`: on
    /// the base, where a trial that changes nothing (no function differs, no
    /// group to inline) is `None`.
    fn extend(
        &mut self,
        trial: Self::Trial,
        state: &Self::State,
        best: &Self::Built,
        alone: bool,
    ) -> Result<Option<Candidate<Self::State, Self::Built>>, String>;

    /// Whether `now`, built with `trial`, is chosen over `kept`.
    fn keeps(
        &self,
        trial: Self::Trial,
        kept: &Self::Built,
        now: &Self::Built,
        alone: bool,
    ) -> bool;

    /// The order the trials that paid are added in, the first the code the
    /// rest are built on: the target's own (arm64 fewest bytes, x86 the least
    /// added and the most work saved over the base).
    fn order(
        &self,
        first: (Self::Trial, &Self::Built),
        second: (Self::Trial, &Self::Built),
    ) -> Ordering;

    /// Whether a trial that changed nothing alone is built again on the code
    /// of the others (the arm64 inline trial finds its groups on it).
    fn retries_unchanged(&self) -> bool {
        true
    }

    /// `trial` became part of the code: `before` is the build it replaced.
    fn adopted(
        &mut self,
        _trial: Self::Trial,
        _before: &Self::Built,
    ) {
    }

    /// When `trial` is decided: 0 with the others, a higher rank after the
    /// lower ones, on the code they made.
    fn rank(
        &self,
        _trial: Self::Trial,
    ) -> u8 {
        0
    }
}

/// The finished code of the trials that stay: its state and build.
pub fn run<T: Trials>(
    target: &mut T,
    trials: &[T::Trial],
    base: T::State,
    best: T::Built,
    budget: usize,
) -> Result<(T::State, T::Built), String> {
    let mut left = budget;
    let mut afford = |target: &T, trial: T::Trial| {
        let cost = target.builds(trial);
        (left >= cost).then(|| left -= cost).is_some()
    };
    let mut paid: Vec<(T::Trial, Candidate<T::State, T::Built>)> = Vec::new();
    let mut unpaid = Vec::new();
    for &trial in trials {
        if !afford(target, trial) {
            continue;
        }
        let Some(one) = target.extend(trial, &base, &best, true)? else {
            if target.retries_unchanged() {
                unpaid.push(trial);
            }
            continue;
        };
        if target.keeps(trial, &best, &one.built, true) {
            paid.push((trial, one));
        } else {
            unpaid.push(trial);
        }
    }
    paid.sort_by(|(a, one), (b, other)| {
        target.rank(*a).cmp(&target.rank(*b)).then_with(|| target.order((*a, &one.built), (*b, &other.built)))
    });
    let mut paid = paid.into_iter();
    let Some((trial, first)) = paid.next() else { return Ok((base, best)) };
    target.adopted(trial, &best);
    let (mut state, mut best) = (first.state, first.built);
    // Each later trial on the code so far; the ones that paid alone, then
    // the ones that did not, the ranked ones after both, lowest rank first.
    let rest: Vec<_> = paid.map(|(trial, _)| trial).collect();
    let (rest_last, rest): (Vec<_>, Vec<_>) = rest.into_iter().partition(|one| target.rank(*one) > 0);
    let (mut unpaid_last, unpaid): (Vec<_>, Vec<_>) = unpaid.into_iter().partition(|one| target.rank(*one) > 0);
    unpaid_last.sort_by_key(|one| target.rank(*one));
    for trial in rest.into_iter().chain(unpaid).chain(rest_last).chain(unpaid_last) {
        if !afford(target, trial) {
            continue;
        }
        let Some(next) = target.extend(trial, &state, &best, false)? else { continue };
        if target.keeps(trial, &best, &next.built, false) {
            target.adopted(trial, &best);
            state = next.state;
            best = next.built;
        }
    }
    Ok((state, best))
}

#[cfg(test)]
#[path = "trialrun_tests.rs"]
mod tests;
