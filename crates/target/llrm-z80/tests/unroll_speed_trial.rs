//! DEVIATE Z80-UNROLL-SPEED-TRIAL: at -O2 and -O3 the driver keeps the unroll
//! variant whose module is smaller in bytes. loop_fusion -O2 was 1623 B /
//! 208734 T (the loops left rolled, SDCC 901 B) and memmove_overlap -O3 1329 B
//! / 27277 T (`fill`, 32 trips, unrolled and inlined; 589 B rolled).

use llrm_transforms::trial::SpeedUnroll;
use llrm_z80::compile::{effective, module_prices, prepare, take_forms_built, take_lines_made, text_in};
use llrm_z80::driver::{
    Fingerprint, GROWN, Level, Request, UNCHANGED, mid_end_fingerprint, selections_with_alternatives,
    speed_unrolls_made, take_mid_end_runs, with_unrolled,
};

const LOOP_FUSION: &str = include_str!("data/loop_fusion_o2.ll");
const MEMMOVE: &str = include_str!("data/memmove_overlap_o3.ll");

/// loop_fusion -O2: a full unroll that the pin's threshold refuses folds the
/// loads of the next loop and deletes an array; the module made with the -O3
/// threshold is smaller by hundreds of bytes and the driver takes it.
#[test]
fn a_wider_unroll_is_taken_where_the_module_comes_out_smaller() {
    let rolled = Request::new(Level::O2);
    let chosen = effective(LOOP_FUSION, &rolled).expect("chooses");
    assert!(chosen.unroll_variant.is_some(), "the pin's unroll kept at -O2");
    let (before, after) =
        (module_prices(LOOP_FUSION, &rolled).unwrap().0, module_prices(LOOP_FUSION, &chosen).unwrap().0);
    assert!(after + 300 <= before, "{before} B kept as {after} B");
}

/// memmove_overlap -O3: the pin unrolls `fill` and the inliner copies it into
/// `main`; the variant that unrolls only what adds no bytes is 740 B smaller.
#[test]
fn an_unroll_that_only_grows_the_module_is_refused() {
    let unrolled = Request::new(Level::O3);
    let chosen = effective(MEMMOVE, &unrolled).expect("chooses");
    assert!(chosen.unroll_variant.is_some(), "the pin's unroll kept at -O3");
    let (before, after) = (module_prices(MEMMOVE, &unrolled).unwrap().0, module_prices(MEMMOVE, &chosen).unwrap().0);
    assert!(after + 500 <= before, "{before} B kept as {after} B");
}

/// The trial compiles a variant only where it can differ: a loop refused (known
/// trips) is what the wider threshold could unroll and a loop unrolled is what
/// the no-growth variant could undo. -O1, -Os and -Oz keep the pin's
/// decisions and note none.
#[test]
fn a_variant_is_compiled_only_where_a_decision_could_change() {
    selections_with_alternatives(LOOP_FUSION, &Request::new(Level::O2)).expect("selects");
    assert!(speed_unrolls_made().refused > 0, "loop_fusion -O2 refuses no unroll: {:?}", speed_unrolls_made());
    selections_with_alternatives(MEMMOVE, &Request::new(Level::O3)).expect("selects");
    assert!(speed_unrolls_made().made > 0, "memmove_overlap -O3 unrolls nothing: {:?}", speed_unrolls_made());
    for level in [Level::O1, Level::Os, Level::Oz] {
        let chosen = effective(LOOP_FUSION, &Request::new(level)).expect("chooses");
        assert!(chosen.unroll_variant.is_none(), "{level:?} chose {:?}", chosen.unroll_variant);
        selections_with_alternatives(LOOP_FUSION, &Request::new(level)).expect("selects");
        assert_eq!(speed_unrolls_made().made + speed_unrolls_made().refused, 0, "{level:?} noted decisions");
    }
}

/// A variant whose mid-end makes the module the base compile made (the -O3
/// threshold is the one -O3 has) is not selected: its compile stops at the
/// mid-end, where the whole compile of it would give the same object.
#[test]
fn a_variant_that_leaves_the_module_as_it_is_is_not_selected() {
    selections_with_alternatives(LOOP_FUSION, &Request::new(Level::O3)).expect("selects");
    let base = mid_end_fingerprint().expect("a fingerprint of a module with unroll decisions");
    let same = Request { unroll_variant: Some(SpeedUnroll::Wide(300)), ..Request::new(Level::O3) };
    let made = with_unrolled(&[base], || selections_with_alternatives(LOOP_FUSION, &same));
    assert_eq!(made.err().as_deref(), Some(UNCHANGED));
}

