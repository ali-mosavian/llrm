//! `slptree` on the arm64 cost model, against the pin
//! (`opt -mtriple=aarch64 -passes=slp-vectorizer`).

use super::super::slpvectorize::SlpVectorize;
use crate::testing::parsed;

fn run(source: &str) -> String {
    let mut module = parsed(source);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager
        .run_module(
            &mut module,
            std::rc::Rc::new(llrm_arm64::machine::Arm64Machine { platform: llrm_arm64::machine::Platform::Linux }),
        )
        .unwrap();
    crate::testing::printed(&module)
}

/// Four `fmuladd`s of one scalar and four consecutive loads, plus a constant,
/// stored to four consecutive floats: the pin makes one `<4 x float>` load, a
/// splat of the scalar, one `llvm.fmuladd.v4f32`, one `fadd` and one store.
/// jpeg_single -O3's `idct` stayed scalar (8.35M instructions against
/// clang's 7.09M) for want of this tree.
#[test]
fn four_fmuladds_of_a_splat_and_consecutive_loads_become_one_vector_chain() {
    let text = run(include_str!("../tests/slp/fmuladd_splat4.ll"));
    assert!(text.contains("load <4 x float>"), "{text}");
    assert!(text.contains("@llvm.fmuladd.v4f32"), "{text}");
    assert!(text.contains("store <4 x float>"), "{text}");
    assert_eq!(text.matches("store float").count(), 0, "{text}");
    assert_eq!(text.matches("@llvm.fmuladd.f32").count(), 1, "{text}");
}

/// The `idct` row: eight `fmuladd`, `fadd`, `fcmp ugt`, `fptosi`, `trunc` and
/// `select` chains stored as eight bytes; the pin makes one `<8 x float>`
/// chain and one `store <8 x i8>`.
#[test]
fn eight_clamped_bytes_of_fmuladds_become_one_vector_store() {
    let text = run(include_str!("../tests/slp/idct_clamp_row8.ll"));
    assert!(text.contains("load <8 x float>"), "{text}");
    assert!(text.contains("@llvm.fmuladd.v8f32"), "{text}");
    assert!(text.contains("fcmp ugt <8 x float>"), "{text}");
    assert!(text.contains("select <8 x i1>"), "{text}");
    assert!(text.contains("store <8 x i8>"), "{text}");
    assert_eq!(text.matches("store i8").count(), 0, "{text}");
}

/// The coefficient loads stand in the block before the loop (LICM hoisted
/// them); the pin makes their `<8 x float>` load there and the rest in the
/// body. jpeg_single -O3's tree took only loads of its own block: eight
/// gathers at 12 each, +7 for the tree, and the idct stayed scalar.
#[test]
fn loads_in_an_earlier_block_are_one_vector_load_there() {
    let text = run(include_str!("../tests/slp/idct_clamp_row8_two_blocks.ll"));
    let (entry, body) = text.split_once("body:").expect("two blocks");
    assert!(entry.contains("load <8 x float>"), "{text}");
    assert!(body.contains("@llvm.fmuladd.v8f32"), "{text}");
    assert!(body.contains("store <8 x i8>"), "{text}");
    assert_eq!(text.matches("load float").count(), 1, "{text}");
}

/// Four `fmul`s by `1/ya, 1/ya, 1/yb, 1/yb`: the pin makes the two `fdiv`s one
/// `<2 x float>` bundle and reads it with the reuse mask `<0,0,1,1>` (cost
/// -11). The tree took the repeated `fdiv` as a gather of four inserts.
#[test]
fn a_bundle_with_a_repeated_scalar_is_made_once_and_reused_by_a_shuffle() {
    let text = run(include_str!("../tests/slp/reuse_bundle.ll"));
    assert!(text.contains("fdiv <2 x float>"), "{text}");
    assert!(text.contains("<4 x i32> <i32 0, i32 0, i32 1, i32 1>"), "{text}");
    assert!(text.contains("fmul <4 x float>"), "{text}");
    assert_eq!(text.matches("fdiv float").count(), 0, "{text}");
}

