//! Adapted from llrm-codegen's `optimize/loopsimplify_tests.rs`, the port of
//! `tests/test_loopsimplify.py`, each body now MIR text.
//!
//! The BC corpora's test_adjacent_angle_loops_reach_a_fixed_point
//! (qrender's MDL_ANGLEMOD) and test_real_timer_loop_has_one_backedge (nbody's
//! and fpbench's PITSNAP) are asked of the rich-MIR corpus instead.

use std::collections::BTreeSet;

use llrm_analysis::cfg;
use llrm_analysis::graph::loops;
use llrm_mir::module::Module;

use super::{Env, Order, grouped};

/// `super::simplified` on a function that names no global and no metadata.
fn simplified(
    context: &llrm_mir::context::Context,
    function: &mut llrm_mir::module::Function,
) -> bool {
    super::simplified(Env::bare(context, &Default::default()), function)
}

fn parsed(text: &str) -> Module {
    llrm_mir::parse::module(text).unwrap_or_else(|error| panic!("{error}\n{text}"))
}

fn printed(module: &Module) -> String {
    assert_eq!(llrm_mir::verify::verify(module), Vec::<String>::new());
    llrm_mir::print::module(module)
}

/// The block named `name` of @f.
fn at(
    module: &Module,
    name: &str,
) -> i64 {
    let (_, _, function) = module.functions().find(|(_, global, _)| global.name.as_deref() == Some("f")).expect("@f");
    let block =
        function.layout().iter().find(|&&one| function.block(one).name.as_deref() == Some(name)).expect("a block");
    cfg::id(*block)
}

/// The loop of `loop_with_exit_use`, entered from two blocks with their
/// own seeds.
const TWO_ENTRIES: &str = "define i16 @f(i1 %c, i16 %s, i16 %t) {
b0:
  br i1 %c, label %b5, label %b4

b5:
  br label %b1

b4:
  br label %b1

b1:
  %carried = phi i16 [ %s, %b5 ], [ %t, %b4 ], [ %stepped, %b2 ]
  br i1 %c, label %b2, label %b3

b2:
  %stepped = add i16 %carried, 1
  br label %b1

b3:
  ret i16 %carried
}
";

#[test]
fn test_grouping_preserves_each_phi_edge_value() {
    let mut module = parsed(TWO_ENTRIES);
    let (header, sources) = (at(&module, "b1"), BTreeSet::from([at(&module, "b5"), at(&module, "b4")]));
    let (_, function) = module.function_mut("f").expect("@f");
    grouped(function, header, &sources, Order::Split).expect("groups");
    // Two distinct entries retain their own source value at the preheader.
    assert_eq!(
        printed(&module),
        "define i16 @f(i1 %c, i16 %s, i16 %t) {
b0:
  br i1 %c, label %b5, label %b4

b5:
  br label %0

b4:
  br label %0

0:
  %1 = phi i16 [ %t, %b4 ], [ %s, %b5 ]
  br label %b1

b1:
  %carried = phi i16 [ %stepped, %b2 ], [ %1, %0 ]
  br i1 %c, label %b2, label %b3

b2:
  %stepped = add i16 %carried, 1
  br label %b1

b3:
  ret i16 %carried
}
"
    );
}

#[test]
fn test_unsupported_group_is_atomic() {
    for hazard in ["entry", "missing-source", "bad-phi"] {
        let mut module = parsed(TWO_ENTRIES);
        let (mut target, mut sources) = (at(&module, "b1"), BTreeSet::from([at(&module, "b5"), at(&module, "b4")]));
        let (_, function) = module.function_mut("f").expect("@f");
        match hazard {
            "entry" => target = cfg::id(function.entry().expect("an entry")),
            "missing-source" => sources = BTreeSet::from([999]),
            "bad-phi" => {
                let phi = function.block(cfg::block(target)).first().expect("a block with an instruction");
                let operands = function.instruction(phi).operands[4..].to_vec();
                function.set_operands(phi, operands);
            }
            _ => {}
        }
        let before = function.clone();
        assert_eq!(grouped(function, target, &sources, Order::Split), None, "{hazard}");
        assert_eq!(*function, before, "{hazard}");
    }
}

#[test]
fn test_conditional_entry_and_shared_exit_become_dedicated() {
    // A `switch` is regrouped as a `br` is: every case naming the block moves.
    for switch in [false, true] {
        let header = match switch {
            false => "br i1 %d, label %b2, label %b3",
            true => "switch i16 %s, label %b2 [ i16 0, label %b3 ]",
        };
        let text = format!(
            "define i16 @f(i1 %c, i1 %d, i16 %s) {{
b0:
  br i1 %c, label %b1, label %b3

b1:
  %carried = phi i16 [ 0, %b0 ], [ %stepped, %b2 ]
  {header}

b2:
  %stepped = add i16 %carried, 1
  br label %b1

b3:
  %r = phi i16 [ 5, %b0 ], [ %carried, %b1 ]
  ret i16 %r
}}
"
        );
        let mut module = parsed(&text);
        let (header_at, exit_at) = (at(&module, "b1"), at(&module, "b3"));
        let (context, function) = module.function_mut("f").expect("@f");
        let changed = simplified(context, function);
        assert!(changed);
        assert_eq!(llrm_mir::verify::verify(&module), Vec::<String>::new());
        let (context, function) = module.function_mut("f").expect("@f");
        let graph = cfg::graph(function);
        let found = loops::loops(&graph, Some(cfg::id(function.entry().unwrap())));
        assert_eq!(found.len(), 1);
        let loop_ = &found[0];
        let predecessors = loops::predecessors(&graph);
        let outside =
            predecessors[&loop_.header].iter().copied().filter(|at| !loop_.body.contains(at)).collect::<Vec<_>>();
        assert_eq!(outside.len(), 1);
        assert_eq!(function.successors(cfg::block(outside[0])), [cfg::block(header_at)]);
        let exits = graph
            .iter()
            .filter(|block| loop_.body.contains(&block.at))
            .flat_map(|block| block.succ.iter().copied())
            .filter(|at| !loop_.body.contains(at))
            .collect::<BTreeSet<_>>();
        assert_ne!(exits, BTreeSet::from([exit_at]));
        assert!(exits.iter().all(|at| predecessors[at].iter().all(|a| loop_.body.contains(a))));
        assert!(!simplified(context, function));
        printed(&module);
    }
}

