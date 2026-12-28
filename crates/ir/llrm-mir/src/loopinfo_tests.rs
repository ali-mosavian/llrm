use crate::domtree::DomTree;
use crate::loopinfo::{LoopInfo, print_loops};
use crate::module::{BlockId, Function, Module};
use crate::parse;

fn load(file: &str) -> Module {
    let path = format!("{}/tests/loops/{file}", env!("CARGO_MANIFEST_DIR"));
    parse::module(&std::fs::read_to_string(&path).expect("fixture")).unwrap_or_else(|error| panic!("{error}"))
}

fn block(
    function: &Function,
    name: &str,
) -> BlockId {
    *function.layout().iter().find(|&&one| function.block(one).name.as_deref() == Some(name)).expect("block")
}

fn names(
    function: &Function,
    mut blocks: Vec<BlockId>,
) -> Vec<String> {
    blocks.sort();
    blocks.iter().map(|&one| function.block(one).name.clone().expect("named")).collect()
}

/// `opt -passes='print<loops>'` (pinned LLVM 24.0.0git) wrote the `.expected`
/// files. Before the translation the forest found the same blocks but not
/// LLVM's block order, the reduction of an irreducible cycle to its natural
/// loop, or the `<latch>` and `<exiting>` marks.
#[test]
fn test_print_loops_equals_the_pinned_opt_on_irreducible_and_odd_shapes() {
    for file in ["irreducible", "shapes"] {
        let want = std::fs::read_to_string(format!("{}/tests/loops/{file}.expected", env!("CARGO_MANIFEST_DIR")))
            .expect("expected");
        // Premise: the oracle's text holds a loop (the irreducible cycle's
        // outer loop; a nest in `shapes`); an empty tree would equal
        // anything empty.
        assert!(want.contains("Loop at depth 1"), "{file}");
        assert!(file != "shapes" || want.contains("    Loop at depth 2"), "{file}");
        assert_eq!(print_loops(&load(&format!("{file}.ll"))), want, "{file}");
    }
}

/// A branch naming one block twice is two edges: `getExitBlocks` repeats it,
/// `getExitBlock` is then null, `getUniqueExitBlock` is the block.
#[test]
fn test_exit_blocks_keep_repeats_and_unique_exit_does_not() {
    let module = load("shapes.ll");
    let (_, _, function) =
        module.functions().find(|(_, global, _)| global.name.as_deref() == Some("switch_exits")).unwrap();
    let info = LoopInfo::analyze(function, || DomTree::of(function));
    let one = info.get_loop_for(block(function, "h")).expect("loop");
    let exit = block(function, "exit");
    assert_eq!(one.get_exit_blocks(function), vec![exit, exit]);
    assert_eq!(one.get_exit_block(function), None);
    assert_eq!(one.get_unique_exit_block(function), Some(exit));
    assert_eq!(one.get_unique_exit_blocks(function), vec![exit]);
    assert!(one.has_dedicated_exits(function));
    assert_eq!(one.get_exiting_blocks(function), vec![block(function, "h")]);
}

#[test]
fn test_latch_predecessor_and_preheader() {
    let module = load("shapes.ll");
    let find = |name: &str| module.functions().find(|(_, global, _)| global.name.as_deref() == Some(name)).unwrap().2;
    let function = find("two_latches");
    let info = LoopInfo::analyze(function, || DomTree::of(function));
    let one = info.get_loop_for(block(function, "h")).expect("loop");
    assert_eq!(one.get_loop_latch(function), None, "two latches");
    assert_eq!(names(function, one.get_loop_latches(function)), ["a", "b"]);
    assert_eq!(one.get_num_back_edges(function), 2);
    assert_eq!(one.get_loop_predecessor(function), Some(block(function, "entry")));
    assert_eq!(one.get_loop_preheader(function), Some(block(function, "entry")));

    let function = find("self");
    let info = LoopInfo::analyze(function, || DomTree::of(function));
    let one = info.get_loop_for(block(function, "l")).expect("loop");
    assert_eq!(one.get_loop_latch(function), Some(block(function, "l")));
    assert_eq!(info.get_unique_latch_exit_block(function, one), Some(block(function, "exit")));
}