/// Four `fmul`s by `a, a, b, b` (two arguments): the pin builds the two
/// distinct scalars once and shuffles them by `<0,0,1,1>` (cost -9, gather
/// 3). The tree inserted all four lanes.
#[test]
fn a_gather_of_repeated_scalars_inserts_each_once_and_shuffles() {
    let text = run(include_str!("../tests/slp/gather_reuse.ll"));
    assert_eq!(text.matches("insertelement").count(), 2, "{text}");
    assert!(text.contains("<4 x i32> <i32 0, i32 0, i32 1, i32 1>"), "{text}");
    assert!(text.contains("store <4 x float>"), "{text}");
}

/// Four `fneg`s of consecutive loads: the pin makes `fneg <4 x float>` (cost
/// -9). `fneg` was no bundle, so the stores stayed scalar.
#[test]
fn four_fnegs_of_consecutive_loads_become_one_vector_fneg() {
    let text = run(include_str!("../tests/slp/fneg4.ll"));
    assert!(text.contains("fneg <4 x float>"), "{text}");
    assert!(text.contains("store <4 x float>"), "{text}");
    assert_eq!(text.matches("fneg float").count(), 0, "{text}");
}

/// Four `extractelement`s of lanes 0..3 of one vector, multiplied by four
/// loaded constants: the pin uses the source vector as the bundle (cost
/// -18): one `fmul <4 x float>` of it, no extract. The extracts were four
/// gathered scalars, so the tree paid four inserts of them to rebuild the
/// vector it had already.
#[test]
fn extracts_of_each_lane_of_one_vector_use_the_vector() {
    let text = run(include_str!("../tests/slp/extract4.ll"));
    assert!(text.contains("fmul <4 x float> %v, %"), "{text}");
    assert_eq!(text.matches("extractelement").count(), 0, "{text}");
    assert_eq!(text.matches("insertelement").count(), 0, "{text}");
}

/// The scalar `sext` of a tree's lane is priced with its instruction: the pin
/// (`getCastInstrCost(.., I)`, `BasicTTIImpl.h` L1298) returns 0 for one whose
/// operand is a load the target extends as it loads. We priced it 1 with no
/// instruction, so qlight's `<4 x i32>` tree (four `sext` of volatile `i16`
/// loads) came out at -1 where the pin has 0 and keeps it scalar.
#[test]
fn a_scalar_sext_of_a_load_is_free_where_the_target_extends_loads() {
    let module = parsed(
        "@g = internal global i16 1, align 2
define i32 @f(i16 %arg) {
  %l = load volatile i16, ptr @g, align 2
  %fromload = sext i16 %l to i32
  %fromarg = sext i16 %arg to i32
  %s = add i32 %fromload, %fromarg
  ret i32 %s
}
",
    );
    let function = module.functions().find(|(_, _, f)| !f.is_declaration()).map(|(_, _, f)| f).unwrap();
    let sexts: Vec<_> = function
        .walk()
        .map(|(_, inst)| inst)
        .filter(|&inst| {
            matches!(
                function.instruction(inst).opcode,
                llrm_mir::opcode::Opcode::Cast(llrm_mir::opcode::CastOp::SExt)
            )
        })
        .collect();
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap();
    let cost = |inst| {
        super::scalar_cast_cost(
            &tti,
            function,
            inst,
            llrm_mir::tti::CastKind::SExt,
            llrm_mir::tti::Ty::Int(32),
            llrm_mir::tti::Ty::Int(16),
            llrm_mir::tti::CostKind::RecipThroughput,
        )
    };
    assert_eq!(cost(sexts[0]), Some(0), "a sext of a load");
    assert!(cost(sexts[1]).is_some_and(|one| one > 0), "a sext of an argument is a movsx: {:?}", cost(sexts[1]));
}