/// A variant that adds more than `UNROLL_TRIAL_GROWTH` instructions to the
/// module is not selected either (fcmp_all -O2: 7803 instructions, 9879 with
/// the wide unroll, 32733 B against 17239 B; the selection of it was 2/3 of a
/// trial that cost 3x the compile).
#[test]
fn a_variant_that_grows_the_module_far_is_not_selected() {
    let small = Fingerprint { hash: 0, instructions: 1 };
    let wide = Request { unroll_variant: Some(SpeedUnroll::Wide(300)), ..Request::new(Level::O2) };
    let made = with_unrolled(&[small], || selections_with_alternatives(LOOP_FUSION, &wide));
    assert_eq!(made.err().as_deref(), Some(GROWN));
}

/// The module's data text came from a second run of the whole mid-end, once for
/// pricing and again for emitting. One run of the mid-end now serves a module's
/// code and its data.
#[test]
fn a_modules_code_and_data_are_made_by_one_mid_end_run() {
    let request = Request::new(Level::O1);
    take_mid_end_runs();
    // the trials' own compiles (LSR-KEY-TRIAL runs one where a loop's solution
    // differs) come first
    let chosen = effective(LOOP_FUSION, &request).expect("chooses");
    let trials = take_mid_end_runs();
    llrm_z80::compile::text(LOOP_FUSION, "main", 0, &chosen).expect("compiles");
    llrm_z80::data::text(LOOP_FUSION, &chosen).expect("data");
    assert_eq!(take_mid_end_runs(), 0, "after {trials} runs to choose");
}

/// huffman_decode -O3 (`-fno-inline-functions`): the no-growth variant left the
/// nests to the pin's -O3 threshold and kept the unrolled `build`/`decode`
/// loops, 1085 B in the module price where the same variant at -O2 is 698 B
/// (the cell was 1035 B against SDCC's 719). The variant prices every nest, at
/// any level.
#[test]
fn the_no_growth_variant_prices_nests_at_o3() {
    let ir = include_str!("data/huffman_decode_o3.ll");
    let chosen = effective(ir, &Request::new(Level::O3)).expect("chooses");
    let bytes = module_prices(ir, &chosen).unwrap().0;
    assert!(bytes <= 750, "{bytes} B kept at -O3 (-O2: 698)");
}

/// matmul and crc -O3 (bench): with no variant that refuses an unroll that adds
/// bytes the module kept every unrolled nest, matmul 3297 B against 896 B with
/// it (SDCC 1113 B) and crc 655 B against 169 B (SDCC 247 B).
#[test]
fn an_o3_unroll_that_only_grows_the_module_is_not_kept_in_matmul_and_crc() {
    let mut over = Vec::new();
    for (name, ir, bar) in
        [("matmul", include_str!("data/matmul_o3.ll"), 1113), ("crc", include_str!("data/crc_o3.ll"), 247)]
    {
        let chosen = effective(ir, &Request::new(Level::O3)).expect("chooses");
        let bytes = module_prices(ir, &chosen).unwrap().0;
        if bytes >= bar {
            over.push(format!("{name}: {bytes} B kept at -O3 (SDCC {bar} B)"));
        }
    }
    assert!(over.is_empty(), "{over:?}");
}

const MUL_WORDS: &str = include_str!("kernels/ir/mul_words_to_long.ll");

/// mul_words_to_long -O3: the pin unrolls the 10-trip loop of calls whose table
/// loads fold (207 B; 137 B rolled, SDCC 197 B). The no-growth variant priced
/// the copies at 0 B: the analysis had folded the table's loads out of the
/// bytes it counts and the promoted-load credit took them out again (51 B
/// added, priced 0).
#[test]
fn an_unroll_whose_table_loads_are_already_folded_is_not_credited_twice() {
    let unrolled = Request::new(Level::O3);
    let chosen = effective(MUL_WORDS, &unrolled).expect("chooses");
    let (before, after) =
        (module_prices(MUL_WORDS, &unrolled).unwrap().0, module_prices(MUL_WORDS, &chosen).unwrap().0);
    assert!(after + 40 <= before, "{before} B kept as {after} B");
}

const SWITCH_TABLE: &str = include_str!("data/switch_table_in_code_o2.ll");

/// switch_table_in_code -O2: `step` (a switch of six arms) was inlined into the
/// 9-trip loop of `main` where the call's clocks repaid the growth, and stays
/// as a function: 874 B against SDCC's 787 (736 B at -O1, no inline). The
/// variant that takes neither an inline nor an unroll that grows the module is
/// smaller, and the driver takes it.
#[test]
fn an_inline_that_only_grows_the_module_is_refused() {
    let inlined = Request::new(Level::O2);
    let chosen = effective(SWITCH_TABLE, &inlined).expect("chooses");
    assert_eq!(chosen.unroll_variant, Some(SpeedUnroll::NoGrowBoth));
    let (before, after) =
        (module_prices(SWITCH_TABLE, &inlined).unwrap().0, module_prices(SWITCH_TABLE, &chosen).unwrap().0);
    assert!(after + 100 <= before, "{before} B kept as {after} B");
}