#[test]
fn test_nesting_preorder_depth_and_common_loop() {
    let module = load("shapes.ll");
    let (_, _, function) = module.functions().find(|(_, global, _)| global.name.as_deref() == Some("nest")).unwrap();
    let info = LoopInfo::analyze(function, || DomTree::of(function));
    let headers: Vec<_> =
        info.get_loops_in_preorder().iter().map(|one| function.block(one.get_header()).name.clone().unwrap()).collect();
    assert_eq!(headers, ["o", "i", "j", "k"], "program order, outer first");
    let top: Vec<_> =
        info.top_level_loops().map(|one| function.block(one.get_header()).name.clone().unwrap()).collect();
    assert_eq!(top, ["j", "o"], "top-level loops are in reverse program order");
    assert_eq!(info.get_loop_depth(block(function, "i")), 2);
    assert_eq!(info.get_loop_depth(block(function, "exit")), 0);
    assert!(info.is_loop_header(block(function, "k")));
    assert!(!info.is_loop_header(block(function, "ol")));
    let (i, k) = (info.get_loop_for(block(function, "i")), info.get_loop_for(block(function, "k")));
    assert_eq!(info.get_smallest_common_loop(i, k), None);
    assert_eq!(
        info.get_smallest_common_loop(i, info.get_loop_for(block(function, "ol"))),
        info.get_loop_for(block(function, "o"))
    );
}

/// 479131558 kept dominance and loops per CFG shape so a pass that leaves the
/// CFG alone finds them. The same is asked of `LoopInfo` through the manager:
/// three asks, and an invalidation that preserves everything, are one analysis,
/// and a CFG edit finds them again. A `LoopInfo` found afresh each time would
/// count one per ask.
#[test]
fn test_loops_are_found_once_while_the_cfg_is_kept() {
    use std::rc::Rc;

    use crate::counts::{Event, get};
    use crate::passes::{Analyses, Loops, Outer, PreservedAnalyses};
    let module = load("shapes.ll");
    let mut function = module
        .functions()
        .find(|(_, global, _)| global.name.as_deref() == Some("nest"))
        .map(|(_, _, function)| function.clone())
        .unwrap();
    let function = &mut function;
    let layout = crate::datalayout::DataLayout::default();
    let mut analyses = Analyses::new(Rc::new(Outer::of(&module, None)));
    let before = get(Event::Forests);
    for _ in 0..3 {
        analyses.get::<Loops>(&module.context, &layout, function);
    }
    analyses.invalidate(function, &PreservedAnalyses::all());
    analyses.get::<Loops>(&module.context, &layout, function);
    assert_eq!(get(Event::Forests) - before, 1, "premise and keep: found once");
    // The inner loop `i` no longer loops: its branch goes to `ol` twice.
    let branch = function.terminator(block(function, "i")).unwrap();
    let target = function.instruction(branch).operands[2];
    function.set_operand(branch, 1, target);
    analyses.invalidate(function, &PreservedAnalyses::none());
    let found = analyses.get::<Loops>(&module.context, &layout, function);
    assert_eq!(get(Event::Forests) - before, 2, "control: the CFG changed, found again");
    assert!(!found.is_loop_header(block(function, "i")));
}

/// `Loop::isLoopInvariant(const Value *)`: an argument, a constant and an
/// instruction before the loop are invariant; the loop's own are not.
#[test]
fn test_loop_invariance_of_a_value_is_where_its_instruction_is() {
    let module = parse::module(
        "define i32 @f(i32 %n) {
entry:
  %pre = add i32 %n, 1
  br label %h

h:
  %i = phi i32 [ 0, %entry ], [ %i2, %h ]
  %i2 = add i32 %i, %pre
  %c = icmp slt i32 %i2, %n
  br i1 %c, label %h, label %exit

exit:
  ret i32 %i2
}
",
    )
    .expect("a module");
    let function = module.functions().next().expect("a function").2;
    let info = LoopInfo::analyze(function, || DomTree::of(function));
    let one = info.get_loop_for(block(function, "h")).expect("loop");
    let results: Vec<_> = function.walk().filter_map(|(_, inst)| function.instruction(inst).result).collect();
    let [pre, i, i2, c] = results[..] else { panic!("four results") };
    use crate::module::Operand::Value;
    assert!(one.is_loop_invariant(function, Value(function.parameters()[0])), "an argument");
    assert!(one.is_loop_invariant(function, Value(pre)), "defined before the loop");
    assert!(!one.is_loop_invariant(function, Value(i)), "a phi of the loop");
    assert!(!one.is_loop_invariant(function, Value(i2)));
    assert!(!one.is_loop_invariant(function, Value(c)));
}