/// `f` run on each of `inputs`, every argument an `i16`.
fn results(
    module: &Module,
    inputs: &[&[u128]],
) -> Vec<llrm_mir::interpret::Val> {
    let int = |bits| llrm_mir::interpret::Val::Int { bits, width: 16 };
    inputs
        .iter()
        .map(|one| {
            llrm_mir::interpret::run(module, "f", one.iter().map(|&bits| int(bits)).collect(), 100_000).expect("runs")
        })
        .collect()
}

/// `text` before and after the pass, run under the pass manager's verifier
/// and preserved-analyses check.
fn simplify(text: &str) -> (Module, Module) {
    let before = parsed(text);
    let mut module = before.clone();
    let mut passes = llrm_mir::passes::PassManager::default();
    (passes.verify_each, passes.verify_invalidation) = (true, true);
    passes.add(super::LoopSimplify);
    passes.run_module(&mut module, std::rc::Rc::new(llrm_mir::target::Neutral)).expect("runs");
    (before, module)
}

/// The loop headed by `header` in @f: how many predecessors enter it from
/// outside, how many latches it has, and whether every exit is dedicated.
fn shape(
    module: &Module,
    header: &str,
) -> (usize, usize, bool) {
    let header = at(module, header);
    let (_, _, function) = module.functions().find(|(_, global, _)| global.name.as_deref() == Some("f")).expect("@f");
    let graph = cfg::graph(function);
    let found = loops::loops(&graph, function.entry().map(cfg::id));
    let loop_ = found.iter().find(|one| one.header == header).expect("the loop");
    let predecessors = loops::predecessors(&graph);
    let outside = predecessors[&header].iter().filter(|a| !loop_.body.contains(a)).collect::<Vec<_>>();
    let dedicated = graph
        .iter()
        .filter(|block| loop_.body.contains(&block.at))
        .flat_map(|block| block.succ.iter())
        .filter(|at| !loop_.body.contains(at))
        .all(|at| predecessors[at].iter().all(|a| loop_.body.contains(a)));
    (outside.len(), loop_.latches.len(), dedicated)
}

#[test]
fn two_latches_become_one_and_the_loop_computes_the_same() {
    let text = "define i16 @f(i16 %n) {
b0:
  br label %head

head:
  %i = phi i16 [ 0, %b0 ], [ %a, %even ], [ %b, %odd ]
  %s = phi i16 [ 1, %b0 ], [ %sa, %even ], [ %sb, %odd ]
  %done = icmp uge i16 %i, %n
  br i1 %done, label %out, label %body

body:
  %bit = and i16 %i, 1
  %isodd = icmp ne i16 %bit, 0
  br i1 %isodd, label %odd, label %even

even:
  %a = add i16 %i, 1
  %sa = add i16 %s, %i
  br label %head

odd:
  %b = add i16 %i, 1
  %sb = mul i16 %s, 3
  br label %head

out:
  ret i16 %s
}
";
    let (before, after) = simplify(text);
    assert_eq!(shape(&before, "head").1, 2);
    assert_eq!(shape(&after, "head"), (1, 1, true));
    let inputs: &[&[u128]] = &[&[0], &[1], &[2], &[5], &[8]];
    assert_eq!(results(&after, inputs), results(&before, inputs));
}

#[test]
fn a_shared_exit_and_a_conditional_entry_keep_what_the_loop_returns() {
    let text = "define i16 @f(i16 %n, i16 %k) {
b0:
  %empty = icmp eq i16 %n, 0
  br i1 %empty, label %out, label %head

head:
  %i = phi i16 [ 0, %b0 ], [ %next, %latch ]
  %hit = icmp eq i16 %i, %k
  br i1 %hit, label %out, label %latch

latch:
  %next = add i16 %i, 1
  %more = icmp ult i16 %next, %n
  br i1 %more, label %head, label %out

out:
  %r = phi i16 [ 100, %b0 ], [ %i, %head ], [ %next, %latch ]
  ret i16 %r
}
";
    let (before, after) = simplify(text);
    assert_eq!(shape(&before, "head"), (1, 1, false));
    assert_eq!(shape(&after, "head"), (1, 1, true));
    let inputs: &[&[u128]] = &[&[0, 0], &[3, 0], &[3, 2], &[3, 7], &[5, 4]];
    assert_eq!(results(&after, inputs), results(&before, inputs));
}

#[test]
fn nested_loops_are_both_simplified_and_compute_the_same() {
    let text = "define i16 @f(i16 %n) {
b0:
  br label %outer

outer:
  %i = phi i16 [ 0, %b0 ], [ %i1, %inner ]
  %s = phi i16 [ 0, %b0 ], [ %t1, %inner ]
  %more = icmp ult i16 %i, %n
  br i1 %more, label %inner, label %out

inner:
  %j = phi i16 [ 0, %outer ], [ %j1, %inner ]
  %t = phi i16 [ %s, %outer ], [ %t1, %inner ]
  %t1 = add i16 %t, %j
  %j1 = add i16 %j, 1
  %i1 = add i16 %i, 1
  %again = icmp ult i16 %j1, %i
  br i1 %again, label %inner, label %outer

out:
  ret i16 %s
}
";
    let (before, after) = simplify(text);
    assert_eq!(shape(&after, "inner"), (1, 1, true));
    assert_eq!(shape(&after, "outer"), (1, 1, true));
    let inputs: &[&[u128]] = &[&[0], &[1], &[3], &[6]];
    assert_eq!(results(&after, inputs), results(&before, inputs));
}