/// jpeg_fixed -O2 took 115 s: every form of every function was made for five
/// variants of the module, four of them a quarter to twice larger than the one
/// kept. Here the pin's module is the larger one (68 forms made).
#[test]
fn a_variant_that_cannot_win_is_not_searched() {
    take_forms_built();
    prepare(include_str!("data/shrink_wrapped_frame_o3.ll"), &Request::new(Level::O3)).expect("prepares");
    let forms = take_forms_built();
    assert!(forms <= 16, "{forms} forms made for the module");
}

/// The functions of the variant chosen were made a second time to be printed:
/// their key named the variant, and the printer asks with the caller's request.
#[test]
fn the_module_chosen_is_not_made_again_to_be_printed() {
    let request = Request::new(Level::O2);
    let prepared = prepare(LOOP_FUSION, &request).expect("prepares");
    take_lines_made();
    for (number, name) in prepared.names().map(str::to_owned).collect::<Vec<_>>().iter().enumerate() {
        text_in(&prepared, name, number, &request).expect("compiles");
    }
    assert_eq!(take_lines_made(), Vec::<String>::new());
}

/// jpeg_single -O3 was 6147 B against 5301 at -O2: the no-growth variants left
/// a loop in a nest of known trips to the pin's threshold, 300 at -O3, and kept
/// eight copies of the inverse cosine's product and sum.
#[test]
fn an_unroll_in_a_nest_that_only_grows_the_module_is_refused() {
    let ir = include_str!("data/cosine_nest_o3.ll");
    let bytes = |level| {
        let chosen = effective(ir, &Request::new(level)).expect("chooses");
        module_prices(ir, &chosen).expect("prices").0
    };
    let (o2, o3) = (bytes(Level::O2), bytes(Level::O3));
    assert!(o3 <= o2, "{o3} B at -O3, {o2} B at -O2");
}

/// crc -O3: its nest unrolled whole folds the call to a constant (158 B; 160
/// rolled), so the variant that leaves the nest to the pin stays.
#[test]
fn a_nest_whose_unroll_folds_away_is_kept() {
    let chosen = effective(include_str!("data/crc_o3.ll"), &Request::new(Level::O3)).expect("chooses");
    assert_eq!(chosen.unroll_variant, Some(SpeedUnroll::NoGrow));
}

const COUNTER_COMPARE: &str = include_str!("data/counter_compare_after_step_o3.ll");
const UNSWITCH_AND_UNROLL: &str = include_str!("data/unswitch_and_unroll_o3.ll");

/// The bytes of the module the driver chooses at `level`.
fn chosen_bytes(
    ir: &str,
    level: Level,
) -> u32 {
    let chosen = effective(ir, &Request::new(level)).expect("chooses");
    module_prices(ir, &chosen).expect("prices").0
}

/// The strictest variant left two growths of -O3 to the pin: two peeled
/// iterations (div_constants_short, 566 B over -O2) and, where a loop is
/// unrolled as well, an unswitch (known_loads_walks, 178 B).
#[test]
fn the_variant_that_takes_no_growth_refuses_peels_and_unswitches() {
    for (name, ir) in [("peel", COUNTER_COMPARE), ("unswitch", UNSWITCH_AND_UNROLL)] {
        let chosen = effective(ir, &Request::new(Level::O2)).expect("chooses");
        let strict = Request { level: Level::O3, unroll_variant: Some(SpeedUnroll::NoGrowAll), ..chosen.clone() };
        let (o2, o3) = (module_prices(ir, &chosen).expect("prices").0, module_prices(ir, &strict).expect("prices").0);
        assert!(o3 <= o2, "{name}: {o3} B at -O3, {o2} B at -O2");
    }
}

/// jpeg_single -O3 was 68 B over -O2: `put32`'s four trips are unrolled at
/// -O2's threshold and their shifts fold, the 12-trip loop beside it only at
/// -O3's, and a variant refuses both or neither. The module -O2 makes is
/// weighed at -O3 too.
#[test]
fn o3_is_never_larger_than_o2() {
    for (name, ir) in [
        ("thresholds", include_str!("data/word_by_bytes_o3.ll")),
        ("inlines", include_str!("data/idioms_o2.ll")),
        ("peel", COUNTER_COMPARE),
        ("unswitch", UNSWITCH_AND_UNROLL),
    ] {
        let (o2, o3) = (chosen_bytes(ir, Level::O2), chosen_bytes(ir, Level::O3));
        assert!(o3 <= o2, "{name}: {o3} B at -O3, {o2} B at -O2");
    }
}