/// Splices a new block `new` between `from` and its successor `to`: `from`'s
/// edge to `to` goes to `new`, which jumps to `to`.
fn splice_block(
    module: &mut Module,
    function: &str,
    from: &str,
    to: &str,
    new: &str,
) -> BlockId {
    use crate::module::Operand;
    use crate::opcode::{Flags, Opcode};
    let (_, f) = module.function_mut(function).expect("function");
    let (from, to) = (block(f, from), block(f, to));
    let created = f.create_block(Some(new));
    f.insert_block_before(created, to).expect("a new block");
    let void = f.instruction(f.terminator(from).expect("terminated")).ty;
    let jump = f.create_instruction(Opcode::Br, void, vec![Operand::Block(to)], Flags::default(), None);
    f.insert(jump, crate::edit::Position::End(created)).expect("placed");
    let term = f.terminator(from).expect("terminated");
    let operands = f
        .instruction(term)
        .operands
        .iter()
        .map(|&one| if one == Operand::Block(to) { Operand::Block(created) } else { one })
        .collect();
    f.set_operands(term, operands);
    created
}

/// A block added to a loop by `add_basic_block_to_loop` is in it and in every
/// loop around it, and the loops equal those of an analysis made afresh. The
/// loops after it in the block layout move, so their blocks must stay theirs.
/// The first version of the pass rebuilt the whole `LoopInfo` instead.
#[test]
fn test_a_block_added_to_a_loop_is_in_it_and_in_every_loop_around_it() {
    for (from, to, new, owner) in [("i", "i", "n_inner", "i"), ("ol", "o", "n_outer", "o"), ("jl", "j", "n_back", "j")]
    {
        let mut module = load("shapes.ll");
        let mut info = {
            let (_, _, function) =
                module.functions().find(|(_, global, _)| global.name.as_deref() == Some("nest")).unwrap();
            LoopInfo::analyze(function, || DomTree::of(function))
        };
        let created = splice_block(&mut module, "nest", from, to, new);
        let (_, _, function) =
            module.functions().find(|(_, global, _)| global.name.as_deref() == Some("nest")).unwrap();
        let fresh = LoopInfo::analyze(function, || DomTree::of(function));
        assert!(fresh.get_loop_for(created).is_some(), "premise: {new} is in a loop");
        let owner_loop = info.get_loop_for(block(function, owner)).expect("the owner is in a loop").id();
        info.add_basic_block_to_loop(owner_loop, created);
        let label = |one: BlockId| function.block(one).name.clone().unwrap_or_default();
        assert!(
            info.equivalent(&fresh, function),
            "{new}:\n{}fresh:\n{}",
            info.print(function, "nest", &label),
            fresh.print(function, "nest", &label)
        );
        assert_eq!(
            info.get_loop_for(created).map(|one| one.get_header()),
            fresh.get_loop_for(created).map(|one| one.get_header()),
            "{new}"
        );
    }
}