#[test]
fn a_loop_already_in_simplified_form_is_left_alone() {
    let text = "define i16 @f(i16 %n) {
b0:
  br label %head

head:
  %i = phi i16 [ 0, %b0 ], [ %next, %head ]
  %next = add i16 %i, 1
  %more = icmp ult i16 %next, %n
  br i1 %more, label %head, label %out

out:
  ret i16 %next
}
";
    let mut module = parsed(text);
    let (context, function) = module.function_mut("f").expect("@f");
    let before = function.clone();
    assert!(!simplified(context, function));
    assert_eq!(*function, before);
}

/// The pin's loop-simplify visits the natural loops of a function that also
/// holds an irreducible cycle (`opt -passes=loop-simplify` on this text gives
/// `%head` a preheader and a dedicated exit, and leaves the cycle `%a`/`%b`
/// alone). The pass gave up on the whole function: the QB module `qb-bounds`
/// kept a loop with 18 latches and `@__main` of `qb-addrm` its reloads.
#[test]
fn a_natural_loop_is_simplified_beside_an_irreducible_cycle() {
    let text = "define void @f(i1 %c, i1 %d) {
b0:
  br i1 %c, label %head, label %a

head:
  br i1 %d, label %head, label %b

a:
  br i1 %d, label %b, label %out

b:
  br i1 %c, label %a, label %out

out:
  ret void
}
";
    let mut module = parsed(text);
    let (context, function) = module.function_mut("f").expect("@f");
    assert!(simplified(context, function), "the self loop at %head gets a preheader");
    let after = printed(&module);
    // %b0 no longer branches to %head: a block of its own does, and it is
    // %head's only way in from outside.
    assert!(!after.contains("b0:\n  br i1 %c, label %head,"), "{after}");
    assert_eq!(after.matches("label %head").count(), 2, "the preheader's branch and the self loop's: {after}");
    let (context, function) = module.function_mut("f").expect("@f");
    assert!(!simplified(context, function), "a second run changes nothing");
}

#[test]
fn a_function_without_loops_is_left_alone() {
    let mut module = parsed(
        "define i16 @f(i1 %c) {
b0:
  br i1 %c, label %b1, label %b2

b1:
  br label %b2

b2:
  %r = phi i16 [ 1, %b0 ], [ 2, %b1 ]
  ret i16 %r
}
",
    );
    let (context, function) = module.function_mut("f").expect("@f");
    let before = function.clone();
    assert!(!simplified(context, function));
    assert_eq!(*function, before);
}

#[test]
fn a_header_that_is_one_of_two_latches_gets_one_latch_and_the_same_results() {
    let text = "define i16 @f(i16 %n) {
b0:
  br label %head

head:
  %i = phi i16 [ 0, %b0 ], [ %next, %head ], [ %skip, %body ]
  %next = add i16 %i, 1
  %small = icmp ult i16 %next, 4
  br i1 %small, label %head, label %body

body:
  %skip = add i16 %i, 3
  %more = icmp ult i16 %skip, %n
  br i1 %more, label %head, label %out

out:
  ret i16 %skip
}
";
    let (before, after) = simplify(text);
    assert_eq!(shape(&before, "head").1, 2);
    assert_eq!(shape(&after, "head"), (1, 1, true));
    let inputs: &[&[u128]] = &[&[0], &[5], &[9], &[20]];
    assert_eq!(results(&after, inputs), results(&before, inputs));
}

/// Each function of the rich-MIR corpus: the latch count of its loops
/// before and after it is simplified, and whether simplifying again changed
/// it. Each simplified module must verify.
fn corpus_simplified() -> Vec<(String, Vec<usize>, Vec<usize>, bool)> {
    let mut out = Vec::new();
    for (name, mut module) in llrm_analysis::testing::corpus() {
        let names: Vec<String> = module
            .functions()
            .filter(|(_, _, one)| one.entry().is_some())
            .filter_map(|(_, global, _)| global.name.owned())
            .collect();
        for function_name in names {
            let (context, function) = module.function_mut(&function_name).unwrap();
            // DEVIATE: a loop whose header is a landing pad (ON ERROR and
            // RESUME) is left alone (`ehprepare` takes one pad); it
            // is not counted.
            let latches = |function: &llrm_mir::module::Function| {
                loops::loops(&cfg::graph(function), None)
                    .iter()
                    .filter(|one| !crate::edges::starts_with_landing_pad(function, cfg::block(one.header)))
                    .map(|one| one.latches.len())
                    .collect::<Vec<_>>()
            };
            let before = latches(function);
            simplified(context, function);
            let after = latches(function);
            let again = simplified(context, function);
            out.push((format!("{name}/@{function_name}"), before, after, again));
        }
        assert_eq!(llrm_mir::verify::verify(&module), Vec::<String>::new(), "{name}");
    }
    out
}

