use super::{ENTRIES, KEPT, NAMED, WRITES, about, listed, restate, state};
use crate::{parse, print};

const MODULE: &str = "@cell = external global i16

declare void @routine() addrspace(1)

define internal void @main() addrspace(1) {
b0:
  ret void
}
";

/// What is stated is in the module's text: a saved module reads back with it.
#[test]
fn what_is_stated_reads_back() {
    let mut module = parse::module(MODULE).expect("parses");
    let [cell, main] = ["cell", "main"].map(|name| module.named(name).expect("declared"));
    state(&mut module, ENTRIES, [vec![main]]);
    state(&mut module, KEPT, []);
    let text = print::module(&module);
    assert!(text.contains("!llrm.entries = !{!0}\n") && !text.contains(KEPT), "{text}");
    let read = parse::module(&text).expect("reads back");
    assert_eq!(about(&read, ENTRIES), [main].into());
    assert!(!about(&read, ENTRIES).contains(&cell));
}

/// The runtime's promises stood beside the module, so its text alone lost
/// them. What the module has no use for stays out.
#[test]
fn a_module_takes_what_the_runtime_states_of_its_globals() {
    let runtime = parse::module(
        "@cell = external global i16
@other = external global i16

declare void @routine() addrspace(1)
declare void @unused() addrspace(1)

!llrm.named = !{!0, !1}
!llrm.writes = !{!2, !3}
!0 = !{ptr @other}
!1 = !{ptr @cell}
!2 = !{ptr addrspace(1) @unused, ptr @cell}
!3 = !{ptr addrspace(1) @routine, ptr @other, ptr @cell}
",
    )
    .expect("parses");
    let mut module = parse::module(MODULE).expect("parses");
    let [cell, routine] = ["cell", "routine"].map(|name| module.named(name).expect("declared"));
    restate(&mut module, &runtime);
    assert_eq!(about(&module, NAMED), [cell].into());
    assert_eq!(listed(&module, WRITES), [(Some(routine), [cell].into())]);
}
