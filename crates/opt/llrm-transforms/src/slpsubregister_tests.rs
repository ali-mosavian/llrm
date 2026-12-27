//! SLP on x86-64's cost model, against the pin (clang -O3): a gather of two
//! i32 values is a `<2 x i32>` insert, which had no price, so the tree was
//! "not priced" and dropped.

use std::rc::Rc;

use crate::slpvectorize::SlpVectorize;
use crate::testing::parsed;

/// x86-64's cost model over a machine that states nothing else.
struct X86Costs(Rc<llrm_x86::tti::X86>);

impl llrm_mir::target::Machine for X86Costs {
    fn tti(&self) -> Option<Rc<dyn llrm_mir::tti::Tti>> {
        Some(self.0.clone())
    }

    fn has_vector_mir(&self) -> bool {
        true
    }

    fn spaces(&self) -> llrm_mir::spaces::Spaces {
        llrm_mir::target::Neutral.spaces()
    }

    fn foreign_span(
        &self,
        a: (i64, i64),
        b: (i64, i64),
        c: i64,
    ) -> Option<(i64, i64)> {
        llrm_mir::target::Neutral.foreign_span(a, b, c)
    }

    fn costs(&self) -> llrm_mir::target::OperationCosts {
        llrm_mir::target::Neutral.costs()
    }

    fn registers(&self) -> i64 {
        llrm_mir::target::Neutral.registers()
    }

    fn call_registers(&self) -> i64 {
        llrm_mir::target::Neutral.call_registers()
    }

    fn address_forms(&self) -> Vec<llrm_mir::target::AddressForm> {
        llrm_mir::target::Neutral.address_forms()
    }
}

fn run(source: &str) -> String {
    let mut module = parsed(source);
    let tuning = llrm_mir::target::Tuning { vector_float_costs: true, ..llrm_mir::target::Tuning::PIN };
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap().with_tuning(tuning);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager.run_module(&mut module, Rc::new(X86Costs(Rc::new(tti)))).unwrap();
    crate::testing::printed(&module)
}

const HEAD: &str =
    "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";

/// `o->r = o->p + k; o->s = o->q + k;`: the pin makes "Stores SLP vectorized
/// with cost -1 and with tree size 4" (a `<2 x i32>` load, splat of `k`, add
/// and store). Ours left all four scalar ("entry Gather x2: not priced").
#[test]
fn two_i32_stores_of_a_sum_with_a_splat_become_one_vector_store() {
    let text = run(&format!(
        "{HEAD}define void @g(ptr %o, i32 %k) {{\nentry:\n  \
%a = load i32, ptr %o, align 4\n  %s = add i32 %a, %k\n  %r = getelementptr inbounds i8, ptr %o, i64 8\n  \
store i32 %s, ptr %r, align 4\n  %q = getelementptr inbounds i8, ptr %o, i64 4\n  %b = load i32, ptr %q, align 4\n  \
%t = add i32 %b, %k\n  %w = getelementptr inbounds i8, ptr %o, i64 12\n  store i32 %t, ptr %w, align 4\n  ret void\n}}\n"
    ));
    assert!(text.contains("load <2 x i32>"), "{text}");
    assert!(text.contains("store <2 x i32>"), "{text}");
    assert_eq!(text.matches("store i32").count(), 0, "{text}");
}

fn copy_pair(
    ty: &str,
    size: u32,
) -> String {
    format!(
        "{HEAD}define void @c(ptr %o) {{\nentry:\n  %a = load {ty}, ptr %o, align {size}\n  %r = getelementptr inbounds i8, ptr %o, i64 64\n  \
store {ty} %a, ptr %r, align {size}\n  %q = getelementptr inbounds i8, ptr %o, i64 {size}\n  %b = load {ty}, ptr %q, align {size}\n  \
%w = getelementptr inbounds i8, ptr %o, i64 {}\n  store {ty} %b, ptr %w, align {size}\n  ret void\n}}\n",
        64 + size
    )
}

/// The pin refuses a store chain of two bytes ("Vectorization infeasible as
/// MaxVF (2) < MinVF (4)", `getStoreMinimumVF`); ours floored every chain at 2
/// and made a `<2 x i8>` load and store (a QB module, +32 B -O3).
#[test]
fn a_pair_of_byte_copies_stays_scalar() {
    let text = run(&copy_pair("i8", 1));
    assert!(!text.contains("<2 x i8>"), "{text}");
}

/// Pairs of 16-bit lanes are vectorized (pin: "Found cost = -2 for VF=2").
#[test]
fn a_pair_of_halfword_copies_becomes_one_vector_copy() {
    let text = run(&copy_pair("i16", 2));
    assert!(text.contains("store <2 x i16>"), "{text}");
}

/// Two sums inserted in a vector of eight: the shuffle that widens their pair
/// numbered the six lanes the pair lacks 2 to 7, where the pin's has poison;
/// four of them are lanes of neither input, and instruction selection failed.
#[test]
fn a_pair_inserted_in_a_wider_vector_leaves_the_other_lanes_poison() {
    let text = run(include_str!("../tests/slp/insert_in_wider_vector.ll"));
    let poison = ", i32 poison".repeat(6);
    assert!(text.contains(&format!("<8 x i32> <i32 0, i32 1{poison}>")), "{text}");
}