/// Generalizes the BC corpus's two loopsimplify tests: MDL_ANGLEMOD's
/// adjacent loops once never reached a fixed point, and PITSNAP's timer loop
/// had two back edges. Every corpus loop ends with one latch, and a second
/// run changes nothing.
#[test]
fn every_corpus_loop_ends_with_one_latch_at_a_fixed_point() {
    let results = corpus_simplified();
    assert!(
        results.iter().any(|(_, before, _, _)| before.iter().any(|&latches| latches > 1)),
        "the corpus has a loop with two latches"
    );
    for (name, _, after, again) in results {
        assert!(after.iter().all(|&latches| latches == 1), "{name}: {after:?}");
        assert!(!again, "{name}: a second run changed it");
    }
}

/// Every loop was tried on a copy of the whole function and its graph rebuilt,
/// though it needed nothing: 39% of compiling 100 sequential loops, and the
/// cost of `mir lsr` grew with the square of them (#556). A loop already in the
/// form makes no copy.
#[test]
fn loops_already_in_simplified_form_make_no_copy_of_the_function() {
    let loops = 30;
    let mut text = String::from("define i16 @f(i16 %x) {\nentry:\n  br label %p0\n");
    for at in 0..loops {
        let next = if at + 1 == loops { "done".to_owned() } else { format!("p{}", at + 1) };
        let before = if at == 0 { "p0".to_owned() } else { format!("h{}", at - 1) };
        let _ = before;
        text += &format!(
            "p{at}:\n  br label %h{at}\nh{at}:\n  %i{at} = phi i16 [ 0, %p{at} ], [ %n{at}, %b{at} ]\n  %c{at} = icmp slt i16 %i{at}, %x\n  br i1 %c{at}, label %b{at}, label %{next}\nb{at}:\n  %n{at} = add i16 %i{at}, 1\n  br label %h{at}\n"
        );
    }
    text += "done:\n  ret i16 0\n}\n";
    let mut module = parsed(&text);
    let function = module.named("f").expect("@f");
    let changed = {
        let llrm_mir::GlobalKind::Function(function) = &mut module.globals[function.0 as usize].kind else {
            panic!("a function")
        };
        simplified(&module.context, function)
    };
    assert!(!changed, "a loop in the form was changed");
}

/// The blocks a simplified loop gets stand where the pin lays them out: the
/// preheader right after an outside predecessor, the dedicated exit right
/// before the exit block (`placeSplitBlockCarefully`,
/// `SplitBlockPredecessors`). They stood at the end of the function, which
/// JumpThreading, visiting blocks in layout order, read as another loop shape
/// (x_list's list-sum loop kept two pointer phis).
#[test]
fn test_a_new_preheader_and_exit_stand_next_to_the_blocks_they_serve() {
    let mut module = parsed(
        "define void @f(i1 %c, i1 %d) {
entry:
  br i1 %c, label %head, label %side

side:
  br i1 %d, label %head, label %guard

head:
  br i1 %d, label %head, label %guard

guard:
  ret void
}
",
    );
    let (context, function) = module.function_mut("f").expect("@f");
    assert!(simplified(context, function));
    let order: Vec<&str> =
        function.layout().iter().map(|&one| function.block(one).name.as_deref().unwrap_or("new")).collect();
    assert_eq!(order, ["entry", "side", "new", "head", "new", "guard"]);
}

/// The first loop's exit is the second loop's header, so one new block is
/// both its dedicated exit and the second's preheader. The pin works the last
/// top-level loop first, so that block is made as a preheader and put right
/// after the first loop's header: `entry h1 new b1 h2 b2 exit`. Taken in
/// program order it was made as an exit, stood before `h2`, and bench
/// x_transpose's late JumpThreading saw another layout than the pin's.
#[test]
fn a_loops_are_simplified_last_top_level_loop_first_so_the_preheader_follows_the_first_header() {
    let mut module = parsed(
        "define i32 @f(i32 %n) {
entry:
  br label %h1

h1:
  %i = phi i32 [ 0, %entry ], [ %i1, %b1 ]
  %c1 = icmp slt i32 %i, %n
  br i1 %c1, label %b1, label %h2

b1:
  %i1 = add i32 %i, 1
  br label %h1

h2:
  %j = phi i32 [ 0, %h1 ], [ %j1, %b2 ]
  %c2 = icmp slt i32 %j, %n
  br i1 %c2, label %b2, label %exit

b2:
  %j1 = add i32 %j, 1
  br label %h2

exit:
  ret i32 %j
}
",
    );
    let (context, function) = module.function_mut("f").expect("@f");
    assert!(simplified(context, function));
    let order: Vec<&str> =
        function.layout().iter().map(|&one| function.block(one).name.as_deref().unwrap_or("new")).collect();
    assert_eq!(order, ["entry", "h1", "new", "b1", "h2", "b2", "exit"]);
}

/// `n` self-loops in a row, each entered from two blocks.
fn entered_twice(n: usize) -> String {
    let mut text = String::from("define void @f(i1 %c) {\nb0:\n  br label %e0\n\n");
    for k in 0..n {
        let next = if k + 1 == n { "end".to_owned() } else { format!("e{}", k + 1) };
        text += &format!(
            "e{k}:\n  br i1 %c, label %h{k}, label %m{k}\n\nm{k}:\n  br label %h{k}\n\nh{k}:\n  br i1 %c, label %h{k}, label %x{k}\n\nx{k}:\n  br label %{next}\n\n"
        );
    }
    text + "end:\n  ret void\n}\n"
}

/// `simplifyLoop` found each loop's parent by asking every loop whether it held
/// the header, and a header's place by a walk of the function: 128 loops in a
/// row cost the pass 82 M instructions on the generated nests, the work
/// growing with the square of the loops. A block is looked at once for each
/// loop around it.
#[test]
fn finding_the_parents_of_loops_looks_at_each_block_once_per_loop_around_it() {
    let probes = |n: usize| {
        let before = super::parent_probes();
        let (_, after) = simplify(&entered_twice(n));
        assert_eq!(shape(&after, "h0"), (1, 1, true));
        super::parent_probes() - before
    };
    let (a, b) = (probes(32), probes(128));
    assert!(b * 100 <= a * 450, "32 loops: {a}, 128 loops: {b}");
}

