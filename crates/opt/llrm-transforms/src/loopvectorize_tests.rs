//! `LoopVectorize` on the arm64 cost model (`always`): the loops the pin
//! widens, with the pin's factors (`opt -passes=loop-vectorize` on aarch64: i16
//! copy of 1920 is VF 8, IC 2), and the ones it leaves alone.

use llrm_mir::target::Neutral;

use super::LoopVectorize;
use crate::testing::parsed;

fn run(source: &str) -> String {
    run_with(source, false)
}

/// [`run`] with the compares and selects the arm64 backend does not select yet.
fn run_compares(source: &str) -> String {
    run_with(source, true)
}

/// [`run`] with the interleave groups the arm64 backend does not select yet.
fn run_interleaved(source: &str) -> String {
    run_with_options(source, false, true)
}

fn run_with(
    source: &str,
    compares: bool,
) -> String {
    run_with_options(source, compares, false)
}

fn run_with_options(
    source: &str,
    compares: bool,
    interleaves: bool,
) -> String {
    let mut module = parsed(source);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.verify_each = true;
    manager.add(LoopVectorize { always: true, only_when_forced: false, compares, interleaves, very_cheap: false });
    manager
        .run_module(
            &mut module,
            std::rc::Rc::new(llrm_arm64::machine::Arm64Machine { platform: llrm_arm64::machine::Platform::Linux }),
        )
        .unwrap();
    crate::testing::printed(&module)
}

/// [`run`] with `GlobalsAA` made first, as the pipeline's
/// `RequireAnalysisPass`.
fn run_with_globals(source: &str) -> String {
    use llrm_analysis::manager::{GlobalsAA, GlobalsModRefAnalysis};
    let mut module = parsed(source);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.require_cached::<GlobalsAA>();
    manager.require_cached::<GlobalsModRefAnalysis>();
    manager.compute::<GlobalsAA>();
    manager.compute::<GlobalsModRefAnalysis>();
    manager.add(LoopVectorize {
        always: true,
        only_when_forced: false,
        compares: false,
        interleaves: false,
        very_cheap: false,
    });
    manager
        .run_module(
            &mut module,
            std::rc::Rc::new(llrm_arm64::machine::Arm64Machine { platform: llrm_arm64::machine::Platform::Linux }),
        )
        .unwrap();
    crate::testing::printed(&module)
}

fn count(
    text: &str,
    what: &str,
) -> usize {
    text.matches(what).count()
}

const COPY: &str = include_str!("../tests/lv/copy.ll");

/// The scalar copy stayed scalar: 1920 iterations of one i16 load and store.
#[test]
fn a_copy_loop_is_widened_by_the_pins_factors() {
    let text = run(COPY);
    assert_eq!(count(&text, "load <8 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "store <8 x i16>"), 2, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 16"), "{text}");
    assert_eq!(count(&text, "load i16"), 0, "{text}");
    // The loop the pin marks as vectorized: one loop, no remainder.
    assert_eq!(count(&text, "llvm.loop.isvectorized"), 1, "{text}");
}

const COPY_SINGLE_TRIP: &str = include_str!("../tests/lv/copy_single_trip.ll");

/// A copy of 8 `i16` is one vector iteration (VF 8, IC 1), but its latch still
/// compared the index with 8: a loop that ran once kept its back edge (matmul's
/// `j` loop, +20 instructions at O2). The pin's
/// `simplifyBranchConditionForVFAndUF` makes the latch `br i1 true`.
#[test]
fn a_vector_loop_that_runs_once_leaves_on_its_first_iteration() {
    let text = run(COPY_SINGLE_TRIP);
    assert_eq!(count(&text, "load <8 x i16>"), 1, "{text}");
    assert!(text.contains("br i1 true,"), "{text}");
}

const ADD: &str = include_str!("../tests/lv/binop_add.ll");
const CHAIN: &str = include_str!("../tests/lv/binop_chain.ll");
const SPLAT: &str = include_str!("../tests/lv/binop_splat.ll");
const SHIFT: &str = include_str!("../tests/lv/binop_shift.ll");
const MUL64: &str = include_str!("../tests/lv/binop_mul64.ll");
const UDIV: &str = include_str!("../tests/lv/binop_udiv.ll");
const FP_AXPY: &str = include_str!("../tests/lv/fp_axpy.ll");
const FP_STRIDED: &str = include_str!("../tests/lv/fp_strided.ll");
const SYMBOLIC_STRIDE: &str = include_str!("../tests/lv/symbolic_stride.ll");
const FLOAT_BITS: &str = include_str!("../tests/lv/float_bits.ll");
const FP_CONVERT: &str = include_str!("../tests/lv/fp_convert.ll");
const FP_CONVERT_NARROW: &str = include_str!("../tests/lv/fp_convert_narrow.ll");
const FP_FMULADD: &str = include_str!("../tests/lv/fp_fmuladd.ll");
const FP_SUB_DOUBLE: &str = include_str!("../tests/lv/fp_sub_double.ll");
const FP_NEG_DOUBLE: &str = include_str!("../tests/lv/fp_neg_double.ll");

/// `c[i] = a[i] + b[i]` stayed scalar ("An instruction the vectorizer does not
/// widen yet"); the pin takes VF 8, IC 2 (`opt -passes=loop-vectorize`: four
/// `load <8 x i16>`, step 16) and adds the wide values.
#[test]
fn an_add_of_two_loaded_arrays_is_widened() {
    let text = run(ADD);
    assert_eq!(count(&text, "load <8 x i16>"), 4, "{text}");
    assert_eq!(count(&text, "add <8 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "store <8 x i16>"), 2, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 16"), "{text}");
    assert_eq!(count(&text, "load i16"), 0, "{text}");
}

