//! A routine `SimplifyLibCalls` declares is as informed as the pin's
//! `emitLibCall` makes it (`inferNonMandatoryLibFuncAttrs`).

use llrm_mir::libfunc::Routine;

use super::SimplifyLibCalls;
use crate::testing::parsed;

const SAME: &str = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"

declare i32 @memcmp(ptr, ptr, i64)

define i1 @same(ptr %a, ptr %b, i64 %n) {
b0:
  %r = call i32 @memcmp(ptr %a, ptr %b, i64 %n)
  %c = icmp eq i32 %r, 0
  ret i1 %c
}
";

fn simplified() -> llrm_mir::module::Module {
    let mut module = parsed(SAME);
    let routines = vec![Routine { standard: "bcmp", symbol: "bcmp".into(), calling_convention: 0 }];
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SimplifyLibCalls::with_routines(routines));
    manager.run_module(&mut module, std::rc::Rc::new(llrm_mir::target::Neutral)).unwrap();
    module
}

/// `memcmp(a, b, n) == 0` became `bcmp`, declared with `nounwind` alone: the
/// pin's declaration is `readonly`, `argmemonly`, `nocapture` on both
/// pointers. `GlobalsModRef` knew nothing of the new routine and dropped the
/// caller `@same` to no summary, which `LLRM_CHECK_STALE` saw as a held record
/// the module no longer covers in 8 QB units (image.c, indent.c, source.c...).
#[test]
fn a_bcmp_made_from_memcmp_is_declared_with_the_attributes_the_library_states() {
    let module = simplified();
    let text = llrm_mir::print::module(&module);
    let declaration =
        text.lines().find(|line| line.starts_with("declare") && line.contains("@bcmp(")).expect("@bcmp is declared");
    assert!(declaration.contains("memory(argmem: read)"), "{text}");
    assert!(declaration.contains("nocapture"), "{text}");
    let info = llrm_analysis::globalsmodref::compute(&module);
    let at = module.globals.iter().position(|one| one.name.as_deref() == Some("same")).expect("@same");
    let same = llrm_mir::context::GlobalId(at as u32);
    let found = info.function_info(same).expect("@same keeps a summary");
    assert!(!found.may_read_any_global(), "{text}");
}