/// The loops were kept up to date through each bridge by asking every loop
/// whether the bridge joins it: with the loops in a row, `mir loopsimplify`
/// read 10 / 27 / 84 Minstr for 512 / 1024 / 2048 branches at -O2 (steps of 2.7
/// and 3.1: the square of the loops). A bridge is offered to the loops around
/// its target only.
#[test]
fn a_bridge_is_offered_to_the_loops_around_its_target_not_to_every_loop() {
    let probes = |n: usize| {
        let before = super::bridge_probes();
        let (_, after) = simplify(&entered_twice(n));
        assert_eq!(shape(&after, "h0"), (1, 1, true));
        super::bridge_probes() - before
    };
    let (a, b) = (probes(32), probes(128));
    assert!(a > 0, "premise: bridges were made");
    assert!(b * 100 <= a * 450, "32 loops: {a}, 128 loops: {b}");
}

/// Two latches that end in `invoke` kept the loop at two latches: the pass only
/// regrouped `br` edges (`opt -passes=loop-simplify` gives `%head.backedge`).
/// `qb-bounds` `@__main` kept 18 latches.
#[test]
fn invoke_backedges_are_merged_into_one_latch_and_the_unwind_edge_stays() {
    let text = "declare void @g()
declare i32 @__gxx_personality_v0(...)
define void @f(i1 %c, i1 %d) personality ptr @__gxx_personality_v0 {
b0:
  br label %head

head:
  br i1 %c, label %l1, label %l2

l1:
  invoke void @g() to label %head unwind label %lp

l2:
  invoke void @g() to label %head unwind label %lp

lp:
  %x = landingpad { ptr, i32 } cleanup
  ret void
}
";
    let mut module = parsed(text);
    let (context, function) = module.function_mut("f").expect("@f");
    assert!(simplified(context, function), "the two invoke latches get one backedge block");
    let after = printed(&module);
    assert_eq!(after.matches("to label %head unwind").count(), 0, "{after}");
    assert_eq!(after.matches("unwind label %lp").count(), 2, "{after}");
    let (context, function) = module.function_mut("f").expect("@f");
    let shape = cfg::Shape::of(function);
    assert_eq!(shape.loops.iter().map(|one| one.latches.len()).collect::<Vec<_>>(), [1]);
    assert!(!simplified(context, function), "a second run changes nothing");
}

/// A loop headed by a landing pad (ON ERROR, RESUME) is left alone: the pin
/// splits the pad in two, and `ehprepare` refuses a second pad ("more than one
/// landing pad"): `tests/run/qb/bounds.bas` did not compile.
#[test]
fn a_landing_pad_header_is_not_split_in_two() {
    let text = "declare i32 @g()
declare i32 @__gxx_personality_v0(...)
define void @f(i1 %c) personality ptr @__gxx_personality_v0 {
b0:
  invoke i32 @g() to label %n1 unwind label %lp

n1:
  invoke i32 @g() to label %n2 unwind label %lp

n2:
  ret void

lp:
  %x = landingpad { ptr, i32 } cleanup
  br i1 %c, label %a, label %b

a:
  invoke i32 @g() to label %out unwind label %lp

b:
  invoke i32 @g() to label %out unwind label %lp

out:
  ret void
}
";
    let mut module = parsed(text);
    let (context, function) = module.function_mut("f").expect("@f");
    assert!(!simplified(context, function), "a pad is not split");
    let after = printed(&module);
    assert_eq!(after.matches("landingpad").count(), 1, "one pad in the function: {after}");
}

/// An inner loop's exit is the outer loop's header, which another block also
/// branches back to. Grouping the inner edge made the new block the outer
/// loop's only latch in the kept loops, while the other backedge stayed: jpeg
/// (nib, -Os) hit `the loops kept through loopsimplify differ from a new
/// shape's`, the kept loop with one latch where the function has five.
#[test]
fn test_a_grouped_edge_into_a_header_leaves_its_other_latches_to_the_kept_loop() {
    let mut module = parsed(
        "define void @f(i1 %c, i1 %d) {
b0:
  br label %h

h:
  br i1 %c, label %a, label %s

a:
  br i1 %d, label %h, label %out

s:
  br i1 %d, label %s, label %h

out:
  ret void
}
",
    );
    let (context, function) = module.function_mut("f").expect("@f");
    // `simplified` checks the kept loops against a new shape's under
    // `cfg!(test)`.
    simplified(context, function);
}

