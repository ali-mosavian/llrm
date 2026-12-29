use crate::callgraph::CallGraph;
use crate::parse;

fn id(
    module: &crate::Module,
    name: &str,
) -> crate::GlobalId {
    module.functions().find(|(_, global, _)| global.name.as_deref() == Some(name)).map(|(id, _, _)| id).expect(name)
}

const CALLS: &str = "define void @leaf() {
b0:
  ret void
}

define void @listed(ptr %p) {
b0:
  call void %p(), !callees !0
  ret void
}

define void @unlisted(ptr %p) {
b0:
  call void %p()
  ret void
}

define void @direct() {
b0:
  call void @leaf()
  ret void
}

!0 = !{ptr @leaf, ptr @direct}
";

/// An indirect call was dropped from the graph: a function reaching itself
/// through a pointer was no cycle, and a function calling anything was
/// indistinguishable from one calling nothing.
#[test]
fn an_indirect_call_reaches_what_callees_lists_and_otherwise_any() {
    let module = parse::module(CALLS).expect("parses");
    let graph = CallGraph::new(&module);
    let (leaf, listed, unlisted, direct) =
        (id(&module, "leaf"), id(&module, "listed"), id(&module, "unlisted"), id(&module, "direct"));
    assert!(graph.reaches(listed, leaf) && graph.reaches(listed, direct), "its listed callees");
    assert!(!graph.calls_unknown(listed), "a list bounds the call");
    assert!(graph.calls_unknown(unlisted), "no list: any function");
    assert!(!graph.reaches(unlisted, leaf), "an unknown call names no edge");
    assert!(!graph.calls_unknown(direct) && !graph.calls_unknown(leaf));
}

fn edges(list: &[(u32, u32)]) -> CallGraph<u32> {
    let mut callees = std::collections::BTreeMap::<u32, std::collections::BTreeSet<u32>>::new();
    for &(from, to) in list {
        callees.entry(from).or_default().insert(to);
        callees.entry(to).or_default();
    }
    CallGraph::from_edges(callees)
}

/// One answer to "is it in a cycle": agrees with a walk from each node to
/// itself, on a self-call, a cycle, a diamond and cycles that touch.
#[test]
fn test_recursive_is_the_components_answer_and_agrees_with_walking() {
    let graphs: [&[(u32, u32)]; 5] = [
        &[(0, 0)],
        &[(0, 1), (1, 2), (2, 0), (2, 3)],
        &[(0, 1), (0, 2), (1, 3), (2, 3)],
        &[(0, 1), (1, 0), (1, 2), (2, 3), (3, 2), (3, 4)],
        &[(0, 1), (1, 2), (2, 1), (2, 2), (0, 3)],
    ];
    for list in graphs {
        let graph = edges(list);
        for node in 0..5 {
            assert_eq!(graph.recursive(node), graph.reaches(node, node), "{list:?} node {node}");
        }
    }
    let ring = edges(&[(0, 1), (1, 2), (2, 0), (3, 3)]);
    assert!(ring.together(0, 2) && !ring.together(0, 3) && ring.recursive(3));
}

/// A function a call's `!callees` lists may be entered by an indirect call, so
/// its address is taken though every direct call of it names it as a callee:
/// `@leaf` is called by `@direct` and listed, `@listed` is neither.
#[test]
fn a_function_a_callees_list_names_has_its_address_taken() {
    let module = parse::module(CALLS).expect("parses");
    let named = crate::callgraph::addressed(&module);
    assert!(named.contains(&id(&module, "leaf")) && named.contains(&id(&module, "direct")));
    assert!(!named.contains(&id(&module, "listed")) && !named.contains(&id(&module, "unlisted")));
}

/// Only an internal function never named but as a callee is reached by direct
/// calls alone: an external one is called from other modules, an addressed one
/// through its pointer.
#[test]
fn direct_only_is_internal_and_never_addressed() {
    let module = parse::module(
        "define internal void @only() {
b0:
  ret void
}

define void @exported() {
b0:
  call void @only()
  ret void
}

define internal void @taken() {
b0:
  ret void
}

@table = global ptr @taken
",
    )
    .expect("parses");
    let found = crate::callgraph::direct_only(&module);
    assert!(found.contains(&id(&module, "only")));
    assert!(!found.contains(&id(&module, "exported")) && !found.contains(&id(&module, "taken")));
}

