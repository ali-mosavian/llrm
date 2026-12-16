use std::rc::Rc;

use llrm_mir::callgraph::body_reads;
use llrm_mir::context::GlobalId;
use llrm_mir::datalayout::DataLayout;
use llrm_mir::passes::ModuleAnalyses;
use llrm_mir::target::{Machine, Neutral};

use crate::argpromotion::{PromotionIndex, promoted_indexed};
use crate::testing::parsed;

const PROMOTING: usize = 6;

/// `PROMOTING` internal readers of a pointer parameter, each called by its own
/// caller: every one is a component of its own with a promotion.
fn module_text() -> String {
    let mut text = llrm_analysis::testing::DOS.to_string();
    for at in 0..PROMOTING {
        text += &format!(
            "define internal i16 @get{at}(ptr nocapture readonly noalias dereferenceable(2) %p) {{
b0:
  %v = load i16, ptr %p
  ret i16 %v
}}
define i16 @top{at}(ptr %q) {{
b0:
  %r = call i16 @get{at}(ptr %q)
  ret i16 %r
}}
define i16 @other{at}(ptr %q) {{
b0:
  %r = call i16 @get{at}(ptr %q)
  ret i16 %r
}}
"
        );
    }
    text
}

/// Each component's promotion read every body of the module again, so the
/// bodies read grew with components times functions (exec.c: 35 rebuilds of
/// 135 Minstr). Held in an index brought up to date from the log of edits, a
/// body is read once and again only for each edit.
#[test]
fn promoting_components_read_each_body_once_and_each_edit_again() {
    let mut module = parsed(&module_text());
    let layout = DataLayout::parse(module.datalayout.as_deref().expect("a layout")).expect("parses");
    let costs = llrm_x86_m16::Dos::default().costs();
    let mut analyses = ModuleAnalyses::of(&module, Rc::new(Neutral));
    let mut index = PromotionIndex::default();
    let defined = module.functions().filter(|(_, _, function)| !function.is_declaration()).count();
    let before = body_reads();
    let mut edits = 0;
    for at in 0..PROMOTING {
        let id = GlobalId(
            module.globals.iter().position(|g| g.name.as_deref() == Some(&format!("get{at}"))).unwrap() as u32
        );
        let changed = promoted_indexed(&mut module, &layout, &costs, false, Some(&[id]), &mut index, Some(&analyses));
        assert!(!changed.is_empty(), "get{at} was not promoted");
        for one in changed {
            analyses.changed(one);
            edits += 1;
        }
    }
    let read = body_reads() - before;
    // The first ask reads every body; each later one the bodies edited since.
    assert!(read <= defined + edits, "bodies read: {read}, for {defined} functions and {edits} edits");
}

/// A body held in the index that an edit did not reach would hide a call from
/// the next component: the index brought up to date must be what reading
/// every body afresh gives.
#[test]
fn the_index_brought_up_to_date_is_the_index_read_afresh() {
    let mut module = parsed(&module_text());
    let layout = DataLayout::parse(module.datalayout.as_deref().expect("a layout")).expect("parses");
    let costs = llrm_x86_m16::Dos::default().costs();
    let mut analyses = ModuleAnalyses::of(&module, Rc::new(Neutral));
    let mut index = PromotionIndex::default();
    for at in 0..PROMOTING {
        let id = GlobalId(
            module.globals.iter().position(|g| g.name.as_deref() == Some(&format!("get{at}"))).unwrap() as u32
        );
        for one in promoted_indexed(&mut module, &layout, &costs, false, Some(&[id]), &mut index, Some(&analyses)) {
            analyses.changed(one);
        }
        assert!(index.agrees_with_afresh(&module), "after get{at}");
    }
}