/// n1 (rank 22): `a` carries `%i` unchanged to the header, `b` carries the
/// next count, so the pin nests the loops; llrm merged both back edges into
/// one latch. `findPHIToPartitionLoops` names the phi that tells them apart.
#[test]
fn test_a_header_phi_a_backedge_carries_unchanged_partitions_the_loops() {
    let mut module = parsed(
        "define i32 @f(i32 %n, ptr %p) {
entry:
  br label %h

h:
  %i = phi i32 [ 0, %entry ], [ %i, %a ], [ %i2, %b ]
  %v = load i32, ptr %p
  %c1 = icmp slt i32 %v, %n
  br i1 %c1, label %a, label %b

a:
  %w = load volatile i32, ptr %p
  %c2 = icmp eq i32 %w, 0
  br i1 %c2, label %h, label %x

b:
  %i2 = add i32 %i, 1
  %c3 = icmp slt i32 %i2, %n
  br i1 %c3, label %h, label %x

x:
  %r = phi i32 [ %i, %a ], [ %i2, %b ]
  ret i32 %r
}
",
    );
    let (context, function) = module.function_mut("f").expect("@f");
    let block =
        |name: &str| *function.layout().iter().find(|&&one| function.block(one).name.as_deref() == Some(name)).unwrap();
    let (h, a, b) = (block("h"), block("a"), block("b"));
    let in_loop = |one| one == h || one == a || one == b;
    let layout = Default::default();
    let env = Env::bare(context, &layout);
    let found = super::find_phi_to_partition_loops(env, &mut None, function, h, &in_loop).expect("a phi");
    assert_eq!(function.value(function.instruction(found).result.unwrap()).name.as_deref(), Some("i"));
    // From outside the loop, or as another value, it is no mark.
    assert_eq!(super::find_phi_to_partition_loops(env, &mut None, function, h, &|one| one == h || one == b), None);
}

/// n1 (rank 22): the pin nests the loops of `h` (`a` carries `%i` back to it,
/// `b` the next count): an inner loop `h`, `a` with one latch, and an outer
/// loop around it. llrm made one loop with one latch for both.
#[test]
fn test_a_loop_whose_header_phi_is_carried_unchanged_by_one_backedge_is_nested() {
    let mut module = parsed(
        "define i32 @f(i32 %n, ptr %p) {
entry:
  br label %h

h:
  %i = phi i32 [ 0, %entry ], [ %i, %a ], [ %i2, %b ]
  %v = load i32, ptr %p
  %c1 = icmp slt i32 %v, %n
  br i1 %c1, label %a, label %b

a:
  %w = load volatile i32, ptr %p
  %c2 = icmp eq i32 %w, 0
  br i1 %c2, label %h, label %x

b:
  %i2 = add i32 %i, 1
  %c3 = icmp slt i32 %i2, %n
  br i1 %c3, label %h, label %x

x:
  %r = phi i32 [ %i, %a ], [ %i2, %b ]
  ret i32 %r
}
",
    );
    let (context, function) = module.function_mut("f").expect("@f");
    assert!(simplified(context, function));
    let shape = cfg::Shape::of(function);
    assert_eq!(shape.loops.len(), 2, "{}", printed(&module));
    let (small, large) = if shape.loops[0].body.len() < shape.loops[1].body.len() { (0, 1) } else { (1, 0) };
    assert!(shape.loops[small].body.iter().all(|block| shape.loops[large].body.contains(block)));
    assert!(shape.loops.iter().all(|one| one.latches.len() == 1), "{}", printed(&module));
}

/// A function whose loops are already simplified is looked over once: the shape
/// (dominators and loop info) made to find nested loops to separate was made
/// again for the grouping, two per call and 9,622 `LoopInfo::analyze` calls on
/// memory_expansion -O2.
#[test]
fn test_a_simplified_function_derives_one_shape() {
    use llrm_mir::counts::{Event, get};
    let mut module = parsed(
        "define i16 @f(i16 %n) {\nb0:\n  br label %l\n\nl:\n  %i = phi i16 [ 0, %b0 ], [ %j, %l ]\n  %j = add i16 %i, 1\n  %g = icmp slt i16 %j, %n\n  br i1 %g, label %l, label %x\n\nx:\n  ret i16 %j\n}\n",
    );
    let (context, function) = module.function_mut("f").expect("@f");
    let before = get(Event::Shapes);
    assert!(!simplified(context, function));
    let derived = get(Event::Shapes) - before;
    assert_eq!(derived, 1, "{derived} shapes derived for a function that needed nothing");
}

/// Compile time: every run copied the function's whole `Shape` (loops, bodies,
/// dominance) before asking whether any loop needed work, 1,126 runs on memexp
/// -O2 against the pin's 337, 37 M Ir against 6 M. A function in canonical
/// form is looked at, not copied.
#[test]
fn test_a_function_in_canonical_form_makes_no_copy_of_its_shape() {
    let mut module = parsed(
        "define i16 @f(i16 %n) {
b0:
  br label %head

head:
  %i = phi i16 [ 0, %b0 ], [ %next, %head ]
  %next = add i16 %i, 1
  %more = icmp ult i16 %next, %n
  br i1 %more, label %head, label %out

out:
  ret i16 %next
}
",
    );
    super::SHAPE_COPIES.with(|count| count.set(0));
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(super::LoopSimplify);
    manager.run_module(&mut module, std::rc::Rc::new(llrm_mir::target::Neutral)).unwrap();
    assert_eq!(super::SHAPE_COPIES.with(std::cell::Cell::get), 0, "the shape was copied");
}

/// A header phi that only keeps its value (`%sp`: the start, or itself) is
/// "a degenerate PHI already" (`findPHIToPartitionLoops`: `simplifyInstruction`
/// replaces it first). Not folded, the partition found it again after each
/// split and made a new empty outer block every round.
#[test]
fn test_a_phi_that_only_keeps_its_value_does_not_split_the_loop_over_and_over() {
    let text = "define i32 @f(i32 %n, i32 %s) {
b0:
  br label %b1

b1:
  %sp = phi i32 [ %s, %b0 ], [ %sp, %b2 ], [ %sp, %b3 ]
  %i = phi i32 [ 0, %b0 ], [ %i2, %b2 ], [ %i3, %b3 ]
  %c = icmp ult i32 %i, %n
  br i1 %c, label %b4, label %b5

b4:
  %odd = and i32 %i, 1
  %t = icmp eq i32 %odd, 0
  br i1 %t, label %b2, label %b3

b2:
  %i2 = add i32 %i, 1
  br label %b1

b3:
  %i3 = add i32 %i, 2
  br label %b1

b5:
  ret i32 %sp
}
";
    let mut module = parsed(text);
    let (context, function) = module.function_mut("f").expect("@f");
    let before = function.layout().len();
    simplified(context, function);
    let after = function.layout().len();
    assert!(after <= before + 1, "{before} blocks became {after}: the unique back edge is one block");
}

