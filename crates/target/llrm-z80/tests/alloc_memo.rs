//! A function the variants of a module build alike is allocated once.
//! loop_fusion -O2 ran the allocator 84 times on 64 distinct inputs (the unroll
//! variants of the module, the source and ILP schedules, the copied and kept
//! return blocks): the compile took 4x the instructions of its -O1.

use llrm_z80::compile::{prepare, take_allocations, text_in};
use llrm_z80::driver::{Level, Request};

const IR: &str = include_str!("data/loop_fusion_o2.ll");

#[test]
fn an_allocation_the_variants_repeat_runs_once() {
    let request = Request::new(Level::O2);
    take_allocations();
    let prepared = prepare(IR, &request).expect("prepares");
    let names: Vec<String> = prepared.names().map(str::to_owned).collect();
    for (number, name) in names.iter().enumerate() {
        text_in(&prepared, name, number, &request).expect("compiles");
    }
    let runs = take_allocations();
    // 604 without the memo; the variants that take no growth keep the calls of
    // `clear` and `same` and allocate those too, and LSR's other order is tried
    // on the best two
    assert!(runs <= 256, "{runs} allocations for {} functions", names.len());
}