/// A QB module -Os: a copy of `hot_op` made `call %f` a call of
/// `@leaf`, and the `!callees` list it carried still named `@leaf` and
/// `@direct`: both stayed address-taken, so `@leaf`'s only call was not its
/// last (+5,872 B of wrappers kept). A list no indirect call carries is no use.
#[test]
fn a_callees_list_only_a_direct_call_carries_takes_no_address() {
    let module = parse::module(
        "define void @leaf() {
b0:
  ret void
}

define void @direct() {
b0:
  ret void
}

define void @caller(ptr %p) {
b0:
  call void @leaf(), !callees !0
  ret void
}

!0 = !{ptr @leaf, ptr @direct}
",
    )
    .expect("parses");
    assert!(crate::callgraph::addressed_by_uses(&module).is_empty());
    // Conventions and placement keep asking the conservative question.
    assert!(crate::callgraph::addressed(&module).contains(&id(&module, "leaf")));
    let listed = parse::module(&CALLS.to_owned()).expect("parses");
    let named = crate::callgraph::addressed(&listed);
    assert!(named.contains(&id(&listed, "leaf")), "an indirect call's list still names its callees");
}

/// An entry weight counted from the plain calls alone would lose the calls of
/// a callee by an `invoke` or with other arguments than it takes: `callers`
/// has them all, in the body's order, where `direct_calls` refuses the callee.
#[test]
fn callers_has_the_calls_direct_calls_refuses_in_the_bodys_order() {
    let module = parse::module(
        "define void @leaf(i32 %x) {
b0:
  ret void
}

define void @caller() {
b0:
  call void @leaf(i32 1)
  call void @leaf()
  call void @leaf(i32 2)
  invoke void @leaf(i32 3) to label %b1 unwind label %b1
b1:
  ret void
}
",
    )
    .expect("parses");
    let (leaf, caller) = (id(&module, "leaf"), id(&module, "caller"));
    let function = module.global(caller).function().expect("a function");
    let body: Vec<_> = function.walk().map(|(_, inst)| inst).take(4).collect();
    assert_eq!(crate::callgraph::Callers::default().of(&module)[&leaf][&caller], body);
    let direct = crate::callgraph::direct_calls(&module);
    assert_eq!(direct.sites[&leaf], [(caller, body[0]), (caller, body[2])]);
    assert!(direct.refused.contains(&leaf));
}

/// Kept callers are those of the module as it is after a call goes, a body
/// becomes a declaration, and a callee loses its last caller; a body no edit
/// reached is not read again.
#[test]
fn kept_callers_follow_the_edits_and_read_only_the_bodies_they_reached() {
    use crate::callgraph::{Callers, body_reads};
    let mut module = parse::module(
        "define void @leaf() {
  ret void
}
define void @other() {
  ret void
}
define void @one() {
  call void @leaf()
  call void @other()
  ret void
}
define void @two() {
  call void @leaf()
  ret void
}
",
    )
    .expect("parses");
    let mut kept = Callers::default();
    let mut agrees = |module: &crate::Module| {
        let before = body_reads();
        let found = kept.of(module).clone();
        let read = body_reads() - before;
        assert_eq!(&found, Callers::default().of(module));
        read
    };
    assert_eq!(agrees(&module), 4);
    assert_eq!(agrees(&module), 0, "read again with nothing edited");
    let (_, one) = module.function_mut("one").expect("@one");
    let call = one.walk().map(|(_, inst)| inst).nth(1).expect("a call");
    one.erase(call).expect("nothing reads it");
    assert_eq!(agrees(&module), 1, "one body was edited");
    module.function_mut("two").expect("@two").1.delete_body();
    assert_eq!(agrees(&module), 0, "a declaration has no body");
}