/// A `sitofp` of a loaded `i16` needs no `movsx`, so the pin's
/// `print<cost-model>` has it one below that of an argument. We priced both
/// alike: two such lanes looked 2 dearer than they are, and -Os made a vector
/// that is bigger than its scalars.
#[test]
fn a_scalar_sitofp_of_a_load_saves_the_extension() {
    use llrm_mir::tti::{CastKind, CostKind, Ty};
    let module = parsed(
        "@g = internal global i16 1, align 2
define float @f(i16 %arg) {
  %l = load volatile i16, ptr @g, align 2
  %fromload = sitofp i16 %l to float
  %fromarg = sitofp i16 %arg to float
  %s = fadd float %fromload, %fromarg
  ret float %s
}
",
    );
    let function = module.functions().find(|(_, _, f)| !f.is_declaration()).map(|(_, _, f)| f).unwrap();
    let casts: Vec<_> = function
        .walk()
        .map(|(_, inst)| inst)
        .filter(|&inst| matches!(
            function.instruction(inst).opcode,
            llrm_mir::opcode::Opcode::Cast(_)
        ))
        .collect();
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap();
    for (kind, expected) in [(CostKind::RecipThroughput, [3, 4]), (CostKind::CodeSize, [1, 2])] {
        let costs = casts
            .iter()
            .map(|&inst| super::scalar_cast_cost(&tti, function, inst, CastKind::SIToFP, Ty::Float, Ty::Int(16), kind));
        assert_eq!(costs.collect::<Vec<_>>(), expected.map(Some), "{kind:?}: a load, an argument");
    }
}

/// Odd lanes add the two products the other way round. Both are `fmul`, so the
/// shallow score tied and kept the written order: two gathers of alternating
/// loads, and the loop-free tree stayed scalar. Only the loads below tell the
/// products apart (`getScoreAtLevelRec`).
#[test]
fn products_that_tie_one_level_deep_are_ordered_by_the_loads_below() {
    let text = run(include_str!("../tests/slp/lookahead_swapped_products.ll"));
    assert_eq!(text.matches("load <4 x float>").count(), 2, "{text}");
    assert!(text.contains("store <4 x float>"), "{text}");
    assert!(!text.contains("insertelement"), "{text}");
}

/// A shared gather standing before a shuffled gather's source was removed and
/// the source number kept: the shuffle then read another entry's vector.
#[test]
fn sharing_a_gather_renumbers_a_shuffled_gathers_source() {
    use llrm_mir::module::{Operand, ValueId};
    let int = llrm_mir::context::Context::default().types.int(32);

    let entry = |kind, lanes: [u32; 2], source| super::Entry {
        kind,
        lanes: lanes.map(|id| Operand::Value(ValueId(id))).to_vec(),
        insts: Vec::new(),
        operands: Vec::new(),
        user: None,
        lane_ty: int,
        reuse: Vec::new(),
        blocks: Vec::new(),
        insert: None,
        source,
        copyable: Vec::new(),
    };
    let mut entries = vec![
        entry(super::Kind::Load, [1, 2], None),
        entry(super::Kind::Gather, [1, 2], None),
        entry(super::Kind::Load, [3, 4], None),
        entry(super::Kind::Gather, [4, 3], Some(2)),
    ];
    super::share_gathers(&mut entries);
    assert_eq!(entries.len(), 3);
    let source = entries[2].source.expect("still a shuffle");
    assert_eq!(entries[source].lanes, entries[1].lanes, "the shuffle reads the entry that holds lanes 3 and 4");
}

/// Trimming turns a vector entry into a gather: a shuffle of it would read a
/// vector that is never made.
#[test]
fn a_shuffle_of_a_trimmed_entry_is_a_plain_gather() {
    use llrm_mir::module::{Operand, ValueId};

    let int = llrm_mir::context::Context::default().types.int(32);
    let entry = |kind, source| super::Entry {
        kind,
        lanes: vec![Operand::Value(ValueId(1)), Operand::Value(ValueId(2))],
        insts: Vec::new(),
        operands: Vec::new(),
        user: None,
        lane_ty: int,
        reuse: Vec::new(),
        blocks: Vec::new(),
        insert: None,
        source,
        copyable: Vec::new(),
    };
    let mut entries = vec![entry(super::Kind::Gather, None), entry(super::Kind::Gather, Some(0))];
    super::compact(&mut entries, &[true, true], &[0, 1]);
    assert_eq!(entries[1].source, None);
}