/// The pass made no nested loops: `LoopSimplify::run` never called the
/// separation, only `simplified_given` did (the unroller's). A dispatch loop
/// whose handlers keep `%sp` or move it stayed one loop with six latches;
/// the pin makes an outer loop of the handlers that move it
/// (`separateNestedLoop`), and `computed_goto` on wasm kept 12 more
/// instructions than the pin's.
#[test]
fn test_the_pass_separates_a_nested_loop_by_a_header_phi_one_back_edge_keeps() {
    let (before, after) = simplify(
        "define i32 @f(i32 %n) {
b0:
  br label %h

h:
  %sp = phi i32 [ 0, %b0 ], [ %sp1, %a ], [ %sp, %b ]
  %i = phi i32 [ 0, %b0 ], [ %i1, %a ], [ %i2, %b ]
  %c = icmp ult i32 %i, %n
  br i1 %c, label %t, label %out

t:
  %o = and i32 %i, 1
  %z = icmp eq i32 %o, 0
  br i1 %z, label %a, label %b

a:
  %sp1 = add i32 %sp, 1
  %i1 = add i32 %i, 1
  br label %h

b:
  %i2 = add i32 %i, 2
  br label %h

out:
  ret i32 %sp
}
",
    );
    let count = |module: &Module| {
        let (_, _, function) =
            module.functions().find(|(_, global, _)| global.name.as_deref() == Some("f")).expect("@f");
        let graph = cfg::graph(function);
        loops::loops(&graph, function.entry().map(cfg::id)).len()
    };
    assert_eq!((count(&before), count(&after)), (1, 2), "one loop with two back edges becomes an outer and an inner");
}

/// A dispatch loop of eight handlers that all jump back to its header was
/// split into three nested loops (the pin gives it one latch:
/// `separateNestedLoop` is tried for fewer than eight back edges only), and the
/// interpreter `exec_loop` ran four more register copies and a shared join per
/// op.
#[test]
fn test_a_loop_with_eight_back_edges_is_not_separated_into_nested_loops() {
    let handlers = 8;
    let arms: String = (0..handlers).map(|k| format!("i32 {k}, label %a{k} ")).collect();
    let bodies: String = (0..handlers)
        .map(|k| {
            let moved = if k % 2 == 0 {
                format!("  %sp{k} = add i32 %sp, {k}\n")
            } else {
                format!("  %sp{k} = add i32 %sp, 0\n")
            };
            format!("a{k}:\n{moved}  br label %h\n\n")
        })
        .collect();
    let sp: String = (0..handlers)
        .map(|k| if k % 3 == 0 { format!(", [ %sp, %a{k} ]") } else { format!(", [ %sp{k}, %a{k} ]") })
        .collect();
    let (before, after) = simplify(&format!(
        "define i32 @f(i32 %n) {{
b0:
  br label %h

h:
  %sp = phi i32 [ 0, %b0 ]{sp}
  %k = call i32 @next(i32 %sp)
  switch i32 %k, label %out [ {arms}]

{bodies}out:
  ret i32 %sp
}}

declare i32 @next(i32)
"
    ));
    let count = |module: &Module| {
        let (_, _, function) =
            module.functions().find(|(_, global, _)| global.name.as_deref() == Some("f")).expect("@f");
        let graph = cfg::graph(function);
        loops::loops(&graph, function.entry().map(cfg::id)).len()
    };
    assert_eq!((count(&before), count(&after)), (1, 1), "eight back edges are merged into one latch, not nested");
}

/// `simplified_keeping` on a function it changes (two entries to the loop)
/// handed back the forest it had checked, true of the function before the
/// change: a caller reading it saw a loop the new bridge had split. It hands
/// nothing back, so the caller builds afresh.
#[test]
fn test_simplified_keeping_hands_back_nothing_when_a_loop_changed() {
    let mut module = parsed(TWO_ENTRIES);
    let (context, function) = module.function_mut("f").expect("@f");
    let (changed, held) = super::simplified_keeping(Env::bare(context, &Default::default()), function);
    assert!(changed, "the two entries are grouped");
    assert!(held.is_none(), "the forest of the function before the change is not handed back");
}

/// A function already in the form: `simplified_keeping` built one forest, not
/// two (`simplified` built the check's and the caller built its own: 2 per
/// function in LoopVectorize and LoopLoadElim over 75 QB units), and hands
/// back the tree and loops it checked.
#[test]
fn test_simplified_keeping_builds_one_forest_and_hands_it_back_when_nothing_changed() {
    let mut module = parsed(
        "define i16 @f(i16 %n) {\nb0:\n  br label %h\n\nh:\n  %i = phi i16 [ 0, %b0 ], [ %j, %h ]\n  %j = add i16 %i, 1\n  %c = icmp slt i16 %j, %n\n  br i1 %c, label %h, label %x\n\nx:\n  ret i16 %j\n}\n",
    );
    let (context, function) = module.function_mut("f").expect("@f");
    let forests = llrm_mir::counts::get(llrm_mir::counts::Event::Forests);
    let (changed, held) = super::simplified_keeping(Env::bare(context, &Default::default()), function);
    let built = llrm_mir::counts::get(llrm_mir::counts::Event::Forests) - forests;
    assert!(!changed);
    let held = held.expect("nothing changed: the check's tree and loops are handed back");
    assert_eq!(built, 1, "one forest built for the check");
    assert_eq!(held.loops.top_level_loops().count(), 1);
    let tail = *function.layout().last().expect("a block");
    assert!(held.tree.dominates(function.entry().expect("entry"), tail), "the tree is the function's");
}