/// `c[i] = a[i] * b[i] + 2.5` over `float` stayed scalar ("An element type the
/// target has no vector of"); the pin takes VF 4, IC 2 (`opt
/// -passes=loop-vectorize -mcpu=generic`: four `load <4 x float>`, step 8) and
/// splats the constant.
#[test]
fn a_float_multiply_add_of_loaded_arrays_is_widened() {
    let text = run(FP_AXPY);
    assert_eq!(count(&text, "load <4 x float>"), 4, "{text}");
    assert_eq!(count(&text, "fmul <4 x float>"), 2, "{text}");
    assert_eq!(count(&text, "fadd <4 x float>"), 2, "{text}");
    assert_eq!(count(&text, "store <4 x float>"), 2, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 8"), "{text}");
    assert_eq!(count(&text, "load float"), 0, "{text}");
}

/// `d[i] = fmuladd(a[i], k, b[i])`: "Found a non-intrinsic callsite" kept the
/// loop scalar; the pin widens the call (VF 4, IC 2: two `llvm.fmuladd.v4f32`,
/// `k` splatted, step 8).
#[test]
fn a_float_fmuladd_call_is_widened_to_a_vector_intrinsic() {
    let text = run(FP_FMULADD);
    assert_eq!(count(&text, "call <4 x float> @llvm.fmuladd.v4f32("), 2, "{text}");
    assert_eq!(count(&text, "call float @llvm.fmuladd.f32"), 0, "{text}");
    assert_eq!(count(&text, "load <4 x float>"), 4, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 8"), "{text}");
}

/// `b[i] = (float)a[i] * 2.5f`: "An instruction the vectorizer does not widen
/// yet" kept the `sitofp` loop scalar; the pin widens it (VF 4, IC 2: two
/// `sitofp <4 x i32>`, step 8).
#[test]
fn an_int_to_float_conversion_is_widened_with_its_operand() {
    let text = run(FP_CONVERT);
    assert_eq!(count(&text, "sitofp <4 x i32>"), 2, "{text}");
    assert_eq!(count(&text, "fmul <4 x float>"), 2, "{text}");
    assert_eq!(count(&text, "load <4 x i32>"), 2, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 8"), "{text}");
}

/// `b[i] = bits(a[i] * 2.5f) * 5` (the soft-float `f2b` of the sfm16 loops): "A
/// cast the target has no vector instruction for yet" kept a `bitcast float to
/// i32` loop scalar (sfm16_float_mul O2 4009 instructions against clang's
/// 1955); the pin widens it (`bitcast <4 x float> to <4 x i32>`).
#[test]
fn a_bitcast_between_float_and_integer_lanes_is_widened() {
    let text = run(FLOAT_BITS);
    assert!(count(&text, "bitcast <4 x float>") >= 1, "{text}");
    assert!(count(&text, "mul <4 x i32>") >= 1, "{text}");
    assert_eq!(count(&text, "bitcast float"), 0, "{text}");
}

/// `b[i] = (float)a[i] * 2.5f` over `i64`: "A cast that changes the lane width"
/// kept the loop scalar; the pin takes VF 4, IC 1 (`opt
/// -passes=loop-vectorize -mcpu=generic`: one `load <4 x i64>`, one `sitofp
/// <4 x i64> to <4 x float>`, step 4).
#[test]
fn a_narrowing_int_to_float_conversion_is_widened() {
    let text = run(FP_CONVERT_NARROW);
    assert_eq!(count(&text, "load <4 x i64>"), 1, "{text}");
    assert_eq!(count(&text, "sitofp <4 x i64> "), 1, "{text}");
    assert_eq!(count(&text, "fmul <4 x float>"), 1, "{text}");
    assert_eq!(count(&text, "store <4 x float>"), 1, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 4"), "{text}");
}

/// The IDCT pass-1 shape (two stride-8 `i32` loads, `sitofp`, `fmuladd`,
/// consecutive store): "An access that is not consecutive" kept it scalar; the
/// pin makes four scalar loads per access and puts them together with
/// `insertelement` (`CM_Scalarize`, VF 4).
#[test]
fn strided_loads_are_scalarized_and_put_together() {
    let text = run(FP_STRIDED);
    assert_eq!(count(&text, "load i32"), 8, "{text}");
    assert_eq!(count(&text, "insertelement <4 x i32>"), 8, "{text}");
    assert_eq!(count(&text, "sitofp <4 x i32>"), 2, "{text}");
    assert_eq!(count(&text, "call <4 x float> @llvm.fmuladd.v4f32("), 2, "{text}");
    assert_eq!(count(&text, "store <4 x float>"), 1, "{text}");
}

/// `b[i] = a[i * stride] * 2.5f` with a run-time `stride` (the twiddle load of
/// stft_single's butterfly): "An access that is not consecutive" kept the loop
/// scalar; the pin scalarizes the load, one copy of the address computation per
/// lane (`VPReplicateRecipe`), and widens the rest.
#[test]
fn a_load_at_a_run_time_stride_is_scalarized_with_its_address_replicated() {
    let text = run(SYMBOLIC_STRIDE);
    // Two twiddle loads a lane, replicated address and all.
    assert_eq!(count(&text, "insertelement <4 x float>"), 8, "{text}");
    // One copy of the index arithmetic for each of the other three lanes,
    // shared by both loads (one `VPReplicateRecipe` of it).
    assert_eq!(count(&text, " = mul i64 %lane.index"), 3, "{text}");
    assert_eq!(count(&text, "store <4 x float>"), 4, "{text}");
}

/// `double` lanes: pin VF 2, IC 2 (step 4).
#[test]
fn a_double_subtract_of_loaded_arrays_is_widened() {
    let text = run(FP_SUB_DOUBLE);
    assert_eq!(count(&text, "load <2 x double>"), 4, "{text}");
    assert_eq!(count(&text, "fsub <2 x double>"), 2, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 4"), "{text}");
}

/// `c[i] = -(a[i] - b[i])`: the `fneg` was "a binary result used other than by
/// a store or a binary operation"; the pin widens it with the `fsub` (VF 2,
/// IC 2).
#[test]
fn a_float_negation_is_widened_with_its_operand() {
    let text = run(FP_NEG_DOUBLE);
    assert_eq!(count(&text, "fneg <2 x double>"), 2, "{text}");
    assert_eq!(count(&text, "fsub <2 x double>"), 2, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 4"), "{text}");
}

/// A chain of operations feeds one into the next, a constant operand is a
/// splat: pin VF 8, IC 2.
#[test]
fn a_chain_of_binary_operations_is_widened_with_its_constants_splat() {
    let text = run(CHAIN);
    assert_eq!(count(&text, "add <8 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "mul <8 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "ashr <8 x i16>"), 2, "{text}");
    assert!(text.contains("<i16 3, i16 3, i16 3, i16 3, i16 3, i16 3, i16 3, i16 3>"), "{text}");
}

/// One loaded array against a constant: pin VF 16, IC 2.
#[test]
fn an_add_of_a_constant_is_widened() {
    let text = run(SPLAT);
    assert_eq!(count(&text, "load <16 x i8>"), 2, "{text}");
    assert_eq!(count(&text, "add <16 x i8>"), 2, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 32"), "{text}");
}

/// A shift by a constant: pin VF 8, IC 2.
#[test]
fn a_shift_by_a_constant_is_widened() {
    let text = run(SHIFT);
    assert_eq!(count(&text, "shl <8 x i16>"), 2, "{text}");
}

/// The pin leaves `i64` multiplies scalar (a `mul <2 x i64>` has no NEON
/// instruction, so the vector costs more) and does not divide in vectors.
#[test]
fn a_mul_of_i64_and_a_division_stay_scalar() {
    for source in [MUL64, UDIV] {
        let text = run(source);
        assert_eq!(count(&text, "load <"), 0, "{text}");
    }
}

/// Where the pin allows no epilogue it does not interleave
/// (`selectInterleaveCount` L3705 returns 1): a trip count under 16 widened i64
/// copy twice (IC 2, four lanes a step) where the pin takes VF 2, IC 1 (`opt
/// -passes=loop-vectorize`, `icmp eq i64 %index.next, 8` after `add nuw i64
/// %index, 2`).
#[test]
fn a_tiny_trip_count_is_not_interleaved() {
    let text = run(&COPY.replace("i16", "i64").replace("align 2", "align 8").replace("1920", "8"));
    assert_eq!(count(&text, "load <2 x i64>"), 1, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 2"), "{text}");
}

/// `-O1` runs the pass with `VectorizeOnlyWhenForced`: the pin (and clang)
/// widen nothing there, and the scroll fill was widened at O1.
#[test]
fn a_loop_is_left_alone_when_only_forced_loops_are_vectorized() {
    let mut module = crate::testing::parsed(COPY);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(LoopVectorize {
        always: true,
        only_when_forced: true,
        compares: false,
        interleaves: false,
        very_cheap: false,
    });
    manager
        .run_module(
            &mut module,
            std::rc::Rc::new(llrm_arm64::machine::Arm64Machine { platform: llrm_arm64::machine::Platform::Linux }),
        )
        .unwrap();
    assert_eq!(count(&crate::testing::printed(&module), "load <"), 0);
}

/// A trip count VF x IC does not divide (1921) was left scalar ("A scalar
/// epilogue would remain"); the pin widens the first 1920 and leaves the last
/// iteration to a copy of the loop, entered at 1920 (`opt
/// -passes=loop-vectorize` on this loop: `icmp eq i64 %index.next, 1920`, then
/// `%i = phi [ 1920, ..]`).
#[test]
fn a_trip_count_with_a_remainder_is_widened_with_a_scalar_remainder() {
    let text = run(&COPY.replace("1920", "1921"));
    assert_eq!(count(&text, "load <8 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "load i16"), 1, "{text}");
    assert!(text.contains("icmp eq i64 %next, 1920"), "{text}");
    assert!(text.contains("%i = phi i64 [ 0, %entry ]"), "{text}");
    assert!(text.contains("%i.scalar = phi i64 [ 1920, %loop ]"), "{text}");
    assert!(text.contains("icmp eq i64 %next.scalar, 1921"), "{text}");
}

/// The remainder of a loop that starts at 8 resumes at the vector loop's end,
/// `8 + 1920`.
#[test]
fn a_remainder_resumes_where_the_vector_loop_ends() {
    let text = run(&include_str!("../tests/lv/start8.ll").replace("1928", "1929"));
    assert_eq!(count(&text, "load <8 x i16>"), 2, "{text}");
    assert!(text.contains("icmp eq i64 %next, 1928"), "{text}");
    assert!(text.contains("phi i64 [ 1928, %loop ]"), "{text}");
}

/// Under 16 iterations (TinyTripCountVectorThreshold) and at `-Os` the pin
/// allows no epilogue: the loop stays scalar.
#[test]
fn no_remainder_is_made_where_the_pin_allows_none() {
    let text = run(&COPY.replace("1920", "15"));
    assert_eq!(count(&text, "<8 x i16>"), 0, "{text}");
    let text = run(&COPY.replace("1920", "1921").replace(
        "define void @f(ptr noalias %a, ptr noalias %b, i64 %n)",
        "define void @f(ptr noalias %a, ptr noalias %b, i64 %n) optsize",
    ));
    assert_eq!(count(&text, "<8 x i16>"), 0, "{text}");
}

/// `isScalarEpilogueAllowed`: an optsize loop whose trip count VF divides is
/// widened with no remainder (IC 1; it was left scalar, instructions lost at
/// -Os: scroll 1.3M -> 175k); one that needs a runtime check is not.
#[test]
fn an_optsize_loop_is_widened_when_vf_divides_the_trip_count() {
    for attribute in ["optsize", "minsize"] {
        let define = format!("define void @f(ptr noalias %a, ptr noalias %b, i64 %n) {attribute}");
        let text = run(&COPY.replace("define void @f(ptr noalias %a, ptr noalias %b, i64 %n)", &define));
        assert_eq!(count(&text, "load <8 x i16>"), 1, "{attribute}: {text}");
        assert_eq!(count(&text, "load i16"), 0, "{attribute}: {text}");
    }
    let text = run(&MEMCHECK_COPY.replace("i64 %n) {", "i64 %n) optsize {"));
    assert_eq!(count(&text, "<8 x i16>"), 0, "{text}");
}

/// `dot` and `tile` at -Os (bench, arm64): the pin widens a reduction at
/// `optsize` by cost per lane and leaves the accumulator start and the
/// horizontal step out of the price (`VPlan::cost` counts the loop region
/// only); the vector loop was 292 and 132 bytes against gcc's scalar 144 and
/// 80. Priced with that work, a reduction whose loop is no smaller than the
/// scalar one stays scalar; a copy has none and is still widened.
#[test]
fn an_optsize_reduction_stays_scalar_where_its_vector_loop_is_not_smaller() {
    let dot = DOT_SEXT.replace("2000", "48");
    let sized = |text: &str| {
        text.replace(
            "define i64 @f(ptr noalias %a, ptr noalias %b)",
            "define i64 @f(ptr noalias %a, ptr noalias %b) optsize",
        )
    };
    let text = run(&dot);
    assert!(count(&text, "load <") > 0, "at speed the loop is widened: {text}");
    let text = run(&sized(&dot));
    assert_eq!(count(&text, "load <"), 0, "at -Os the scalar loop is smaller: {text}");
    let text = run(&COPY.replace("1920", "1024").replace(
        "define void @f(ptr noalias %a, ptr noalias %b, i64 %n)",
        "define void @f(ptr noalias %a, ptr noalias %b, i64 %n) optsize",
    ));
    assert!(count(&text, "load <") > 0, "a copy has no work outside the loop: {text}");
}

/// x86 prices vectors too; its tuning says whether an optsize loop is widened.
pub(crate) struct X86At(pub(crate) std::rc::Rc<llrm_x86::tti::X86>);

impl llrm_mir::target::Machine for X86At {
    fn has_vector_mir(&self) -> bool {
        true
    }

    fn tti(&self) -> Option<std::rc::Rc<dyn llrm_mir::tti::Tti>> {
        Some(self.0.clone())
    }

    fn spaces(&self) -> llrm_mir::spaces::Spaces {
        Neutral.spaces()
    }

    fn foreign_span(
        &self,
        a: (i64, i64),
        b: (i64, i64),
        c: i64,
    ) -> Option<(i64, i64)> {
        Neutral.foreign_span(a, b, c)
    }

    fn costs(&self) -> llrm_mir::target::OperationCosts {
        Neutral.costs()
    }

    fn registers(&self) -> i64 {
        Neutral.registers()
    }

    fn call_registers(&self) -> i64 {
        Neutral.call_registers()
    }

    fn address_forms(&self) -> Vec<llrm_mir::target::AddressForm> {
        Neutral.address_forms()
    }
}

fn run_x86(
    source: &str,
    at_size: bool,
) -> String {
    run_x86_tuned(source, llrm_mir::target::Tuning { vectorize_at_size: at_size, ..llrm_mir::target::Tuning::PIN })
}

fn run_x86_tuned(
    source: &str,
    tuning: llrm_mir::target::Tuning,
) -> String {
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap().with_tuning(tuning);
    let mut module = parsed(source);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(LoopVectorize {
        always: true,
        only_when_forced: false,
        compares: false,
        interleaves: false,
        very_cheap: false,
    });
    manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
    crate::testing::printed(&module)
}

/// Retiring LV-OS made 15 m64 -Os corpus files 5-50% bigger (byval_struct 183
/// -> 269 B): a target whose tuning says no keeps its optsize loops scalar.
#[test]
fn an_optsize_loop_stays_scalar_where_the_tuning_says_so() {
    let optsize = COPY.replace(
        "define void @f(ptr noalias %a, ptr noalias %b, i64 %n)",
        "define void @f(ptr noalias %a, ptr noalias %b, i64 %n) optsize",
    );
    assert!(count(&run_x86(&optsize, true), "x i16>") > 0, "the premise: the pin widens it");
    assert_eq!(count(&run_x86(&optsize, false), "x i16>"), 0);
    assert!(count(&run_x86(COPY, false), "x i16>") > 0, "a loop at speed is widened either way");
}

/// mem_length_boundaries_m32: `sum += dst[i]` (bytes into an `i64`) stayed at
/// the pin's VF 2 (the widest type) while gcc sums 16 bytes a trip: 142,319
/// instructions to gcc's 137,355. With the pin's own
/// `-vectorizer-maximize-bandwidth` (the smallest type sizes the VF) it is a
/// VF 16 loop, 266,570 total to gcc's 341,638 in the pin itself.
#[test]
fn a_byte_sum_into_a_wide_total_is_sized_by_the_smallest_type_where_the_tuning_says_so() {
    let source = include_str!("../tests/lv/sum_zext_bytes.ll");
    let pin = llrm_mir::target::Tuning::PIN;
    assert_eq!(count(&run_x86_tuned(source, pin), "<16 x i8>"), 0, "the pin keeps it narrow");
    let wide = run_x86_tuned(source, llrm_mir::target::Tuning { maximize_vector_bandwidth: true, ..pin });
    assert!(count(&wide, "load <16 x i8>") > 0, "{wide}");
}

/// A trip count `n` the loop is given: the pin checks `n < 16` (minimum
/// iterations), widens `n - n % 16` iterations (`n.vec`), tests `n == n.vec` in
/// the middle block and enters the remainder at `n.vec`, or at 0 for a short
/// loop.
#[test]
fn a_symbolic_trip_count_is_checked_at_run_time() {
    let text = run(include_str!("../tests/lv/symbolic_trip.ll"));
    assert_eq!(count(&text, "load <8 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "load <4 x i16>"), 1, "{text}");
    assert_eq!(count(&text, "load i16"), 1, "{text}");
    assert!(text.contains("%min.iters.check2 = icmp ult i64 %n, 16"), "{text}");
    assert!(text.contains("%n.mod.vf = and i64 %n, 15"), "{text}");
    assert!(text.contains("%n.vec = sub i64 %n, %n.mod.vf"), "{text}");
    assert!(text.contains("icmp eq i64 %next, %n.vec"), "{text}");
    assert!(text.contains("%cmp.n = icmp eq i64 %n, %n.vec"), "{text}");
    // Its remainder is widened in turn, at 4 lanes as the pin: that loop's `n <
    // 4` comes first.
    assert!(text.contains("%iter.check = icmp ult i64 %n, 4"), "{text}");
    assert!(text.contains("%bc.resume.val = phi i64 [ %n.vec, %middle.block ]"), "{text}");
    assert!(text.contains("br i1 %min.iters.check2, label %vector.ph1, label %vector.ph"), "{text}");
}

/// A loop starting at 8 against a symbolic bound: the iterations are
/// `bound - 8` and the vector loop ends at `8 + n.vec` (`ind.end`).
#[test]
fn a_symbolic_bound_from_a_nonzero_start_counts_from_the_start() {
    let text = run(&include_str!("../tests/lv/symbolic_trip.ll").replace("[ 0, %entry ]", "[ 8, %entry ]"));
    assert!(text.contains("%n.trip = sub i64 %n, 8"), "{text}");
    assert!(text.contains("%ind.end = add i64 8, %n.vec"), "{text}");
    assert!(text.contains("icmp eq i64 %next, %ind.end"), "{text}");
    assert!(text.contains("%bc.resume.val = phi i64 [ %ind.end, %middle.block ]"), "{text}");
}

/// Run again over its own output the pass would widen the remainder again (its
/// bound is symbolic): the pin marks the loops `llvm.loop.isvectorized` and a
/// later run leaves them alone.
#[test]
fn the_loops_it_made_are_not_widened_again() {
    let once = run(include_str!("../tests/lv/symbolic_trip.ll"));
    assert_eq!(count(&once, "llvm.loop.isvectorized"), 2, "{once}");
    assert_eq!(count(&once, "llvm.loop.unroll.runtime.disable"), 2, "{once}");
    let twice = run(&once);
    assert_eq!(count(&twice, "load <8 x i16>"), 2, "{twice}");
    assert_eq!(count(&twice, "load <4 x i16>"), 1, "{twice}");
}

/// The store 80 elements ahead of the load bounds the safe distance: the pin
/// keeps VF 8 and IC 1 (remark "vectorization width: 8, interleaved count: 1");
/// IC 2 was the whole copy loop's.
#[test]
fn a_forward_dependence_bounds_the_widening() {
    let text = run(include_str!("../tests/lv/scroll_offset.ll"));
    assert_eq!(count(&text, "load <8 x i16>"), 1, "{text}");
    assert_eq!(count(&text, "store <8 x i16>"), 1, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 8"), "{text}");
}

/// A copy loop whose induction starts at 8 (exit at 1928) was refused as "No
/// canonical induction variable"; the pin widens it like the zero-start loop
/// (VF 8, IC 2): its vector loop counts from its own canonical IV.
#[test]
fn an_induction_that_starts_past_zero_is_widened() {
    let text = run(include_str!("../tests/lv/start8.ll"));
    assert_eq!(count(&text, "load <8 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "store <8 x i16>"), 2, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 16"), "{text}");
}

/// A fill of an invariant value was refused as "A stored value that is not a
/// loaded one"; the pin broadcasts it in the preheader and stores the splat
/// (VF 8, IC 2: remark on `tests/lv/fill.ll`).
#[test]
fn a_fill_with_an_invariant_value_stores_a_splat() {
    let text = run(include_str!("../tests/lv/fill.ll"));
    assert_eq!(count(&text, "store <8 x i16> %broadcast.splat"), 2, "{text}");
    assert_eq!(count(&text, "insertelement <8 x i16> poison, i16 %x, i64 0"), 1, "{text}");
    assert_eq!(count(&text, "store i16"), 0, "{text}");
}

/// The same fill of a constant needs no instruction: the stores take the
/// constant splat (the pin prints `splat (i16 7)`).
#[test]
fn a_fill_with_a_constant_stores_a_constant_splat() {
    let text = run(include_str!("../tests/lv/fill_const.ll"));
    assert_eq!(count(&text, "store <8 x i16> <i16 7,"), 2, "{text}");
    assert_eq!(count(&text, "insertelement"), 0, "{text}");
}

/// A loop returning its last index (`ret %i` through an exit phi) would return
/// the last vector iteration's index (1904, not 1919) once widened; the pin
/// fixes it up in the middle block. Left scalar until that is translated
/// (LVP5).
#[test]
fn an_induction_used_after_the_loop_is_left_scalar() {
    let text = run(include_str!("../tests/lv/exit_value.ll"));
    assert_eq!(count(&text, "<8 x i16>"), 0, "{text}");
}

/// An exit phi of an invariant value gets an arm from the middle block and
/// from the remainder; both leave to the one exit (the arm from the loop that
/// is now the vector loop is gone).
#[test]
fn an_exit_phi_takes_an_arm_from_each_way_out() {
    let source = include_str!("../tests/lv/symbolic_trip.ll")
        .replace("define void", "define i32")
        .replace("ret void", "%r = phi i32 [ 7, %loop ]\n  ret i32 %r");
    let text = run(&source);
    assert_eq!(count(&text, "load <8 x i16>"), 2, "{text}");
    assert!(
        text.contains("%r = phi i32 [ 7, %middle.block ], [ 7, %middle.block1 ], [ 7, %loop.scalar.scalar ]"),
        "{text}"
    );
}

/// The splat of an invariant stored value is made in `vector.ph`, where the
/// pin makes it, not in the preheader the run-time check branches out of (the
/// short-trip path does not pay for it).
#[test]
fn a_splat_is_made_in_the_vector_preheader() {
    let text = run(include_str!("../tests/lv/symbolic_fill.ll"));
    let at = |label: &str| text.find(label).unwrap_or_else(|| panic!("no {label} in {text}"));
    let splat = at("insertelement <2 x i64> poison, i64 %v");
    assert!(at("vector.ph:") < splat && splat < at("\nloop:"), "{text}");
    assert_eq!(count(&text, "store <2 x i64> %broadcast.splat"), 2, "{text}");
}

const SUM: &str = include_str!("../tests/lv/sum_sext.ll");
const SUM_REMAINDER: &str = include_str!("../tests/lv/sum_sext_rem.ll");

/// A sum of sign-extended loads stayed one scalar loop ("Reductions are not
/// widened yet"); the pin keeps the loop scalar and interleaves it four times
/// (`-force-vector-width=1`: "interleaved loop (interleaved count: 4)"): four
/// copies of the body on their own accumulators, `index + k`, the step 4 and
/// three `bin.rdx` in the middle block.
#[test]
fn a_sum_is_interleaved_four_times_on_separate_accumulators() {
    let text = run(SUM);
    assert_eq!(count(&text, "load i16"), 4, "{text}");
    // The index and the sum, three more sums, and the exit's.
    assert_eq!(count(&text, "= phi i64"), 6, "{text}");
    assert_eq!(count(&text, "= add i64 %sum"), 3, "{text}");
    assert!(text.contains("%bin.rdx2 = add i64 %sum.3, %bin.rdx1"), "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 4"), "{text}");
    assert_eq!(count(&text, "llvm.loop.isvectorized"), 1, "{text}");
}

/// A trip count the copies do not divide leaves a remainder that resumes the
/// sum from `bc.merge.rdx` and hands its own last value to the exit.
#[test]
fn an_interleaved_sum_with_a_remainder_resumes_from_the_folded_value() {
    let text = run(SUM_REMAINDER);
    assert_eq!(count(&text, "= add i64 %sum"), 3, "{text}");
    assert_eq!(count(&text, "load i16"), 5, "{text}");
    // The remainder starts from the folded sum; a constant trip count has no
    // scalar.ph.
    assert!(text.contains("%s.scalar = phi i64 [ %bin.rdx2, %middle.block ]"), "{text}");
    assert!(!text.contains("bc.merge.rdx"), "{text}");
    assert!(text.contains("%r = phi i64 [ %sum.scalar, %loop.scalar ]"), "{text}");
}

const SUM_N: &str = include_str!("../tests/lv/sum_sext_n.ll");

/// A run-time trip count checks `min.iters.check`, and the remainder resumes
/// the sum from `bc.merge.rdx` (the folded value, or the start where the
/// interleaved loop was skipped), as the pin's (IC 4).
#[test]
fn an_interleaved_sum_of_a_run_time_count_merges_the_sum_at_scalar_ph() {
    let text = run(SUM_N);
    assert!(text.contains("min.iters.check"), "{text}");
    assert!(text.contains("%bc.merge.rdx = phi i64 [ %bin.rdx2, %middle.block ], [ 0, %entry ]"), "{text}");
    assert!(text.contains("%s.scalar = phi i64 [ %bc.merge.rdx, %scalar.ph ]"), "{text}");
    assert!(text.contains("%r = phi i64 [ %bin.rdx2, %middle.block ], [ %sum.scalar, %loop.scalar ]"), "{text}");
}

const SUM_STEP_USED: &str = include_str!("../tests/lv/sum_step_used.ll");

/// The body read the induction's step (`counts[i] * (i + 1)`, histo): the
/// interleaver rewrote that `add` to step by 4, so every product was by
/// `i + 4` and the sum came out wrong (histo -O2 gave 535552). The step stays
/// `i + 1` for the body and the induction gets its own `index.next`.
#[test]
fn an_induction_step_the_body_reads_keeps_its_value() {
    let text = run(SUM_STEP_USED);
    assert!(text.contains("%next = add nuw nsw i64 %i, 1"), "{text}");
    assert!(text.contains("%index.next = add i64 %i, 4"), "{text}");
    assert!(text.contains("%done = icmp eq i64 %index.next, 256"), "{text}");
    assert!(text.contains("%i = phi i64 [ 0, %entry ], [ %index.next, %loop ]"), "{text}");
}

const SUM_PLAIN: &str = include_str!("../tests/lv/sum_plain.ll");

/// A sum the pin vectorizes (VF 8, IC 2: "Interleaving because of
/// reductions") is widened, not interleaved alone as four scalar copies
/// (huge -O2 ran 12,213 more instructions). Since reductions widen the loop
/// has a `bin.rdx` of its own, the fold of the two `<8 x i64>` parts, so the
/// test pins the vector loads and the one `vector.reduce.add.v8i64`.
#[test]
fn a_sum_a_vector_factor_takes_is_not_interleaved_alone() {
    let text = run(SUM_PLAIN);
    assert_eq!(count(&text, "load <8 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "load i16"), 0, "{text}");
    assert_eq!(count(&text, "%bin.rdx = add <8 x i64>"), 1, "{text}");
    assert_eq!(count(&text, "call i64 @llvm.vector.reduce.add.v8i64"), 1, "{text}");
}

const REM_STORE: &str = include_str!("../tests/lv/rem_store.ll");

/// A remainder by a constant stored per element is vectorized by the pin
/// (huge -O2: VF 8); the target prices no vector division here, which read as
/// "the pin stays scalar" and interleaved the loop alone (+31,612
/// instructions).
#[test]
fn a_remainder_the_pin_may_vectorize_is_not_interleaved_alone() {
    let text = run(REM_STORE);
    assert_eq!(count(&text, "urem i32"), 1, "{text}");
}

const DOT_SEXT: &str = include_str!("../tests/lv/dot_sext.ll");

/// A dot product of extended shorts is vectorized by the pin (dot -O2: VF 8,
/// widening multiplies; IC 2); the `i64` multiply has no vector price here,
/// which read as scalarized and interleaved the loop alone (+160
/// instructions). The widened loop has a `bin.rdx` (the fold of the two
/// `<8 x i64>` parts), so the test pins the vector loads and the one
/// `vector.reduce.add.v8i64`.
#[test]
fn a_dot_product_of_extended_values_is_not_interleaved_alone() {
    let text = run(DOT_SEXT);
    assert_eq!(count(&text, "load <8 x i16>"), 4, "{text}");
    assert_eq!(count(&text, "load i16"), 0, "{text}");
    assert_eq!(count(&text, "%bin.rdx = add <8 x i64>"), 1, "{text}");
    assert_eq!(count(&text, "call i64 @llvm.vector.reduce.add.v8i64"), 1, "{text}");
}

const FP_CANON_SUM: &str = include_str!("../tests/lv/fp_canon_sum.ll");
const FP_SCALE: &str = include_str!("../tests/lv/fp_scale.ll");

/// `sfm16_float_add`'s loop stayed one scalar loop ("An element type the target
/// has no cost for"): the pin prices VF 4 at 48 against the scalar 11
/// (`-debug-only=loop-vectorize`), keeps it scalar and interleaves it four
/// times.
#[test]
fn a_loop_the_pin_finds_vectorization_not_beneficial_for_is_interleaved() {
    let text = run(FP_CANON_SUM);
    assert_eq!(count(&text, "fcmp uno"), 4, "{text}");
    // Four accumulators and the exit's.
    assert_eq!(count(&text, "= phi i32"), 5, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 4"), "{text}");
    assert_eq!(count(&text, "llvm.loop.isvectorized"), 1, "{text}");
}

/// A scale of consecutive floats the pin widens (VF 4, IC 2) is widened, not
/// interleaved alone: interleaving where a vector factor takes the loop was the
/// +12,213 and +31,612 instruction failure; while floats were not widened the
/// loop stayed scalar for that reason.
#[test]
fn a_float_loop_the_pin_vectorizes_is_widened_not_interleaved_alone() {
    let text = run(FP_SCALE);
    assert_eq!(count(&text, "fmul <4 x float>"), 2, "{text}");
    assert_eq!(count(&text, "fmul float"), 0, "{text}");
    assert_eq!(count(&text, "llvm.loop.isvectorized"), 1, "{text}");
}

const MEMCHECK_COPY: &str = include_str!("../tests/lv/memcheck_copy.ll");
const MEMCHECK_COPY_CONST: &str = include_str!("../tests/lv/memcheck_copy_const.ll");

/// `b[i] = a[i]` over plain pointers stayed scalar (`Runtime memory checks are
/// needed`). The pin's block order (`opt -passes=loop-vectorize`): the
/// iteration check, `vector.memcheck` (one `diff.check`), `vector.ph`; an
/// overlap runs the scalar loop whole, from index 0.
#[test]
fn plain_pointers_are_widened_behind_a_memory_check() {
    let text = run(MEMCHECK_COPY);
    assert_eq!(count(&text, "vector.memcheck:"), 1, "{text}");
    assert_eq!(count(&text, "diff.check = icmp ult"), 1, "{text}");
    assert_eq!(count(&text, "load <8 x i16>"), 2, "{text}");
    let check = text.split("vector.memcheck:").nth(1).expect("the block").split("vector.ph:").next().unwrap();
    assert!(check.contains("br i1 %diff.check, label %scalar.ph, label %vector.ph"), "{text}");
    assert!(text.contains("[ 0, %vector.memcheck ]"), "{text}");
}

/// The checks' pointer casts go behind each pointer's definition, not at the
/// preheader's end, and `vector.memcheck` took as many of its last instructions
/// for checks: `%target`'s load was made there, which a short count jumps past,
/// and the scalar loop stored through a register nothing had written.
#[test]
fn a_memory_check_leaves_the_preheaders_own_instructions_there() {
    let text = run(include_str!("../tests/lv/memcheck_loaded_pointer.ll"));
    let preheader = text.split("ph:").nth(1).expect("the block").split("vector.memcheck:").next().unwrap();
    assert!(preheader.contains("%target = load ptr, ptr %holder"), "{text}");
}

/// A constant trip count the lanes divide needs no remainder, but a memory
/// conflict runs the scalar loop: the check keeps its `scalar.ph`.
#[test]
fn a_memory_check_keeps_the_remainder_of_a_divisible_constant_trip() {
    let text = run(MEMCHECK_COPY_CONST);
    assert_eq!(count(&text, "vector.memcheck:"), 1, "{text}");
    assert_eq!(count(&text, "scalar.ph:"), 1, "{text}");
    assert_eq!(count(&text, "load <8 x i16>"), 2, "{text}");
}

/// `computeMaxVF` at `optsize` (`runtimeChecksRequired`): a loop that needs a
/// memory check stays scalar even where the lanes divide its trip count. arm64
/// -Os `host_text_row` was widened with a `vector.memcheck` and a scalar
/// fallback, 31 instructions against the pin's scalar 19.
#[test]
fn an_optsize_loop_that_needs_a_memory_check_stays_scalar() {
    for attribute in ["optsize", "minsize"] {
        let text = run(&MEMCHECK_COPY_CONST.replace("i64 %n) {", &format!("i64 %n) {attribute} {{")));
        assert_eq!(count(&text, "vector.memcheck:"), 0, "{attribute}: {text}");
        assert_eq!(count(&text, "<8 x i16>"), 0, "{attribute}: {text}");
    }
}

const INDUCTION_TRUNC: &str = include_str!("../tests/lv/induction_trunc.ll");
const INDUCTION_VALUE: &str = include_str!("../tests/lv/induction_value.ll");
const INDUCTION_START: &str = include_str!("../tests/lv/induction_start.ll");
const INDUCTION_VALUE_REVERSE: &str = include_str!("../tests/lv/induction_value_reverse.ll");
const INDUCTION_VALUE_REVERSE_STORE: &str = include_str!("../tests/lv/induction_value_reverse_store.ll");

/// `a[i] = ((i * 7) & 255) | 0x700` over `i16` (scroll's init loop) stayed
/// scalar ("A value the loop computes that is not widened": the `trunc` of the
/// induction); the pin takes VF 8, IC 2 on a `<8 x i16>` `vec.ind` that
/// replaces the `trunc`.
#[test]
fn a_truncated_induction_is_widened_to_a_vec_ind() {
    let text = run(INDUCTION_TRUNC);
    assert!(text.contains("<i16 0, i16 1, i16 2, i16 3, i16 4, i16 5, i16 6, i16 7>"), "{text}");
    assert_eq!(count(&text, "phi <8 x i16>"), 1, "{text}");
    assert_eq!(count(&text, "step.add = add <8 x i16>"), 1, "{text}");
    assert_eq!(count(&text, "vec.ind.next = add <8 x i16>"), 1, "{text}");
    assert_eq!(count(&text, "mul <8 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "store <8 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "trunc"), 0, "{text}");
}

/// `a[i] = i + 5` over `i64`: the induction read as a value is a `<2 x i64>`
/// `vec.ind` (pin VF 2, IC 2).
#[test]
fn an_induction_read_as_a_value_is_widened() {
    let text = run(INDUCTION_VALUE);
    assert!(text.contains("<i64 0, i64 1>"), "{text}");
    assert_eq!(count(&text, "phi <2 x i64>"), 1, "{text}");
    assert_eq!(count(&text, "add <2 x i64>"), 4, "{text}");
    assert_eq!(count(&text, "store <2 x i64>"), 2, "{text}");
}

/// A run-time start: the lanes begin at the truncated start plus the lane
/// numbers, made in the vector preheader (`induction`).
#[test]
fn an_induction_that_starts_at_a_run_time_value_is_widened() {
    let text = run(INDUCTION_START);
    assert!(text.contains("induction = add <8 x i16>"), "{text}");
    assert_eq!(count(&text, "phi <8 x i16>"), 1, "{text}");
    assert_eq!(count(&text, "store <8 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "store <4 x i16>"), 1, "{text}");
}

/// A count-down loop that reads its induction as a value (recsum's
/// `(n * 3) % 11`) stayed scalar ("The induction is read as a value in a loop
/// that counts down"); the pin takes VF 4, IC 4 on a `<4 x i32>` `vec.ind`
/// that starts at `<1999, 1998, 1997, 1996>` and steps by -4 a part.
#[test]
fn a_count_down_induction_read_as_a_value_is_widened() {
    let text = run(INDUCTION_VALUE_REVERSE);
    assert!(text.contains("<i32 1999, i32 1998, i32 1997, i32 1996>"), "{text}");
    assert_eq!(count(&text, "step.add = add <4 x i32>"), 1, "{text}");
    assert_eq!(count(&text, "vec.ind.next = add <4 x i32>"), 1, "{text}");
    assert_eq!(count(&text, "mul <4 x i32>"), 4, "{text}");
}

/// `a[i] = i` counting down: a `vec.ind` in iteration order stored at the
/// lowest address first would write each lane to the wrong element (the pin
/// reverses it); the loop stays scalar until LV-R1.
#[test]
fn a_count_down_induction_stored_through_a_reverse_access_stays_scalar() {
    let text = run(INDUCTION_VALUE_REVERSE_STORE);
    assert_eq!(count(&text, "vec.ind"), 0, "{text}");
    assert_eq!(count(&text, "store <"), 0, "{text}");
}

const REVERSE_COPY: &str = include_str!("../tests/lv/reverse_copy.ll");
const REVERSE_SYMBOLIC: &str = include_str!("../tests/lv/reverse_symbolic.ll");
const REVERSE_MIXED: &str = include_str!("../tests/lv/reverse_mixed.ll");
const FORWARD_PHI_EXIT: &str = include_str!("../tests/lv/forward_phi_exit.ll");

/// scroll's `for (i = 1919; i >= 0; --i) s[i + 80] = s[i]` stayed 1920 scalar
/// iterations ("No integer induction that steps by one"); the pin takes VF 8,
/// IC 2: loads at `-7` and `-15` elements from the address of the first
/// iteration, stores likewise, no `shufflevector` (the reverses cancel), and
/// the loop leaves when the stepped induction is `-1`.
#[test]
fn a_reverse_copy_is_widened_on_the_lowest_addresses_without_a_shuffle() {
    let text = run(REVERSE_COPY);
    assert_eq!(count(&text, "load <8 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "store <8 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "i64 -7"), 2, "{text}");
    assert_eq!(count(&text, "i64 -15"), 2, "{text}");
    assert_eq!(count(&text, "shufflevector"), 0, "{text}");
    assert!(text.contains("add nsw i64 %i, -16"), "{text}");
    assert!(text.contains("icmp eq i64 %next, -1"), "{text}");
}

/// The same with a run-time start: the iterations are `start - bound`, the end
/// `start - n.vec` (the pin: `sub %n, %n.vec`).
#[test]
fn a_reverse_copy_from_a_run_time_start_counts_its_iterations_down() {
    let text = run(REVERSE_SYMBOLIC);
    assert_eq!(count(&text, "load <8 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "load <4 x i16>"), 1, "{text}");
    assert!(text.contains("n.trip = sub i64 %n, -1"), "{text}");
    assert!(text.contains("ind.end = sub i64 %n, %n.vec"), "{text}");
    assert!(text.contains("bc.resume.val"), "{text}");
}

/// A loop that counts down and writes forward keeps a reverse `shufflevector`
/// in the pin (VF 8, IC 2); the arm64 selector declines it, so the loop stays
/// scalar until LV-R1.
#[test]
fn a_loop_that_counts_down_and_writes_forward_stays_scalar() {
    let text = run(REVERSE_MIXED);
    assert_eq!(count(&text, "<8 x i16>"), 0, "{text}");
}

/// A loop counting up that tests the induction before its step (`i == 1919`)
/// was left alone ("The exit test is not the stepped induction against a
/// loop-invariant bound"); the pin takes VF 8, IC 2, and the test moves onto
/// the step.
#[test]
fn an_exit_test_on_the_induction_before_its_step_is_moved_onto_the_step() {
    let text = run(FORWARD_PHI_EXIT);
    assert_eq!(count(&text, "load <8 x i16>"), 2, "{text}");
    assert!(text.contains("icmp eq i64 %next, 1920"), "{text}");
}

/// The widened loops compute what the scalar ones do: a fill, then scroll's
/// overlapping reverse copy (`s[i + 80] = s[i]`, `i` from 1919 down), then a
/// checksum of elements across the seams, run by the interpreter before and
/// after. A wrong lane order, an end pointer off by a lane or an exit never
/// taken changes the answer (or exhausts the fuel).
#[test]
fn a_reverse_copy_keeps_the_answers_of_the_scalar_loop() {
    let source = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"
@s = global [2000 x i16] zeroinitializer, align 2
define i64 @f() {
entry:
  br label %fill
fill:
  %i = phi i64 [ 0, %entry ], [ %in, %fill ]
  %t = trunc i64 %i to i16
  %m = mul i16 %t, 7
  %v = add i16 %m, 3
  %p = getelementptr inbounds i16, ptr @s, i64 %i
  store i16 %v, ptr %p, align 2
  %in = add nuw nsw i64 %i, 1
  %fd = icmp eq i64 %in, 2000
  br i1 %fd, label %back, label %fill
back:
  br label %loop
loop:
  %j = phi i64 [ 1919, %back ], [ %next, %loop ]
  %a = getelementptr inbounds i16, ptr @s, i64 %j
  %x = load i16, ptr %a, align 2
  %b = getelementptr inbounds i8, ptr %a, i64 160
  store i16 %x, ptr %b, align 2
  %next = add nsw i64 %j, -1
  %done = icmp eq i64 %j, 0
  br i1 %done, label %exit, label %loop
exit:
  %p0 = getelementptr inbounds i16, ptr @s, i64 0
  %p1 = getelementptr inbounds i16, ptr @s, i64 79
  %p2 = getelementptr inbounds i16, ptr @s, i64 80
  %p3 = getelementptr inbounds i16, ptr @s, i64 81
  %p4 = getelementptr inbounds i16, ptr @s, i64 1000
  %p5 = getelementptr inbounds i16, ptr @s, i64 1999
  %l0 = load i16, ptr %p0, align 2
  %l1 = load i16, ptr %p1, align 2
  %l2 = load i16, ptr %p2, align 2
  %l3 = load i16, ptr %p3, align 2
  %l4 = load i16, ptr %p4, align 2
  %l5 = load i16, ptr %p5, align 2
  %e0 = zext i16 %l0 to i64
  %e1 = zext i16 %l1 to i64
  %e2 = zext i16 %l2 to i64
  %e3 = zext i16 %l3 to i64
  %e4 = zext i16 %l4 to i64
  %e5 = zext i16 %l5 to i64
  %s1 = shl i64 %e1, 16
  %s2 = shl i64 %e2, 32
  %s3 = shl i64 %e3, 8
  %s4 = shl i64 %e4, 24
  %s5 = shl i64 %e5, 40
  %o1 = xor i64 %e0, %s1
  %o2 = xor i64 %o1, %s2
  %o3 = xor i64 %o2, %s3
  %o4 = xor i64 %o3, %s4
  %o5 = xor i64 %o4, %s5
  ret i64 %o5
}
";
    let before = crate::testing::parsed(source);
    let after = crate::testing::parsed(&run(source));
    let answer = |module: &llrm_mir::module::Module| {
        llrm_mir::interpret::run(module, "f", Vec::new(), 2_000_000).unwrap_or_else(|trap| panic!("{trap:?}"))
    };
    let text = run(source);
    assert!(text.contains("<8 x i16>"), "the reverse loop was not widened:\n{text}");
    assert_eq!(answer(&after), answer(&before), "{text}");
}

const REVERSE_UPDATE_INDEX: &str = include_str!("../tests/lv/reverse_update_index.ll");
const FORWARD_UPDATE_INDEX: &str = include_str!("../tests/lv/forward_update_index.ll");

/// `for (i = n; i > 0; i--) a[i + 2] = a[i - 1]` indexes with the update `i -
/// 1`, which the widened loop steps by VF x IC. The widened addresses read the
/// stepped update and sat VF x IC - 1 bytes low: 340 of the 1000 overlapping
/// copies of the arm64 -O2 build wrote below the destination. Run by the
/// interpreter before and after.
#[test]
fn a_reverse_copy_indexed_by_the_induction_update_keeps_the_answers_of_the_scalar_loop() {
    assert_widened_copy_keeps_answers(REVERSE_UPDATE_INDEX);
}

/// The same for a loop that counts up and indexes with its update (`a[i + 1]`
/// by the stepped `i`).
#[test]
fn a_forward_copy_indexed_by_the_induction_update_keeps_the_answers_of_the_scalar_loop() {
    assert_widened_copy_keeps_answers(FORWARD_UPDATE_INDEX);
}

/// Widens `f` (a copy of `n` bytes at `@s + 8`, three bytes on), runs the
/// interpreter before and after on sizes around the vector width, and compares
/// a checksum of the whole array.
fn assert_widened_copy_keeps_answers(f: &str) {
    let source = format!(
        "{f}
@s = global [200 x i8] zeroinitializer, align 16
define i64 @g(i64 %n) {{
entry:
  br label %fill
fill:
  %i = phi i64 [ 0, %entry ], [ %in, %fill ]
  %v = trunc i64 %i to i8
  %m = mul i8 %v, 13
  %w = add i8 %m, 5
  %p = getelementptr inbounds i8, ptr @s, i64 %i
  store i8 %w, ptr %p, align 1
  %in = add nuw nsw i64 %i, 1
  %fd = icmp eq i64 %in, 200
  br i1 %fd, label %run, label %fill
run:
  %base = getelementptr inbounds i8, ptr @s, i64 8
  call void @f(ptr %base, i64 %n)
  br label %sum
sum:
  %k = phi i64 [ 0, %run ], [ %kn, %sum ]
  %acc = phi i64 [ 0, %run ], [ %an, %sum ]
  %q = getelementptr inbounds i8, ptr @s, i64 %k
  %x = load i8, ptr %q, align 1
  %xe = zext i8 %x to i64
  %mul = mul i64 %acc, 31
  %an = add i64 %mul, %xe
  %kn = add nuw nsw i64 %k, 1
  %kd = icmp eq i64 %kn, 200
  br i1 %kd, label %out, label %sum
out:
  ret i64 %an
}}
"
    );
    let before = crate::testing::parsed(&source);
    let text = run(&source);
    assert!(text.contains("<16 x i8>"), "the loop was not widened:\n{text}");
    let after = crate::testing::parsed(&text);
    let answer = |module: &llrm_mir::module::Module, n: i64| {
        llrm_mir::interpret::run(
            module,
            "g",
            vec![llrm_mir::interpret::Val::Int { bits: n as u128, width: 64 }],
            5_000_000,
        )
        .unwrap_or_else(|trap| panic!("n = {n}: {trap:?}\n{}", crate::testing::printed(module)))
    };
    for n in [1, 3, 31, 32, 33, 63, 64, 65, 100] {
        let want = answer(&before, n);
        assert_eq!(answer(&after, n), want, "n = {n}:\n{text}");
    }
}

const EPILOGUE_SUM: &str = include_str!("../tests/lv/epilogue_sum.ll");
const EPILOGUE_SUM_DYNAMIC: &str = include_str!("../tests/lv/epilogue_sum_dynamic.ll");
const REDUCTION_SUM: &str = include_str!("../tests/lv/reduction_sum.ll");
const SCROLL_CHECKSUM: &str = include_str!("../tests/lv/scroll_checksum.ll");
const SUM_ZEXT_BYTES: &str = include_str!("../tests/lv/sum_zext_bytes.ll");

/// textfill's checksum (a sum of 4000 extended bytes) stayed scalar: VF 16
/// makes `<16 x i64>` lanes, eight registers, which the plan did not take
/// (32009 instructions at -O2). The pin takes VF 16, IC 2.
#[test]
fn a_sum_of_extended_bytes_takes_the_vector_factor_of_the_bytes() {
    let text = run(SUM_ZEXT_BYTES);
    assert_eq!(count(&text, "load <16 x i8>"), 2, "{text}");
    assert_eq!(count(&text, "zext <16 x i8>"), 2, "{text}");
    assert_eq!(count(&text, "call i64 @llvm.vector.reduce.add.v16i64"), 1, "{text}");
}

/// `Reductions are not widened yet` left every sum of a loop scalar. The sum of
/// 1003 words is a vector phi per part from `<start, 0, 0, 0>`, folded in the
/// middle block and reduced by `llvm.vector.reduce.add`, with the remainder
/// resuming from the total.
#[test]
fn a_sum_is_a_vector_phi_reduced_in_the_middle_block() {
    let text = run(REDUCTION_SUM);
    assert!(count(&text, "vec.phi") >= 1, "{text}");
    assert_eq!(count(&text, "call i32 @llvm.vector.reduce.add.v4i32"), 2, "{text}");
    // A constant trip count enters each loop for sure: no merge phi; the
    // epilogue (VF 4, to 1000) starts from the main loop's total.
    assert!(text.contains("%done = icmp eq i64 %in, 992"), "{text}");
    assert!(text.contains("%done.scalar = icmp eq i64 %in.scalar, 1000"), "{text}");
    assert!(text.contains("insertelement <4 x i32> zeroinitializer, i32 %start, i64 0"), "{text}");
}

/// A sum of 40 `i16` (bench `tile`) took VF 8, IC 2 and left the 8 iterations
/// past 32 scalar: eight loads and adds in every outer trip. The pin widens
/// that remainder too (`LEV: Maximum Trip Count for Epilogue: 8`): one more
/// `<8 x i16>` load, and no scalar one.
#[test]
fn the_remainder_of_a_vector_loop_is_widened_in_turn() {
    let text = run(EPILOGUE_SUM);
    assert_eq!(count(&text, "load <8 x i16>"), 3, "{text}");
    assert_eq!(count(&text, "load i16"), 0, "{text}");
    assert_eq!(count(&text, "call i64 @llvm.vector.reduce.add.v8i64"), 2, "{text}");
}

/// A run-time trip count under the epilogue's lanes went through the main
/// loop's own check first, then the epilogue's (a second `sub`, `icmp` and
/// branch to reach the scalar loop: recchop's `chop` ran 112 instructions
/// more than without the epilogue). The pin tests `n < epilogue lanes` first
/// (`iter.check`), and `n < main lanes` after (`vector.main.loop.iter.check`).
#[test]
fn a_short_trip_skips_both_vector_loops_in_one_check() {
    let text = run(EPILOGUE_SUM_DYNAMIC);
    let first = text.find("%iter.check = icmp ult i64 %n, 4").unwrap_or_else(|| panic!("{text}"));
    let main = text.find("icmp ult i64 %n, 16").unwrap_or_else(|| panic!("{text}"));
    assert!(first < main, "{text}");
    assert!(text.contains("br i1 %iter.check, label %scalar.ph1, label %vector.main.loop.iter.check"), "{text}");
}

/// The same loop run before and after, over trip counts under, at and over each
/// vector loop's lanes: a value the epilogue read from the main loop's
/// `scalar.ph` that its new entry does not carry changes the answer.
#[test]
fn a_loop_entered_past_the_main_loop_keeps_the_answer() {
    let source = format!(
        "{EPILOGUE_SUM_DYNAMIC}
define i64 @g(i64 %n) {{
entry:
  br label %fill
fill:
  %i = phi i64 [ 0, %entry ], [ %in, %fill ]
  %t = trunc i64 %i to i16
  %m = mul i16 %t, 37
  %v = add i16 %m, 5
  %p = getelementptr inbounds i16, ptr @t, i64 %i
  store i16 %v, ptr %p, align 2
  %in = add nuw nsw i64 %i, 1
  %fd = icmp eq i64 %in, 200
  br i1 %fd, label %run, label %fill
run:
  %r = call i64 @f(i64 %n)
  ret i64 %r
}}
"
    );
    let before = crate::testing::parsed(&source);
    let text = run(&source);
    assert!(text.contains("%iter.check"), "the remainder was not widened:\n{text}");
    let after = crate::testing::parsed(&text);
    let answer = |module: &llrm_mir::module::Module, n: u64| {
        llrm_mir::interpret::run(
            module,
            "g",
            vec![llrm_mir::interpret::Val::Int { bits: n as u128, width: 64 }],
            5_000_000,
        )
        .unwrap_or_else(|trap| panic!("n = {n}: {trap:?}\n{}", crate::testing::printed(module)))
    };
    for n in [0, 1, 3, 7, 8, 9, 15, 16, 17, 23, 24, 25, 31, 32, 33, 47, 48, 100, 199] {
        assert_eq!(answer(&after, n), answer(&before, n), "n = {n}:\n{text}");
    }
}

/// The pin leaves scroll's checksum (a sum of extended products) scalar and
/// interleaves it ("the cost-model indicates that vectorization is not
/// beneficial", interleaved count 4): a loop the pin declines is declined.
#[test]
fn the_checksum_the_pin_declines_stays_scalar() {
    let text = run(SCROLL_CHECKSUM);
    assert_eq!(count(&text, "x i64>"), 0, "{text}");
    assert_eq!(count(&text, "vector.reduce"), 0, "{text}");
}

/// A sum run by the interpreter before and after widening: a wrong lane in the
/// start, a part lost in the fold or a remainder that restarts from the start
/// changes the answer.
#[test]
fn a_widened_sum_keeps_the_answer_of_the_scalar_loop() {
    let source = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"
@s = global [2000 x i32] zeroinitializer, align 4
define i32 @f() {
entry:
  br label %fill
fill:
  %i = phi i64 [ 0, %entry ], [ %in, %fill ]
  %t = trunc i64 %i to i32
  %m = mul i32 %t, 7
  %v = add i32 %m, 3
  %p = getelementptr inbounds i32, ptr @s, i64 %i
  store i32 %v, ptr %p, align 4
  %in = add nuw nsw i64 %i, 1
  %fd = icmp eq i64 %in, 2000
  br i1 %fd, label %sum, label %fill
sum:
  br label %loop
loop:
  %j = phi i64 [ 0, %sum ], [ %jn, %loop ]
  %acc = phi i32 [ 100, %sum ], [ %next, %loop ]
  %q = getelementptr inbounds i32, ptr @s, i64 %j
  %x = load i32, ptr %q, align 4
  %next = add nsw i32 %acc, %x
  %jn = add nuw nsw i64 %j, 1
  %done = icmp eq i64 %jn, 1003
  br i1 %done, label %exit, label %loop
exit:
  %r = phi i32 [ %next, %loop ]
  ret i32 %r
}
";
    let answer = |text: &str| {
        let module = parsed(text);
        llrm_mir::interpret::run(&module, "f", Vec::new(), 2_000_000)
    };
    let before = answer(source);
    let after_text = run(source);
    assert!(after_text.contains("llvm.vector.reduce.add"), "the sum was not widened:\n{after_text}");
    assert_eq!(format!("{:?}", answer(&after_text)), format!("{before:?}"), "{after_text}");
}

const SELECT_CLAMP: &str = include_str!("../tests/lv/select_clamp.ll");
const FLOAT_CLAMP: &str = include_str!("../tests/lv/float_clamp.ll");
const FLOAT_SELECT: &str = include_str!("../tests/lv/float_select.ll");

/// `b[i] = a[i] > 100 ? 100 : a[i]` stayed scalar ("An instruction the
/// vectorizer does not widen yet": the `icmp`/`select`); the pin takes VF 4,
/// IC 2 (`opt -passes=loop-vectorize`: two `icmp sgt <4 x i32>`, two `select
/// <4 x i1>`, step 8).
#[test]
fn an_integer_compare_and_select_are_widened() {
    let text = run_compares(SELECT_CLAMP);
    assert_eq!(count(&text, "icmp sgt <4 x i32>"), 2, "{text}");
    assert_eq!(count(&text, "select <4 x i1>"), 2, "{text}");
    assert_eq!(count(&text, "store <4 x i32>"), 2, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 8"), "{text}");
}

/// `c[i] = a[i] < b[i] ? a[i] : b[i]` over `float`: the pin takes VF 4, IC 2
/// (two `fcmp olt <4 x float>`, two `select <4 x i1>`).
#[test]
fn a_float_compare_and_select_are_widened() {
    let text = run_compares(FLOAT_SELECT);
    assert_eq!(count(&text, "fcmp olt <4 x float>"), 2, "{text}");
    assert_eq!(count(&text, "select <4 x i1>"), 2, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 8"), "{text}");
}

/// jpeg_single's clamp (`fadd`, two `fcmp`, two `select`, `fptosi`, `trunc` to
/// `i8`, over 8 trips) stayed scalar ("A binary result used other than by a
/// store or a binary operation", +1.48M instructions at -O2); the pin takes VF
/// 8, IC 1 (one `fptosi <8 x float> to <8 x i32>`, one `trunc <8 x i32> to <8 x
/// i8>`, a `select <8 x i1>` of `<8 x i8>` stored whole).
#[test]
fn a_clamp_through_fptosi_and_trunc_is_widened() {
    let text = run_compares(FLOAT_CLAMP);
    assert_eq!(count(&text, "fcmp ole <8 x float>"), 1, "{text}");
    assert_eq!(count(&text, "fcmp oge <8 x float>"), 1, "{text}");
    assert_eq!(count(&text, "select <8 x i1>"), 2, "{text}");
    assert_eq!(count(&text, "fptosi <8 x float>"), 1, "{text}");
    assert_eq!(count(&text, "trunc <8 x i32>"), 1, "{text}");
    assert_eq!(count(&text, "store <8 x i8>"), 1, "{text}");
    assert_eq!(count(&text, "load float"), 0, "{text}");
}

const SELECT_INVARIANT: &str = include_str!("../tests/lv/select_invariant.ll");

/// DEVIATE LV-S1: a select by a loop-invariant condition stays scalar (the pin
/// widens it with the scalar `i1`); a splatted condition would be a different
/// recipe.
#[test]
fn a_select_by_a_loop_invariant_condition_stays_scalar() {
    let text = run_compares(SELECT_INVARIANT);
    assert_eq!(count(&text, "<4 x i32>"), 0, "{text}");
}

const INTERLEAVE_STORE: &str = include_str!("../tests/lv/interleave_store.ll");
const INTERLEAVE_SWAP: &str = include_str!("../tests/lv/interleave_swap.ll");

/// `p[2i] = x; p[2i+1] = y` over bytes stayed scalar ("An access that is not
/// consecutive"). The pin takes VF 16, IC 2: per part one `<32 x i8>` store of
/// the two splats concatenated and interleaved (`interleaved.vec`).
#[test]
fn two_stores_per_iteration_are_one_interleaved_store() {
    let text = run_interleaved(INTERLEAVE_STORE);
    assert_eq!(count(&text, "store <32 x i8>"), 2, "{text}");
    assert!(text.contains("<i32 0, i32 16, i32 1, i32 17"), "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 32"), "{text}");
}

const INTERLEAVE_MIXED_LOAD: &str = include_str!("../tests/lv/interleave_mixed_load.ll");

/// Fixture: `six_then_convert` of `m32_x87_status_word.c` as the mid-end hands
/// it to LoopVectorize (V[i][0] read as an `i32`, V[i][1] as a `float`). A pair
/// read as an `i32` and as a `float` was one group of `i32` lanes, and
/// the `float` member kept the integer vector: `fcmp ogt <4 x i32>`, which no
/// selector takes (arm64 `CannotSelect("SetCC")` on `m32_x87_status_word.c`).
/// The pin casts each member back to its own type.
#[test]
fn a_float_member_of_an_integer_group_is_cast_back_to_float() {
    let text = run_with_options(INTERLEAVE_MIXED_LOAD, true, true);
    assert!(count(&text, "wide.vec") > 0, "the premise: the pair is one interleaved load\n{text}");
    assert!(!text.contains("fcmp ogt <4 x i32>"), "{text}");
    assert!(text.contains("fcmp ogt <4 x float>"), "{text}");
}

const INTERLEAVE_MIXED_STORE: &str = include_str!("../tests/lv/interleave_mixed_store.ll");

/// The store side of the same pair: an `i32` and a `float` stored side by side
/// joined into one vector of two element types, which verification refuses.
/// The pin takes the group's type from its first member and casts the others
/// (`createBitOrPointerCast`).
#[test]
fn a_float_and_an_integer_stored_side_by_side_are_one_interleaved_store() {
    let text = run_with_options(INTERLEAVE_MIXED_STORE, true, true);
    assert!(text.contains("interleaved.vec"), "the premise: one interleaved store\n{text}");
}

const INTERLEAVE_THREE: &str = include_str!("../tests/lv/interleave_three.ll");

/// `p[3i] = x; p[3i+1] = y; p[3i+2] = z` over bytes: a group of three was left
/// scalar ("An access that is not consecutive"). The pin concatenates the three
/// splats by pairs, the odd one padded with poison to the length of the pair it
/// joins (`concatenateVectors`), and stores one `<48 x i8>` of the interleave.
#[test]
fn three_stores_per_iteration_are_one_interleaved_store() {
    let text = run_interleaved(INTERLEAVE_THREE);
    assert_eq!(count(&text, "store <48 x i8>"), 2, "{text}");
    assert!(text.contains("<64 x i8>"), "{text}");
    assert!(text.contains("<i32 0, i32 16, i32 32, i32 1, i32 17, i32 33"), "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 32"), "{text}");
}

const INTERLEAVE_STEP2: &str = include_str!("../tests/lv/interleave_step2.ll");

/// `for (o = 0; o < 4000; o += 2) { s[o] = 65 + (o & 14); s[o + 1] = 31; }`
/// (textfill's fill, 32009 instructions to the pin's 4120): the loop was left
/// scalar ("No integer induction that steps by one"). The pin takes VF 16,
/// IC 2 with `o` derived from the canonical index (`start + index * 2`): two
/// `<32 x i8>` stores of the interleaved members and `o` stepping by 64.
#[test]
fn a_loop_stepping_by_two_is_widened_with_the_step_scaled() {
    let text = run_interleaved(INTERLEAVE_STEP2);
    // Two in the main loop, one in its vector epilogue (the 16 trips left).
    assert_eq!(count(&text, "store <32 x i8>"), 3, "{text}");
    assert!(text.contains("add nuw nsw i64 %o, 64"), "{text}");
    assert!(text.contains("%ind.end") || text.contains("icmp eq i64 %next, 3968"), "{text}");
}

/// An `i8` counter from 250 to 4 by 2 meets the bound after wrapping: 5
/// iterations. The distance was divided as a `u128` (2^128 - 246) before it
/// was cut to the type, and read 133.
#[test]
fn a_wrapping_counter_with_a_step_counts_its_iterations_in_the_type() {
    use crate::loopvectorizeskeleton::iterations;
    assert_eq!(iterations(false, 2, 8, 250, 4), 5);
    assert_eq!(iterations(false, 1, 8, 250, 4), 10);
    assert_eq!(iterations(true, 1, 8, 4, 250), 10);
}

/// A pair swap `d[2i] = s[2i+1]; d[2i+1] = s[2i]` over halves: the pin takes
/// VF 8, IC 2, one `<16 x i16>` load and one store per part, the members
/// pulled out by `strided.vec` shuffles.
#[test]
fn a_pair_swap_is_an_interleaved_load_and_store() {
    let text = run_interleaved(INTERLEAVE_SWAP);
    assert_eq!(count(&text, "load <16 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "store <16 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "= shufflevector <16 x i16> %wide.vec"), 4, "{text}");
    assert_eq!(count(&text, "poison, <16 x i32> <i32 0, i32 8, i32 1, i32 9"), 2, "{text}");
    assert_eq!(count(&text, "load i16"), 0, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 16"), "{text}");
}

/// arm64 selects `ld2`..`ld4` and `st2`..`st4`: the groups are widened without
/// the unit tests' override, as the pin does.
#[test]
fn interleave_groups_are_widened_where_the_backend_selects_them() {
    let text = run(INTERLEAVE_SWAP);
    assert_eq!(count(&text, "load <16 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "load i16"), 0, "{text}");
}

const COUNT_AND_SUM: &str = include_str!("../tests/lv/count_and_sum_of_zeros.ll");

/// `n += x == 0; s += x == 0 ? i : 0` stayed scalar ("A comparison used other
/// than by the condition of a select": the count reads the compare through a
/// `zext i1`). The pin takes VF 16, IC 1 (`<16 x i64>` values take eight
/// registers each, so nothing is interleaved) and widens the count as
/// `zext <16 x i1> to <16 x i16>`.
#[test]
fn a_count_of_a_compare_beside_a_select_sum_is_widened_without_interleaving() {
    let text = run_compares(COUNT_AND_SUM);
    assert_eq!(count(&text, "= zext <16 x i1>"), 1, "{text}");
    assert_eq!(count(&text, "load <16 x i8>"), 1, "{text}");
    assert_eq!(count(&text, "select <16 x i1>"), 1, "{text}");
    assert!(text.contains("add nuw nsw i64 %i, 16"), "{text}");
}

const EARLY_EXIT_DIFFER: &str = include_str!("../tests/lv/early_exit_differ.ll");
const EARLY_EXIT_INDEX: &str = include_str!("../tests/lv/early_exit_index.ll");
const EARLY_EXIT_FIND: &str = include_str!("../tests/lv/early_exit_find.ll");
const EARLY_EXIT_OFFSET: &str = include_str!("../tests/lv/early_exit_offset.ll");

/// `differ` of memory_expansion (a byte compare that leaves at the first
/// difference) stayed a scalar loop, 1.69 M instructions against clang's 0.93
/// M: the planner skipped every loop of two blocks. The pin widens it to 16
/// lanes and leaves the vector loop where `reduce.or` of the compare says
/// (`AnyOf`).
#[test]
fn an_early_exit_byte_compare_is_widened_with_an_any_of_exit() {
    let text = run_compares(EARLY_EXIT_DIFFER);
    assert_eq!(count(&text, "load <16 x i8>"), 2, "{text}");
    assert_eq!(count(&text, "icmp ne <16 x i8>"), 1, "{text}");
    assert_eq!(count(&text, "llvm.vector.reduce.or.v16i1"), 2, "call and declaration: {text}");
    assert!(text.contains("vector.early.exit:"), "{text}");
    assert!(text.contains("vector.body:"), "{text}");
}

/// The vector loop's exit has the pin's shape: the any-of branch to
/// `vector.early.exit`, then the count branch to `middle.block`, else back.
#[test]
fn the_early_exit_vector_loop_leaves_by_the_any_of_then_the_count() {
    let text = run_compares(EARLY_EXIT_DIFFER);
    assert!(text.contains("add i64 %index, 16"), "{text}");
    assert!(text.contains("label %vector.early.exit"), "{text}");
    assert!(text.contains("label %middle.block"), "{text}");
}

/// The original loop stays as the scalar remainder, marked as vectorized (it
/// must not be widened again), entered from `scalar.ph`.
#[test]
fn the_early_exit_loop_keeps_a_marked_scalar_remainder() {
    let text = run_compares(EARLY_EXIT_INDEX);
    assert_eq!(count(&text, "load i8"), 2, "{text}");
    assert!(text.contains("scalar.ph:"), "{text}");
    assert!(text.contains("%bc.resume.val = phi i64"), "{text}");
    assert_eq!(count(&text, "llvm.loop.isvectorized"), 2, "{text}");
}

/// The index of the first difference was lost where the loop leaves early: the
/// exit phi reads `%i`, which the vector loop does not have per lane. The
/// pin's `vector.early.exit` finds the first set lane (here the `umin` of the
/// lane numbers the mask selects) and adds it to the vector iteration's index.
#[test]
fn the_early_exit_value_is_the_index_of_the_first_set_lane() {
    let text = run_compares(EARLY_EXIT_INDEX);
    assert!(text.contains("llvm.vector.reduce.umin.v16i8"), "{text}");
    assert!(text.contains("select <16 x i1>"), "{text}");
    assert!(text.contains("= add i64 %index, %"), "{text}");
}

/// The text tests cannot see a wrong first lane, a lost remainder or a bad hand
/// over to the scalar loop. The widened loop must return what the scalar one
/// does, for a difference in the vector part (0, 7, 15, 16, 17, 1199), in the
/// remainder (1200 to 1202) and none (1203 plants nothing).
#[test]
fn the_widened_early_exit_loop_finds_what_the_scalar_one_finds() {
    let scalar = crate::testing::parsed(EARLY_EXIT_FIND);
    let mut module = crate::testing::parsed(EARLY_EXIT_FIND);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(LoopVectorize {
        always: true,
        only_when_forced: false,
        compares: true,
        interleaves: false,
        very_cheap: false,
    });
    let machine = llrm_arm64::machine::Arm64Machine { platform: llrm_arm64::machine::Platform::Linux };
    manager.run_module(&mut module, std::rc::Rc::new(machine)).unwrap();
    let text = crate::testing::printed(&module);
    assert!(text.contains("vector.early.exit:"), "{text}");
    let inputs: Vec<[i128; 1]> = [0, 7, 15, 16, 17, 1199, 1200, 1201, 1202, 1203].iter().map(|&k| [k]).collect();
    let inputs: Vec<&[i128]> = inputs.iter().map(|one| &one[..]).collect();
    let (wide, narrow) = (crate::testing::results(&module, &inputs), crate::testing::results(&scalar, &inputs));
    assert_eq!(wide, narrow, "{text}");
    assert_eq!(
        wide[..9],
        [0, 7, 15, 16, 17, 1199, 1200, 1201, 1202]
            .map(|k| llrm_mir::interpret::Val::Int { bits: k as u128, width: 64 }),
        "{text}"
    );
}

/// A QB module (arm64 -Os): `trap.traps[i] = traps[i]` over a static
/// struct no code leaks the address of was widened behind a runtime overlap
/// check (+32 B: a scalar copy beside the vector one). The pin's default AA
/// pipeline includes GlobalsAA: an argument cannot alias such a global, so the
/// check is not made.
#[test]
fn a_copy_into_an_unescaped_static_needs_no_overlap_check() {
    let text = run_with_globals(
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
@trap = internal global [32 x i16] zeroinitializer, align 8\n\
define void @f(ptr %a) {\n\
entry:\n\
  br label %h\n\
h:\n\
  %i = phi i64 [ 0, %entry ], [ %i2, %h ]\n\
  %p = getelementptr i16, ptr %a, i64 %i\n\
  %q = getelementptr i16, ptr @trap, i64 %i\n\
  %v = load i16, ptr %p, align 2\n\
  store i16 %v, ptr %q, align 2\n\
  %i2 = add nuw nsw i64 %i, 1\n\
  %c = icmp eq i64 %i2, 32\n\
  br i1 %c, label %x, label %h\n\
x:\n\
  ret void\n\
}\n\
define i16 @g() {\n\
  %v = load i16, ptr getelementptr (i16, ptr @trap, i64 3), align 2\n\
  ret i16 %v\n\
}\n",
    );
    assert!(count(&text, "<8 x i16>") > 0, "{text}");
    assert_eq!(count(&text, "memcheck"), 0, "{text}");
}

/// `to[1 + i] != from[2 + i]` (memcpy_runtime's check) reads the stepped
/// induction as an index, so rotation leaves the latch a one-incoming phi
/// between the step and the induction; the planner saw no step instruction and
/// the loop stayed scalar (m64 -O3: 299,117 instructions against the pin's
/// 86,601). The pin's VPlan reads such a phi as its value.
#[test]
fn an_early_exit_loop_whose_step_comes_through_a_one_incoming_phi_is_widened() {
    let scalar = crate::testing::parsed(EARLY_EXIT_OFFSET);
    let mut module = crate::testing::parsed(EARLY_EXIT_OFFSET);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(LoopVectorize {
        always: true,
        only_when_forced: false,
        compares: true,
        interleaves: false,
        very_cheap: false,
    });
    let machine = llrm_arm64::machine::Arm64Machine { platform: llrm_arm64::machine::Platform::Linux };
    manager.run_module(&mut module, std::rc::Rc::new(machine)).unwrap();
    let text = crate::testing::printed(&module);
    assert!(text.contains("vector.early.exit:"), "the loop was not widened:\n{text}");
    let inputs: Vec<[i128; 1]> = [0, 7, 15, 16, 17, 1183, 1184, 1199, 1200].iter().map(|&k| [k]).collect();
    let inputs: Vec<&[i128]> = inputs.iter().map(|one| &one[..]).collect();
    assert_eq!(crate::testing::results(&module, &inputs), crate::testing::results(&scalar, &inputs), "{text}");
}

const IF_DIAMOND: &str = include_str!("../tests/lv/if_diamond.ll");
const IF_TRIANGLE_LOAD: &str = include_str!("../tests/lv/if_triangle_load.ll");

/// `b[i] = a[i] > 0 ? a[i] * 2 : -a[i]` (a diamond) stayed scalar: "Control
/// flow cannot be substituted for a select". The pin (`opt
/// -passes=loop-vectorize` on x86-64, VF 4 IC 2) runs both arms on every lane
/// and blends: `select <4 x i1> %pos, <4 x float> %twice, <4 x float> %neg`,
/// the compare's own mask.
#[test]
fn a_diamond_loop_runs_both_arms_and_blends_them() {
    let text = run_compares(IF_DIAMOND);
    assert_eq!(count(&text, "fmul <4 x float>"), 2, "{text}");
    assert_eq!(count(&text, "fneg <4 x float>"), 2, "{text}");
    assert_eq!(count(&text, "select <4 x i1> %"), 2, "{text}");
    assert!(!text.contains("label %up"), "{text}");
    // The blend reads the compare, not its negation.
    assert!(!text.contains("xor <4 x i1>") && !text.contains("xor i1"), "{text}");
}

/// A load on some trips only is masked in the pin and not flattened here
/// (LV-D2a): the loop is as it was, and no flattened block is left behind.
#[test]
fn a_loop_with_a_conditional_load_is_left_as_it_was() {
    let text = run_compares(IF_TRIANGLE_LOAD);
    assert_eq!(text, crate::testing::printed(&parsed(IF_TRIANGLE_LOAD)), "{text}");
}

/// Two scalar adds of the same operands were widened to two vector adds per
/// part (particle: two `trunc` of one value, which kept `add <8 x i64>` and
/// +400 instructions): the pin's `VPlanTransforms::cse` makes one, with the
/// flags both had.
#[test]
fn two_adds_of_the_same_operands_are_widened_once_with_the_common_flags() {
    let text = run(include_str!("../tests/lv/binop_twice.ll"));
    assert_eq!(count(&text, "add <8 x i16>"), 2, "{text}");
    assert_eq!(count(&text, "add nsw <8 x i16>"), 0, "{text}");
}

/// The widened-operation cse (`made_before`) takes the earlier operation to
/// dominate the later one. It holds because the arms of an if are flattened
/// into the loop's one block first (LV-D2), in source order: the product and
/// the truncate written in both arms are one each, the product keeps only the
/// flags both had, and the two phis stay selects by the compare's mask (the
/// select's operands include it, so the key tells them apart).
#[test]
fn an_operation_written_in_both_arms_is_widened_once_in_the_flattened_block() {
    let text = run_compares(include_str!("../tests/lv/cse_arms.ll"));
    assert!(!text.contains("label %up") && !text.contains("label %down"), "{text}");
    assert_eq!(count(&text, "mul <8 x i32>"), 1, "{text}");
    assert_eq!(count(&text, "mul nsw <8 x i32>"), 0, "{text}");
    assert_eq!(count(&text, "trunc <8 x i32>"), 1, "{text}");
    assert_eq!(count(&text, "select <8 x i1> %0,"), 2, "{text}");
}

const SHIFTED_ADDRESS: &str = include_str!("../tests/lv/shifted_address.ll");

/// The twiddle load of the butterfly at `j >> shift` (the chroma planes of a
/// subsampled convert are read the same way): the address's `lshr` and `zext`
/// were no address arithmetic, so the load was "an access that is not
/// consecutive". The pin scalarizes the load and replicates the address of each
/// lane (`VPReplicateRecipe`), shift and extension included.
#[test]
fn a_load_at_a_shifted_index_is_scalarized_with_its_address_replicated() {
    let text = run(SHIFTED_ADDRESS);
    // Two twiddle loads a lane, replicated address and all.
    assert_eq!(count(&text, "insertelement <4 x float>"), 8, "{text}");
    // The shift is one copy a lane, both loads read it.
    assert_eq!(count(&text, " = lshr i32 %lane.address"), 3, "{text}");
    assert_eq!(count(&text, "store <4 x float>"), 4, "{text}");
}
