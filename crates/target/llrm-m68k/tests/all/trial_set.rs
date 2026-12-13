//! An -O1 build rebuilt a function once for each of nine optional rewrites that
//! fired, and most never won (`relax` 2 of 408 builds, `remat` 4 of 335,
//! `global_copies` 16 of 408). -O1 now tries address_data_uses and
//! compare_destinations only (a trial set per level); a rewrite the set leaves
//! out stands as the first build has it. `bench_mandel` touches
//! compare_destinations, global_copies, mul and remat: it was built 14 times,
//! the shared-CSE rerun included.

use llrm_m68k::compile::{Options, items_with, runs};
use llrm_m68k::driver::{Level, cpu_of, lowered_for};

const IR: &str = include_str!("../fixtures/mandel_raw.ll");

fn builds(
    level: Level,
    size: bool,
) -> usize {
    let cpu = cpu_of("68000").unwrap();
    let module = lowered_for(IR, cpu, level).expect("lowers");
    let options = Options { strict: !size, size, mid_end: false, ..Options::default() };
    let before = runs().builds;
    items_with(&module, "bench_mandel", cpu, options).expect("builds");
    runs().builds - before
}

#[test]
fn an_o1_build_tries_only_its_trial_set() {
    assert_eq!(builds(Level::O1, false), 10);
}

#[test]
fn a_size_build_still_tries_every_trial() {
    assert_eq!(builds(Level::Os, true), 11);
}