/// `%p` below is `phi [7, undef, itself]`: `simplifyPHI` folds it to 7 (the
/// constant is not poison), so `findPHIToPartitionLoops` finds no phi that
/// partitions and the loop keeps one latch. llrm kept `%p`, split a nested
/// loop off it and left a block and a second loop where the pin has none.
#[test]
fn test_a_header_phi_of_a_constant_and_undef_is_folded_before_the_partition() {
    let mut module = parsed(&with_header_phi("[ 7, %entry ], [ undef, %l1 ], [ %p, %l2 ]"));
    let (context, function) = module.function_mut("f").expect("@f");
    assert!(simplified(context, function));
    let shape = cfg::Shape::of(function);
    assert_eq!(shape.loops.len(), 1, "{}", printed(&module));
    assert!(shape.loops[0].latches.len() == 1, "{}", printed(&module));
    assert!(!printed(&module).contains("%p = phi"), "{}", printed(&module));
}

/// `phi [%x, undef, itself]` with `%x` defined in a loop block does not fold:
/// `%x` does not dominate the header, and `simplifyPHI` asks it
/// (`valueDominatesPHI`). The loops are nested as before.
#[test]
fn test_a_header_phi_of_a_value_the_header_does_not_dominate_is_not_folded() {
    let mut module = parsed(&with_header_phi("[ %x, %l1 ], [ undef, %entry ], [ %p, %l2 ]"));
    let (context, function) = module.function_mut("f").expect("@f");
    assert!(simplified(context, function));
    let shape = cfg::Shape::of(function);
    assert_eq!(shape.loops.len(), 2, "{}", printed(&module));
    assert!(printed(&module).contains("%p = phi"), "{}", printed(&module));
}

/// @f: a loop with two latches `l1` and `l2` and the header phi `%p` built
/// from `incoming`, a counter phi `%i` that both latches advance.
fn with_header_phi(incoming: &str) -> String {
    format!(
        "define i32 @f(i32 %n, i1 %c1, i1 %c2) {{
entry:
  br label %h

h:
  %p = phi i32 {incoming}
  %i = phi i32 [ 0, %entry ], [ %i1, %l1 ], [ %i2, %l2 ]
  %e = icmp eq i32 %i, %n
  br i1 %e, label %out, label %b

b:
  br i1 %c1, label %l1, label %m

m:
  br i1 %c2, label %l2, label %out2

l1:
  %x = add i32 %i, 1
  %i1 = add i32 %i, 1
  br label %h

l2:
  %i2 = add i32 %i, 2
  br label %h

out:
  ret i32 %p

out2:
  ret i32 0
}}
"
    )
}

const TWO_ENTRY_NEST: &str = "define i32 @f(i32 %n, ptr %p, i1 %c) {
entry:
  br i1 %c, label %p1, label %p2

p1:
  br label %h

p2:
  br label %h

h:
  %i = phi i32 [ 0, %p1 ], [ 1, %p2 ], [ %i, %a ], [ %i2, %b ]
  %v = load i32, ptr %p
  %c1 = icmp slt i32 %v, %n
  br i1 %c1, label %a, label %b

a:
  %w = load volatile i32, ptr %p
  %c2 = icmp eq i32 %w, 0
  br i1 %c2, label %h, label %x

b:
  %i2 = add i32 %i, 1
  %c3 = icmp slt i32 %i2, %n
  br i1 %c3, label %h, label %x

x:
  %r = phi i32 [ %i, %a ], [ %i2, %b ]
  ret i32 %r
}
";

/// The new block's phi read the edges in the old phi's order, where
/// `SplitBlockPredecessors` reads them from the back (`UpdatePHINodes`,
/// BasicBlockUtils.cpp:1292), and the outer header was split off before the
/// preheader was made: the preheader's phi was `[ 0, %p1 ], [ 1, %p2 ]` and
/// the outer header's `[ %i2, %b ], [ %1, %0 ]`, the pin's the reverse.
#[test]
fn test_a_new_blocks_phi_reads_the_edges_from_the_back_as_the_pin_does() {
    let mut module = parsed(TWO_ENTRY_NEST);
    let (context, function) = module.function_mut("f").expect("@f");
    assert!(simplified(context, function));
    let text = printed(&module);
    assert!(text.contains("phi i32 [ 1, %p2 ], [ 0, %p1 ]"), "the preheader's phi:\n{text}");
    assert!(text.contains("phi i32 [ %1, %0 ], [ %i2, %b ]"), "the outer header's phi:\n{text}");
}

/// The preheader and exits are made before the nested loop is separated, as
/// the pin does: the end CFG is the same (the outer header
/// stands after the preheader, the exits are dedicated, one outer back edge).
#[test]
fn test_a_nest_with_two_entries_ends_as_the_pin_has_it() {
    let mut module = parsed(TWO_ENTRY_NEST);
    let (context, function) = module.function_mut("f").expect("@f");
    assert!(simplified(context, function));
    let text = printed(&module);
    let order: Vec<&str> = text.lines().filter(|line| line.ends_with(':') && !line.starts_with(' ')).collect();
    assert_eq!(order, ["entry:", "p1:", "p2:", "0:", "2:", "h:", "a:", "b:", "4:", "5:", "x:"], "{text}");
    assert!(text.contains("br i1 %c3, label %2, label %5"), "one outer back edge:\n{text}");
}
