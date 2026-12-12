use llrm_mir::{module::Module, parse};

use super::lowered;

fn after(text: &str) -> String {
    let mut module: Module = parse::module(text).unwrap();
    lowered(&mut module).unwrap();
    assert_eq!(llrm_mir::verify::verify(&module), Vec::<String>::new());
    llrm_mir::print::module(&module)
}

/// A target with no atomics (wasm without the feature) runs `LowerAtomicPass`:
/// wasm's selector has no atomic nodes, so the atomics stayed and selection
/// refused them. The fence stays for the selector's compiler barrier: erased,
/// a load moved across it.
#[test]
fn a_load_and_a_store_are_plain_and_a_fence_stays() {
    let after = after(
        "target datalayout = \"e-p:32:32\"\n@flag = global i32 0\ndefine i32 @f(i32 %v) {\n  store atomic i32 %v, ptr @flag release, align 4\n  fence seq_cst\n  %a = load atomic i32, ptr @flag acquire, align 4\n  ret i32 %a\n}\n",
    );
    assert!(after.contains("store i32 %v, ptr @flag, align 4"), "{after}");
    assert!(after.contains("load i32, ptr @flag, align 4"), "{after}");
    assert!(after.contains("fence seq_cst"), "{after}");
}

/// A read-modify-write and a compare-exchange were refused (`` `rmwadd` is not
/// lowered without atomics yet ``). The pin's `lowerAtomicRMWInst` keeps the
/// volatile on both accesses.
#[test]
fn a_read_modify_write_is_a_load_an_operation_and_a_store() {
    let after = after(
        "target datalayout = \"e-p:32:32\"\n@flag = global i32 0\ndefine i32 @f(i32 %v, i32 %e) {\n  %a = atomicrmw volatile add ptr @flag, i32 %v seq_cst\n  %p = cmpxchg ptr @flag, i32 %e, i32 %v seq_cst seq_cst\n  %b = extractvalue { i32, i1 } %p, 0\n  %r = add i32 %a, %b\n  ret i32 %r\n}\n",
    );
    for line in
        ["load volatile i32, ptr @flag", "store volatile i32", "icmp eq i32", "select i1", "insertvalue { i32, i1 }"]
    {
        assert!(after.contains(line), "{line}: {after}");
    }
    assert!(!after.contains("atomicrmw") && !after.contains("cmpxchg "), "{after}");
}