/// A load read by a product and by the sum over it: trimming the product took
/// the load too, and the sum then read the entry that got its number.
#[test]
fn an_entry_a_kept_one_reads_outlives_the_one_it_was_made_for() {
    use llrm_mir::module::{Operand, ValueId};

    let int = llrm_mir::context::Context::default().types.int(64);
    let entry = |kind, id: u32, operands: &[usize], user| super::Entry {
        kind,
        lanes: vec![Operand::Value(ValueId(id)), Operand::Value(ValueId(id + 1))],
        insts: Vec::new(),
        operands: operands.to_vec(),
        user,
        lane_ty: int,
        reuse: Vec::new(),
        blocks: Vec::new(),
        insert: None,
        source: None,
        copyable: Vec::new(),
    };
    let binary = super::Kind::Binary;
    let entries = [
        entry(super::Kind::Store, 0, &[1], None),
        entry(binary(llrm_mir::opcode::BinaryOp::Add), 2, &[2, 3], Some(0)),
        entry(binary(llrm_mir::opcode::BinaryOp::Mul), 4, &[3, 4], Some(1)),
        entry(super::Kind::Load, 6, &[], Some(2)),
        entry(super::Kind::Gather, 8, &[], Some(2)),
    ];
    assert_eq!(super::subtrees(&entries)[2], [3, 4]);
    let deleted = [false, false, false, true, true];
    let gather_of = [None, None, Some(3), None, None];
    assert_eq!(super::still_read(&entries, &deleted, &gather_of), [3]);
}

/// Every block of a function rebuilt the whole function's instruction
/// positions and pure-call set for its first window (blocks x instructions:
/// 7.9 M instruction visits over 608 builds on a QB module, 40% of SLP's
/// instructions). They are made once for each state of the function.
#[test]
fn function_wide_facts_are_made_once_per_state_of_the_function_not_per_block() {
    let mut module = parsed(
        "define i32 @f(i32 %a) {\nentry:\n  %x = add i32 %a, 1\n  br label %b1\nb1:\n  %dead = add i32 %x, 9\n  %y = add i32 %x, 2\n  br label %b2\nb2:\n  %z = add i32 %y, 3\n  ret i32 %z\n}\n",
    );
    let function = crate::testing::f(&mut module);
    let count = |function: &llrm_mir::module::Function| {
        function.layout().iter().map(|block| function.iter_block(*block).count()).sum::<usize>()
    };
    let (before, instructions) = (super::standing_builds(), count(function));
    for _ in 0..3 {
        let facts = super::standing(function, 0, || super::positions(function));
        assert_eq!(facts.len(), instructions);
    }
    assert_eq!(super::standing_builds() - before, 1, "one build for three blocks asking");
    let dead = function.iter_block(function.layout()[1]).next().expect("%dead");
    function.erase(dead).expect("nothing reads %dead");
    let facts = super::standing(function, 0, || super::positions(function));
    assert_eq!(facts.len(), instructions - 1, "the facts follow the function");
    assert_eq!(super::standing_builds() - before, 2, "an edit makes them again, once");
    super::standing(function, 1, || super::positions(function));
    assert_eq!(super::standing_builds() - before, 3, "a name declared since makes them again");
}

