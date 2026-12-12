//! An atomic access's address was made in the block before and held across the
//! edge (`lea r15, [rbp+12]` live through the loop of synth.c `render`, and the
//! spills that came of it): the pass saw the hidden atomic call, not an access.

use super::CgpAddr;
use crate::testing::{parsed, printed};

const HEAD: &str = "declare void @use(i16)\n\ntarget datalayout = \"e-p:16:16-p1:32:16:16:16-p2:16:16-i32:16-i64:16-f80:16-n8:16:32\"\n\n";

/// `body` (an access of `%p`, made in `b0`, where `kept` reads it too) through
/// the pass: the text after.
fn sunk_with(
    kept: &str,
    body: &str,
) -> String {
    let mut module = parsed(&format!(
        "{HEAD}define i32 @f(ptr %a, i16 %i) {{\nb0:\n  %p = getelementptr i32, ptr %a, i16 %i\n{kept}  br label %b1\n\nb1:\n{body}  ret i32 0\n}}\n"
    ));
    llrm_mir::atomic::hidden(&mut module).unwrap();
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(CgpAddr);
    manager.run_module(&mut module, std::rc::Rc::new(llrm_x86_m16::Dos::default())).unwrap();
    printed(&module)
}

fn sunk(body: &str) -> String {
    sunk_with("", body)
}

fn made_where_used(body: &str) {
    let after = sunk(body);
    let (entry, rest) = after.split_once("b1:").expect("a second block");
    assert!(!entry.contains("getelementptr"), "the address is still made in b0: {after}");
    assert!(rest.contains("getelementptr"), "{after}");
}

#[test]
fn an_atomic_load_takes_its_address_made_in_its_own_block() {
    made_where_used("  %v = load atomic i32, ptr %p monotonic, align 4\n");
}

#[test]
fn an_atomic_store_takes_its_address_made_in_its_own_block() {
    made_where_used("  store atomic i32 1, ptr %p monotonic, align 4\n");
}

#[test]
fn an_atomic_rmw_takes_its_address_made_in_its_own_block() {
    made_where_used("  %v = atomicrmw add ptr %p, i32 1 monotonic, align 4\n");
}

#[test]
fn a_cmpxchg_takes_its_address_made_in_its_own_block() {
    made_where_used("  %v = cmpxchg ptr %p, i32 0, i32 1 monotonic monotonic, align 4\n");
}

/// An address read by something that is not an access stays made in its own
/// block, whatever the access: the atomic load is no different from a plain
/// one.
#[test]
fn an_atomic_load_of_an_address_read_elsewhere_keeps_the_address_as_a_plain_load_does() {
    let kept = "  %n = ptrtoint ptr %p to i16\n  call void @use(i16 %n)\n";
    let held = |body: &str| sunk_with(kept, body).split_once("b1:").unwrap().0.contains("getelementptr");
    let plain = held("  %v = load i32, ptr %p, align 4\n");
    assert!(plain, "the premise: a plain load keeps an address read elsewhere");
    assert_eq!(held("  %v = load atomic i32, ptr %p monotonic, align 4\n"), plain);
}