/// Each pass that asked which functions are named but as a callee had every
/// body of the module read again: 250 times over 199 bodies in one -Os
/// compile, 72 of them by the backend, which edits none.
#[test]
fn the_names_of_a_body_are_read_once_until_it_is_edited() {
    use crate::callgraph::{addressed, name_reads};
    let mut module = crate::parse::module(
        "@table = internal global ptr null
declare void @leaf()
declare void @other()
define void @one(ptr %p) {
  store ptr @leaf, ptr %p
  call void @other()
  ret void
}
define void @two(ptr %p) {
  store ptr @other, ptr %p
  ret void
}
",
    )
    .expect("parses");
    let asked = |module: &crate::Module| {
        let before = name_reads();
        let names: Vec<_> =
            addressed(module).into_iter().map(|id| module.global(id).name.owned().expect("a name")).collect();
        (names, name_reads() - before)
    };
    let names = |of: &[&str]| of.iter().map(|one| one.to_string()).collect::<Vec<_>>();
    assert_eq!(asked(&module), (names(&["leaf", "other"]), 4));
    assert_eq!(asked(&module), (names(&["leaf", "other"]), 0), "read again with nothing edited");
    let (_, one) = module.function_mut("one").expect("@one");
    let store = one.walk().map(|(_, inst)| inst).next().expect("the store");
    let crate::Operand::Constant(leaf) = one.instruction(store).operands[0] else { panic!("@leaf") };
    one.erase(store).expect("a store defines nothing");
    assert_eq!(asked(&module), (names(&["other"]), 1), "one body was edited");
    module.function_mut("two").expect("@two").1.personality = Some(leaf);
    assert_eq!(asked(&module), (names(&["leaf", "other"]), 1), "a personality is written past the log");
    let leaf = module.named("leaf").expect("@leaf");
    module.context.renumber_globals(&|_| Some(leaf));
    assert_eq!(asked(&module), (names(&["leaf"]), 4), "no body logs that the globals were renumbered");
}

/// Kept recursion is that of the module as it is after a cycle is broken, one
/// is made and a function of one goes.
#[test]
fn kept_recursion_follows_the_edits() {
    use crate::callgraph::{CallGraph, Recursive};
    let text = |calls: [&str; 5]| {
        let define = |(name, call): (&str, &str)| {
            let call = if call.is_empty() { String::new() } else { format!("  call void @{call}()\n") };
            format!("define void @{name}() {{\n{call}  ret void\n}}\n")
        };
        ["a", "b", "c", "d", "e"].into_iter().zip(calls).map(define).collect::<String>()
    };
    let mut module = parse::module(&text(["b", "a", "c", "a", "d"])).expect("parses");
    let mut kept = Recursive::default();
    let mut found = |module: &crate::Module| {
        let graph = CallGraph::new(module);
        let whole = module.functions().map(|(id, _, _)| id).filter(|&id| graph.recursive(id)).collect();
        assert_eq!(kept.of(module), &whole);
        let name = |id: &crate::context::GlobalId| module.global(*id).name.as_deref().unwrap_or_default().to_owned();
        whole.iter().map(name).collect::<String>()
    };
    assert_eq!(found(&module), "abc");
    let (_, b) = module.function_mut("b").expect("@b");
    let call = b.walk().next().expect("a call").1;
    b.erase(call).expect("nothing reads it");
    assert_eq!(found(&module), "c", "@b calls @a no more");
    let callee_of = |module: &mut crate::Module, name: &str| {
        let function = module.function_mut(name).expect("defined").1;
        let call = function.walk().next().expect("a call").1;
        (call, *function.instruction(call).operands.last().expect("a callee"))
    };
    let (_, d) = callee_of(&mut module, "e");
    let (call, _) = callee_of(&mut module, "a");
    module.function_mut("a").expect("@a").1.set_operand(call, 0, d);
    assert_eq!(found(&module), "acd", "@a calls @d, which calls @a");
    module.function_mut("d").expect("@d").1.delete_body();
    assert_eq!(found(&module), "c", "@d has no body");
}