/// `groups` stores of four consecutive floats that do not pay (four unrelated
/// arguments), then `trees` of the `fmuladd` shape that does.
fn failing_groups_then_trees(
    groups: usize,
    trees: usize,
) -> String {
    let mut text = String::from("declare float @llvm.fmuladd.f32(float, float, float)\n");
    text += "define void @f(ptr %in, ptr %coef, ptr %out, ptr noalias %junk, float %x0, float %x1, float %x2, float %x3) {\n";
    for group in 0..groups {
        for lane in 0..4 {
            text +=
                &format!("  %j{group}_{lane} = getelementptr inbounds float, ptr %junk, i64 {}\n", group * 4 + lane);
            text += &format!("  store float %x{lane}, ptr %j{group}_{lane}, align 4\n");
        }
    }
    for tree in 0..trees {
        text += &format!("  %a{tree} = load float, ptr %in, align 4\n");
        for lane in 0..4 {
            text += &format!("  %cp{tree}_{lane} = getelementptr inbounds float, ptr %coef, i64 {}\n", tree * 4 + lane);
            text += &format!("  %c{tree}_{lane} = load float, ptr %cp{tree}_{lane}, align 4\n");
            text += &format!(
                "  %m{tree}_{lane} = call float @llvm.fmuladd.f32(float %a{tree}, float %c{tree}_{lane}, float 1.0)\n"
            );
            text += &format!("  %f{tree}_{lane} = fadd float %m{tree}_{lane}, 1.285000e+02\n");
        }
        for lane in 0..4 {
            text += &format!("  %op{tree}_{lane} = getelementptr inbounds float, ptr %out, i64 {}\n", tree * 4 + lane);
            text += &format!("  store float %f{tree}_{lane}, ptr %op{tree}_{lane}, align 4\n");
        }
    }
    text + "  ret void\n}\n"
}

/// After each tree the scan began again at the first window, so the windows
/// that did not pay were tried again for every tree (trees x windows: 26 trees
/// made 3,500 tries of 308 windows on a QB module, 83% of SLP's store pass).
/// The scan resumes where the tree was found, then once more from the start.
#[test]
fn a_window_that_does_not_pay_is_tried_once_per_scan_not_once_per_tree() {
    let (groups, trees) = (6, 5);
    let before = crate::slpvectorize::tries();
    let text = run(&failing_groups_then_trees(groups, trees));
    assert_eq!(text.matches("store <4 x float>").count(), trees, "{text}");
    let tries = crate::slpvectorize::tries() - before;
    let one_scan = {
        let before = crate::slpvectorize::tries();
        run(&failing_groups_then_trees(groups, 0));
        crate::slpvectorize::tries() - before
    };
    assert!(one_scan > 0, "the failing groups are tried");
    assert!(
        tries <= 2 * one_scan + 3 * trees,
        "{tries} tries for {trees} trees; one scan of the failing groups is {one_scan}"
    );
}

/// A chain of `n` unrelated adds whose tree does not pay.
fn failing_chain(n: usize) -> String {
    let params: Vec<String> = (0..n).map(|i| format!("i32 %a{i}")).collect();
    let mut text = format!("define i32 @f({}) {{\n", params.join(", "));
    text += "  %s1 = add i32 %a0, %a1\n";
    for i in 2..n {
        text += &format!("  %s{i} = add i32 %s{}, %a{i}\n", i - 1);
    }
    text + &format!("  ret i32 %s{}\n}}\n", n - 1)
}

/// Every link of a reduction chain whose tree did not pay was tried again as a
/// root of its own shorter chain (the pin's `AnalyzedReductionsRoots` skips
/// them): a chain of 60 adds built trees for ~590-value sub-chains one by one,
/// 460,000 windows in 100 s of `llc -O3` on `vector_divide_lanes_run.c`. One
/// chain has at most `n` windows per width and fewer than `n` widths.
#[test]
fn the_links_of_a_chain_that_did_not_pay_are_not_tried_as_roots() {
    let n = 60;
    let before = crate::slpreduction::tries();
    run(&failing_chain(n));
    let tries = crate::slpreduction::tries() - before;
    assert!(tries > 0, "the chain is tried");
    assert!(tries <= n * n, "{tries} windows for one chain of {n} values");
}