fn only_loop<R>(
    text: &str,
    f: impl FnOnce(&crate::context::Context, &Function, crate::loopinfo::Loop<'_>) -> R,
) -> R {
    let module = parse::module(text).unwrap_or_else(|error| panic!("{error}\n{text}"));
    let function = module
        .functions()
        .find(|(_, _, function)| !function.is_declaration())
        .map(|(_, _, function)| function)
        .expect("a body");
    let info = LoopInfo::analyze(function, || DomTree::of(function));
    let one = info.top_level_loops().next().expect("a loop");
    f(&module.context, function, one)
}

const COUNTED: &str = "define i32 @f(i32 %n) {\nb0:\n  br label %h\nh:\n  %i = phi i32 [ 0, %b0 ], [ %j, %h ]\n  %j = add i32 %i, 1\n  %c = icmp ult i32 %j, %n\n  br i1 %c, label %h, label %x\nx:\n  ret i32 %j\n}\n";

/// `Loop::getCanonicalInductionVariable`: the phi from 0 by 1 is found, the
/// compare at the latch is its `icmp`, and an induction that steps by 2 is not
/// canonical.
#[test]
fn a_loop_from_zero_by_one_has_a_canonical_induction_variable() {
    only_loop(COUNTED, |context, function, one| {
        let phi = one.get_canonical_induction_variable(context, function).expect("%i");
        assert_eq!(function.instruction(phi).opcode, crate::opcode::Opcode::Phi);
        let cmp = one.get_latch_cmp_inst(function).expect("%c");
        assert!(matches!(function.instruction(cmp).opcode, crate::opcode::Opcode::ICmp(_)));
        assert!(one.get_incoming_and_back_edge(function).is_some());
    });
    let by_two = COUNTED.replace("%j = add i32 %i, 1", "%j = add i32 %i, 2");
    only_loop(&by_two, |context, function, one| {
        assert!(one.get_canonical_induction_variable(context, function).is_none());
    });
    let from_one = COUNTED.replace("[ 0, %b0 ]", "[ 1, %b0 ]");
    only_loop(&from_one, |context, function, one| {
        assert!(one.get_canonical_induction_variable(context, function).is_none());
    });
}

/// A latch that ends in a `ret`-less unconditional branch has no compare.
#[test]
fn a_latch_that_branches_unconditionally_has_no_latch_cmp() {
    let text = "define void @f(i1 %c) {\nb0:\n  br label %h\nh:\n  br i1 %c, label %l, label %x\nl:\n  br label %h\nx:\n  ret void\n}\n";
    only_loop(text, |_, function, one| assert!(one.get_latch_cmp_inst(function).is_none()));
}

/// `children` found the terminator again for every edge (`get_exiting_blocks`
/// cost 4.6x the pin's on d_faces): a switch of four edges took five lookups.
/// It takes one, and gives the edges of `child` with repeats in operand order.
#[test]
fn test_children_find_the_terminator_once_and_are_the_edges_of_child() {
    use crate::loopinfo::LoopGraph;
    use crate::module::TERMINATOR_LOOKUPS;

    let mut module = parse::module(
        "define i32 @f(i32 %x) {\nentry:\n  switch i32 %x, label %b [ i32 0, label %a i32 1, label %b i32 2, label %a ]\na:\n  br label %b\nb:\n  ret i32 0\n}\n",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let f = module.function_mut("f").expect("@f").1;
    for &block in f.layout() {
        let mut cursor = 0;
        let mut by_child = Vec::new();
        while let Some(next) = f.child(block, &mut cursor) {
            by_child.push(next);
        }
        assert_eq!(f.children(block).collect::<Vec<_>>(), by_child);
    }
    let entry = f.layout()[0];
    let before = TERMINATOR_LOOKUPS.with(std::cell::Cell::get);
    assert_eq!(f.children(entry).count(), 4, "default and three cases, repeats kept");
    assert_eq!(TERMINATOR_LOOKUPS.with(std::cell::Cell::get) - before, 1, "one lookup for four edges");
}

/// Swapping a branch's arms (what InstCombine does to invert a condition)
/// leaves the CFG as it was but walks it in another order, so the loop's blocks
/// are listed in another order. `LLRM_CHECK_PRESERVED` called the held
/// `LoopInfo` of 57 runs stale after InstCombine for it (x_collatz -O2); LLVM's
/// `verify` compares the sets.
#[test]
fn test_loopinfo_after_a_branch_swaps_its_arms_equals_the_fresh_one() {
    let mut module = parse::module(
        "define void @f(i16 %n, i1 %c) {
entry:
  br label %h

h:
  %i = phi i16 [ 0, %entry ], [ %j, %m ]
  br i1 %c, label %a, label %b

a:
  br label %m

b:
  br label %m

m:
  %j = add i16 %i, 1
  %t = icmp ult i16 %j, %n
  br i1 %t, label %h, label %exit

exit:
  ret void
}
",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let (_, function) = module.function_mut("f").expect("@f");
    let held = LoopInfo::analyze(&*function, || DomTree::of(function));
    let (a, b, h) = (block(function, "a"), block(function, "b"), block(function, "h"));
    let branch = function.terminator(h).expect("a branch");
    function.set_operand(branch, 1, crate::module::Operand::Block(b));
    function.set_operand(branch, 2, crate::module::Operand::Block(a));
    let fresh = LoopInfo::analyze(&*function, || DomTree::of(function));
    assert_eq!(held, fresh);
}

/// The same swap numbers two sibling loops in the other order: `shellsort` and
/// `fpbench` -O2 were reported stale after InstCombine for it.
#[test]
fn test_loopinfo_after_a_branch_swaps_two_loops_equals_the_fresh_one() {
    let mut module = parse::module(
        "define void @f(i1 %c, i1 %d) {
entry:
  br i1 %c, label %x, label %y

x:
  br i1 %d, label %x, label %end

y:
  br i1 %d, label %y, label %end

end:
  ret void
}
",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let (_, function) = module.function_mut("f").expect("@f");
    let held = LoopInfo::analyze(&*function, || DomTree::of(function));
    let (x, y, entry) = (block(function, "x"), block(function, "y"), block(function, "entry"));
    let branch = function.terminator(entry).expect("a branch");
    function.set_operand(branch, 1, crate::module::Operand::Block(y));
    function.set_operand(branch, 2, crate::module::Operand::Block(x));
    let fresh = LoopInfo::analyze(&*function, || DomTree::of(function));
    assert_eq!(held, fresh);
}

/// A loop pass manager visits sibling loops in program order, inner loops
/// before their parent (`opt -passes='loop(indvars)' -debug-pass-manager` on
/// four sequential loops: h0, h1, h2, h3). The indvars passes visited the
/// last loop first, so its guards named every loop before it and the trip
/// counts recursed through all of them: 1666 nested queries overflowed the
/// stack at 2400 loops on a bound shared by all.
#[test]
fn test_loops_are_visited_in_program_order_inner_first() {
    let mut text = String::from("define i32 @g(i32 %n) {\nentry:\n  br label %h0\n");
    for i in 0..4 {
        let (from, next) = (
            if i == 0 { "entry".to_string() } else { format!("m{}", i - 1) },
            if i == 3 { "x".to_string() } else { format!("h{}", i + 1) },
        );
        text += &format!(
            "h{i}:\n  %i{i} = phi i32 [ 0, %{from} ], [ %j{i}, %h{i} ]\n  %j{i} = add nsw i32 %i{i}, 1\n  %c{i} = icmp slt i32 %j{i}, %n\n  br i1 %c{i}, label %h{i}, label %m{i}\nm{i}:\n  br label %{next}\n"
        );
    }
    text += "x:\n  ret i32 0\n}\n";
    let module = parse::module(&text).unwrap_or_else(|error| panic!("{error}"));
    let (_, _, function) = module.functions().next().unwrap();
    let tree = DomTree::of(function);
    let info = LoopInfo::analyze(function, || &tree);
    let order: Vec<_> = info
        .get_loops_in_visit_order()
        .iter()
        .map(|one| function.block(one.get_header()).name.clone().expect("named"))
        .collect();
    assert_eq!(order, ["h0", "h1", "h2", "h3"]);
}

/// Before: no check kept the loop passes from cloning a loop an `indirectbr`
/// ends a block of, whose copy's edges would go by the original's address
/// (`Loop::isSafeToClone`).
#[test]
fn test_a_loop_with_an_indirectbr_is_not_safe_to_clone() {
    let module = parse::module(
        "@t = internal constant [1 x ptr] [ptr blockaddress(@f, %h)]

define void @f(ptr %p, i1 %c) {
entry:
  br label %h

h:
  br i1 %c, label %l, label %x

l:
  indirectbr ptr %p, [label %h]

x:
  ret void
}
",
    )
    .expect("parses");
    let (_, _, function) = module.functions().find(|(_, global, _)| global.name.as_deref() == Some("f")).expect("@f");
    let info = LoopInfo::analyze(function, || DomTree::of(function));
    let one = info.get_loop_for(block(function, "h")).expect("a loop");
    assert!(!one.is_safe_to_clone(function));
    let plain = parse::module(
        "define void @f(i1 %c) {\nentry:\n  br label %h\n\nh:\n  br i1 %c, label %h, label %x\n\nx:\n  ret void\n}\n",
    )
    .expect("parses");
    let (_, _, function) = plain.functions().find(|(_, global, _)| global.name.as_deref() == Some("f")).expect("@f");
    let info = LoopInfo::analyze(function, || DomTree::of(function));
    assert!(info.get_loop_for(block(function, "h")).expect("a loop").is_safe_to_clone(function));
}

/// exec.c -O2: m blocks outside a depth-d loop nest jumped into its innermost
/// body, and each edge walked the d finished headers again: 242 M instructions
/// in `analyze` for one function. The chain is followed once.
#[test]
fn test_edges_into_a_finished_block_follow_its_header_chain_once() {
    let steps = |m: i64| {
        let d = 20i64;
        let inner = d + 1;
        // 0 -> {1, x1..xm}, the nest found first; k -> {k+1, k-1} nest the
        // loops; xk -> inner.
        let mut succs: Vec<(i64, Vec<i64>)> = (0..m + d + 3).map(|at| (at, Vec::new())).collect();
        succs[0].1 = [1].into_iter().chain((1..=m).map(|k| inner + k)).collect();
        for k in 1..=d {
            succs[k as usize].1 = vec![k + 1, (k - 1).max(1)];
        }
        succs[inner as usize].1 = vec![d];
        for k in 1..=m {
            succs[(inner + k) as usize].1 = vec![inner];
        }
        let nodes: Vec<(i64, &[i64])> = succs.iter().map(|(at, to)| (*at, to.as_slice())).collect();
        crate::loopinfo::CHAIN_STEPS.with(|one| one.set(0));
        crate::forest::forest(&nodes, Some(0), &|_| true, &|_, _| false);
        crate::loopinfo::CHAIN_STEPS.with(std::cell::Cell::get)
    };
    let (few, many) = (steps(10), steps(100));
    assert!(many <= few + 100, "10 edges followed the chain {few} times, 100 edges {many}");
}

/// A loop taken out of the nest leaves the others as an analysis of the
/// function without it finds them, in the same order.
#[test]
fn a_loop_erased_leaves_the_others_as_they_were() {
    let text = |middle: &str| {
        format!(
            "define void @f(i1 %c) {{
entry:
  br label %a

a:
  br i1 %c, label %a, label %m

m:
  br label %n

n:
  br i1 %c, label %{middle}, label %b

b:
  br label %d

d:
  br i1 %c, label %d, label %e

e:
  br i1 %c, label %b, label %x

x:
  ret void
}}
"
        )
    };
    let (with, without) = (parse::module(&text("m")).expect("parses"), parse::module(&text("b")).expect("parses"));
    let of = |module: &Module| {
        let function = module.functions().next().expect("@f").2;
        LoopInfo::analyze(function, || DomTree::of(function))
    };
    let function = without.functions().next().expect("@f").2;
    let (mut kept, fresh) = (of(&with), of(&without));
    kept.erase(kept.get_loop_for(block(function, "n")).expect("a loop").id());
    assert!(kept.equivalent(&fresh, function));
    let headers = |info: &LoopInfo| {
        info.get_loops_in_visit_order()
            .iter()
            .map(|one| function.block(one.get_header()).name.clone().expect("named").to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(headers(&kept), headers(&fresh));
    assert_eq!(headers(&kept), ["a", "d", "b"]);
}

/// The updates a rotation makes leave what an analysis of the edited function
/// finds: the inner loop's header moves from `h` to `b`, and `pre` is split off
/// the edge that enters it. What was known of the loops' forms is asked again.
#[test]
fn a_moved_header_and_split_edges_leave_the_loops_an_analysis_finds() {
    let mut module = parse::module(
        "define void @f(i1 %c) {
entry:
  br label %o

o:
  br i1 %c, label %h, label %x

h:
  br i1 %c, label %b, label %ol

b:
  br label %h

ol:
  br label %o

x:
  ret void

pre:
  br label %b
}
",
    )
    .expect("parses");
    let of = |module: &Module| {
        let function = module.functions().next().expect("@f").2;
        LoopInfo::analyze(function, || DomTree::of(function))
    };
    let mut kept = of(&module);
    let before = module.functions().next().expect("@f").2.clone();
    let at = |name: &str| block(&before, name);
    for one in kept.get_loops_in_preorder() {
        one.is_loop_simplify_form(&before);
    }
    let inner = kept.get_loop_for(at("h")).expect("a loop").id();
    kept.move_to_header(inner, at("b"));
    kept.add_split_block(at("pre"), at("o"), at("b"));
    let (_, edited) = module.function_mut("f").expect("@f");
    let term = edited.terminator(at("o")).expect("terminated");
    edited.set_operand(term, 1, crate::module::Operand::Block(at("pre")));
    let fresh = of(&module);
    let function = module.functions().next().expect("@f").2;
    assert!(kept.equivalent(&fresh, function));
    let forms = |info: &LoopInfo| -> Vec<_> {
        info.get_loops_in_preorder().iter().map(|one| one.is_loop_simplify_form(function)).collect()
    };
    assert_eq!(forms(&kept), forms(&fresh));
    // An edge out of the outer loop: its block is in none.
    kept.add_split_block(BlockId(90), at("o"), at("x"));
    assert!(kept.get_loop_for(BlockId(90)).is_none());
    kept.remove_block(at("h"));
    assert!(kept.get_loop_for(at("h")).is_none());
    assert_eq!(kept.get_loop(inner).get_blocks(), [at("b")]);
}
