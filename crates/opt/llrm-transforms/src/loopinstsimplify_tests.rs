use llrm_mir::datalayout::DataLayout;

use super::loop_instsimplify;
use crate::testing::{parsed, printed};

/// @f of `text` after LoopInstSimplify; whether anything changed.
fn simplified(text: &str) -> (String, bool) {
    let mut module = parsed(text);
    let globals = module.globals.clone();
    let metadata = module.metadata.clone();
    let callees = llrm_mir::memory::callees(&module);
    let (context, function) = module.function_mut("f").expect("@f");
    let changed = loop_instsimplify(context, &globals, &metadata, &DataLayout::default(), &callees, function);
    (printed(&module), changed)
}

/// `add %x, 0` in a loop body is `%x`: the store reads the argument and the
/// add goes. The pass was not in the pipeline (a registry-missing row), so
/// the add stayed until a later InstCombine.
#[test]
fn an_identity_in_a_loop_body_is_replaced_and_deleted() {
    let (text, changed) = simplified(
        "declare void @use(i16)
define void @f(i16 %x, i16 %n) {
b0:
  br label %b1
b1:
  %i = phi i16 [ 0, %b0 ], [ %i1, %b1 ]
  %a = add i16 %x, 0
  call void @use(i16 %a)
  %i1 = add i16 %i, 1
  %c = icmp slt i16 %i1, %n
  br i1 %c, label %b1, label %b2
b2:
  ret void
}
",
    );
    assert!(changed);
    assert!(text.contains("call void @use(i16 %x)"), "{text}");
    assert!(!text.contains("%a = add"), "{text}");
}

/// A phi visited before the value it reads is replaced needs a second sweep:
/// `%b = %a + 0` makes `phi [%x, pre], [%b, latch]` a phi of `%x` and itself,
/// which is `%x`. One sweep leaves the phi.
#[test]
fn a_phi_that_reads_a_replaced_value_is_simplified_on_the_next_sweep() {
    let (text, changed) = simplified(
        "declare void @use(i16)
define void @f(i16 %x, i16 %n) {
b0:
  br label %b1
b1:
  %p = phi i16 [ %x, %b0 ], [ %b, %b1 ]
  %i = phi i16 [ 0, %b0 ], [ %i1, %b1 ]
  call void @use(i16 %p)
  %b = add i16 %p, 0
  %i1 = add i16 %i, 1
  %c = icmp slt i16 %i1, %n
  br i1 %c, label %b1, label %b2
b2:
  ret void
}
",
    );
    assert!(changed);
    assert!(text.contains("call void @use(i16 %x)"), "{text}");
    assert!(!text.contains("%p = phi"), "{text}");
}

/// An instruction outside every loop is left alone: this is LoopInstSimplify,
/// not InstSimplify.
#[test]
fn code_outside_a_loop_is_left_alone() {
    let (text, changed) = simplified(
        "declare void @use(i16)
define void @f(i16 %x) {
b0:
  %a = add i16 %x, 0
  call void @use(i16 %a)
  ret void
}
",
    );
    assert!(!changed);
    assert!(text.contains("%a = add i16 %x, 0"), "{text}");
}

/// A pass before it that leaves the loops and the dominator tree held.
struct AsksTrees;

impl llrm_mir::passes::FunctionPass for AsksTrees {
    fn name(&self) -> &'static str {
        "asks-trees"
    }

    fn run(
        &mut self,
        unit: &mut llrm_mir::passes::Unit,
        analyses: &mut llrm_mir::passes::Analyses,
    ) -> llrm_mir::passes::PreservedAnalyses {
        analyses.get::<llrm_mir::passes::Loops>(unit.context, unit.layout, unit.function);
        analyses.get::<llrm_mir::passes::Dominators>(unit.context, unit.layout, unit.function);
        llrm_mir::passes::PreservedAnalyses::all()
    }
}

/// (loop forests built, dominator trees asked for) by `passes` over `text`.
fn tree_work(
    text: &str,
    pass: Option<Box<dyn llrm_mir::passes::FunctionPass>>,
) -> (u64, u64, String) {
    use llrm_mir::counts::{Event, get};
    let mut module = parsed(text);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(AsksTrees);
    if let Some(pass) = pass {
        manager.add_boxed(pass);
    }
    let (forests, built, reused) = (get(Event::Forests), get(Event::Dominators), get(Event::DominatorsReused));
    manager.run_module(&mut module, std::rc::Rc::new(crate::testing::Tuned::default())).unwrap();
    (
        get(Event::Forests) - forests,
        get(Event::Dominators) + get(Event::DominatorsReused) - built - reused,
        printed(&module),
    )
}

/// The pass built its own dominator tree and loop forest on every run beside
/// the manager's: 85 runs, 0.50 G of the 0.81 G the pass cost (debug synth).
#[test]
fn the_pass_builds_no_tree_the_manager_holds() {
    let text = "declare void @use(i16)
define void @f(i16 %x, i16 %n) {
b0:
  br label %b1
b1:
  %i = phi i16 [ 0, %b0 ], [ %i1, %b1 ]
  %a = add i16 %x, 0
  call void @use(i16 %a)
  %i1 = add i16 %i, 1
  %c = icmp slt i16 %i1, %n
  br i1 %c, label %b1, label %b2
b2:
  ret void
}
";
    let (forests, trees, _) = tree_work(text, None);
    let (forests_with, trees_with, out) = tree_work(text, Some(Box::new(super::LoopInstSimplify)));
    assert!(out.contains("call void @use(i16 %x)"), "the pass ran: {out}");
    assert!(forests >= 1 && trees >= 1, "the manager builds them once: {forests} {trees}");
    // Not its value queries' either: they asked for a copy, 38 of the 73 Minstr
    // the pass took over 512 loops.
    assert_eq!((forests_with, trees_with), (forests, trees), "no forest and no tree of the pass's own");
}

/// Each of these asked for a tree of its own, or a loop forest, for a body the
/// manager held both of: a loop pass once a loop, so LoopSimplifyCFG took x3.9
/// for twice the loops.
#[test]
fn a_pass_that_changes_no_block_asks_for_no_tree_beside_the_managers() {
    let text = "define i16 @f(ptr %p, i16 %n) {
b0:
  br label %b1
b1:
  %i = phi i16 [ 0, %b0 ], [ %i1, %b1 ]
  %v = load i16, ptr %p, align 2
  %i1 = add i16 %i, %v
  %c = icmp slt i16 %i1, %n
  br i1 %c, label %b1, label %b2
b2:
  ret i16 %i1
}
";
    let (forests, trees, _) = tree_work(text, None);
    let passes: [Box<dyn llrm_mir::passes::FunctionPass>; 3] = [
        Box::new(crate::loopsimplifycfg::LoopSimplifyCfg),
        Box::new(crate::instsimplify::InstSimplify),
        Box::new(crate::inferalignment::InferAlignment::default()),
    ];
    for pass in passes {
        let name = pass.name();
        let (forests_with, trees_with, _) = tree_work(text, Some(pass));
        assert_eq!((forests_with, trees_with), (forests, trees), "{name}: a forest or tree of its own");
    }
}
