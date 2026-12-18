//! arm64 takes the pin's unroll threshold alone.

use llrm_arm64::machine::Platform;
use llrm_arm64::tti::AArch64;
use llrm_transforms::loopunrollpass::{Options, unroll_function};

/// fpbench -O2: a 6-trip loop of floats that saves 0.7 clock a byte (17 clocks
/// for 24 B here; %39 there, 174 for 217) was kept rolled at 1 clock a byte,
/// where the pin unrolls it (size 9 against 150): 13,415 instructions run
/// against 9,539 with it unrolled. The price is retired: one block.
#[test]
fn a_loop_that_saves_most_of_a_clock_a_byte_is_unrolled() {
    let mut program =
        llrm_arm64::driver::program(include_str!("data/arm64_unroll_float_pair.ll"), Platform::Linux).expect("parses");
    let layout = program.layout.clone();
    let module = &mut program.modules[0];
    let (context, function) = module.function_mut("shape").expect("function");
    llrm_transforms::loopsimplify::simplified(llrm_transforms::loopsimplify::Env::bare(context, &layout), function);
    llrm_transforms::lcssa::closed(context, &layout, function).expect("closes");
    let tti = AArch64::of_cpu("generic").expect("a cpu");
    let options = Options {
        opt_level: 2,
        opt_size: false,
        min_size: false,
        only_when_forced: false,
        prepare_for_lto: false,
        target_unrolling: false,
        unroll_runtime: None,
        inliner_follows: true,
        speed_rate: false,
    };
    unroll_function(module, "shape", &tti, options).expect("unrolls");
    let text = llrm_mir::print::module(module);
    let blocks = text.lines().filter(|line| line.ends_with(':') || line.contains(": ; preds")).count();
    assert!(blocks <= 2, "{blocks} blocks:\n{text}");
}
