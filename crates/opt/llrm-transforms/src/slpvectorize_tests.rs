//! `SlpVectorize` on the arm64 cost model, against the pin
//! (`opt -mtriple=aarch64 -passes=slp-vectorizer`).

use super::SlpVectorize;
use crate::testing::parsed;

fn run(source: &str) -> String {
    let mut module = parsed(source);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager
        .run_module(
            &mut module,
            std::rc::Rc::new(llrm_arm64::machine::Arm64Machine { platform: llrm_arm64::machine::Platform::Linux }),
        )
        .unwrap();
    let text = crate::testing::printed(&module);
    assert_eq!(llrm_mir::verify::verify(&module), Vec::<String>::new(), "{text}");
    text
}

const CONST_STORES: &str = include_str!("../tests/slp/const_stores80.ll");

/// bench/scroll -O3 kept 80 `store i16 1824` scalar (`stp x,x` after DAG
/// merging, +0.18% clocks); the pin makes ten `store <8 x i16> splat (i16
/// 1824)` (the printer here spells the splat out).
#[test]
fn eighty_constant_stores_become_ten_vector_stores() {
    let text = run(CONST_STORES);
    let splat = format!("store <8 x i16> <{}>", vec!["i16 1824"; 8].join(", "));
    assert_eq!(text.matches(&splat).count(), 10, "{text}");
    assert_eq!(text.matches("store i16").count(), 0, "{text}");
}

const TILE: &str = include_str!("../tests/slp/tile_reduction.ll");

/// bench/tile -O3 (arm64) summed 40 `sext i16` loads of a row as 40 scalar
/// loads and adds; the pin makes a `<32 x i16>` and an `<8 x i16>` load, the
/// second added into the low lanes of the first, and one
/// `llvm.vector.reduce.add.v32i64`.
#[test]
fn forty_sign_extended_loads_summed_become_two_vector_loads_and_one_reduction() {
    let text = run(TILE);
    assert!(text.contains("load <32 x i16>"), "{text}");
    assert!(text.contains("load <8 x i16>"), "{text}");
    assert!(text.contains("@llvm.vector.reduce.add.v32i64"), "{text}");
    assert_eq!(text.matches("load i16").count(), 0, "{text}");
    // The pin's `removeInstructionsAndOperands`: the loads' addresses go too.
    assert_eq!(text.matches("getelementptr").count(), 3, "{text}");
    // The 40 values: one `rdx.op` of the eight lanes, and the phi's `op.rdx`.
    assert_eq!(text.matches("add <8 x i64>").count(), 1, "{text}");
    assert_eq!(text.matches("add i64 %rdx, %3").count(), 1, "{text}");
}

/// jpeg_fixed/jpeg_single -Os: SLP made `store <2 x i8> <66, 77>` (a bitmap
/// magic) that llc refuses (`vector with no register class`); a vector under
/// 64 bits is not priced, so the stores stay scalar.
#[test]
fn constant_stores_that_make_less_than_a_d_register_stay_scalar() {
    let text = run(
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
@bmp = global [4 x i8] zeroinitializer\n\
define void @f() {\nentry:\n  store i8 66, ptr @bmp, align 1\n  store i8 77, ptr getelementptr inbounds (i8, ptr @bmp, i64 1), align 1\n  \
store i16 1, ptr getelementptr inbounds (i8, ptr @bmp, i64 2), align 2\n  ret void\n}\n",
    );
    assert_eq!(text.matches("x i8>").count() + text.matches("x i16>").count(), 0, "{text}");
}

const INTERLEAVED: &str = include_str!("../tests/slp/interleaved_object_stores.ll");

/// matmul -O2 (arm64): the stores of `a` and of `b` alternate, and ours took
/// any store between a window's own as a dependence, so `a` got four-lane
/// windows and `b` stayed scalar (943 executed instructions against clang's
/// 840); the pin's scheduler orders stores to different objects freely and
/// makes one `<8 x i16>` store of each.
#[test]
fn stores_to_another_object_between_a_window_do_not_split_it() {
    let text = run(INTERLEAVED);
    assert_eq!(text.matches("store <8 x i16>").count(), 2, "{text}");
    assert_eq!(text.matches("store i16").count(), 0, "{text}");
}

/// x86 takes the SLP vectorizer's store chains too: the machine of the
/// loop-vectorizer's x86 tests, with an SSE2 target's costs.
struct X86At(std::rc::Rc<llrm_x86::tti::X86>);

impl llrm_mir::target::Machine for X86At {
    fn has_vector_mir(&self) -> bool {
        true
    }

    fn tti(&self) -> Option<std::rc::Rc<dyn llrm_mir::tti::Tti>> {
        Some(self.0.clone())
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

/// fill_nest -O3 (x86_64): the 64 stores of `t[y][x] = 4660` a row holds (the
/// inner loop unrolled) stayed 64 scalar stores, 16 `mov qword` a trip after
/// the DAG's merging, while the pin's SLP makes eight `store <8 x i16> splat
/// (i16 4660)`: `words` ran a scalar loop of 4,096 stores and the nest cost the
/// 450 threshold its bytes (4,193 executed against clang 20's 3,681).
#[test]
fn constant_stores_become_vector_stores_on_x86_64() {
    use llrm_mir::tti::Tti as _;
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap();
    assert!(tti.vector_values(), "x86-64 holds SSE2 vectors");
    let mut module = parsed(CONST_STORES);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
    let text = crate::testing::printed(&module);
    let splat = format!("store <8 x i16> <{}>", vec!["i16 1824"; 8].join(", "));
    assert_eq!(text.matches(&splat).count(), 10, "{text}");
    assert_eq!(text.matches("store i16").count(), 0, "{text}");
}

/// Constant stores and summed loads written with no `align`: the vector store
/// and load carried none either, which reads as the vector's own 16 bytes
/// (`movaps` through an 8-aligned global: a segfault on m64 huffman_decode
/// -O3). The pin writes `StoreInst::getAlign` and `LoadInst::getAlign`, the ABI
/// alignment of the scalar: 2.
#[test]
fn a_vector_access_made_of_scalars_with_no_align_takes_the_scalars_abi_alignment() {
    let stores = run(&CONST_STORES.replace(", align 2", ""));
    assert!(stores.contains("store <8 x i16> <") && !stores.contains("store i16"), "{stores}");
    assert!(
        stores.lines().filter(|line| line.contains("store <8 x i16>")).all(|line| line.ends_with(", align 2")),
        "{stores}"
    );
    let loads = run(&TILE.replace(", align 2", ""));
    assert!(loads.contains("load <32 x i16>, ptr") && !loads.contains("load i16"), "{loads}");
    assert!(loads.lines().filter(|line| line.contains("load <")).all(|line| line.contains(", align 2")), "{loads}");
}

/// huffman_decode m64 -O3 stored `<0, 0, 2, 5>` as `xorps; movups`: a window
/// whose first lane is zero became a zero vector, whatever the other lanes
/// held, and `valptr[1][3..5]` read 0 instead of 2 and 5 (a wrong value).
#[test]
fn a_constant_window_that_starts_with_zero_keeps_its_other_lanes() {
    let text = run("@g = global [8 x i32] zeroinitializer, align 16
define void @f() {
  store i32 0, ptr getelementptr inbounds nuw (i8, ptr @g, i64 8), align 4
  store i32 0, ptr getelementptr inbounds nuw (i8, ptr @g, i64 12), align 4
  store i32 2, ptr getelementptr inbounds nuw (i8, ptr @g, i64 16), align 4
  store i32 5, ptr getelementptr inbounds nuw (i8, ptr @g, i64 20), align 4
  ret void
}
");
    assert!(text.contains("store <4 x i32> <i32 0, i32 0, i32 2, i32 5>"), "{text}");
}

const NBODY_PHIS: &str = include_str!("../tests/slp/nbody_phis.ll");

/// bench/nbody -O2/-O3 (arm64) kept 16 loop-carried doubles as scalar phis
/// (16,441 instructions; clang 12,845): the pin seeds the SLP vectorizer with
/// the loop's phis and makes `<2 x double>` phis of them.
#[test]
fn loop_carried_doubles_become_vector_phis() {
    let text = run(NBODY_PHIS);
    assert!(text.matches("phi <2 x double>").count() >= 3, "{text}");
    // The fourth, from the `insertelement` chain that builds a vector.
    assert_eq!(text.matches("phi <2 x double>").count(), 4, "{text}");
}

/// `NBODY_PHIS` with `pad` instructions no tree reads between its phis and its
/// first lane.
fn nbody_phis_padded(pad: usize) -> String {
    let mut lines: Vec<String> = NBODY_PHIS.lines().map(str::to_owned).collect();
    let at = lines.iter().rposition(|line| line.contains("= phi i16")).expect("the loop's last phi") + 1;
    let padding = (0..pad).map(|k| format!("  %pad{k} = add i16 %.042, {}", k + 1));
    lines.splice(at..at, padding);
    lines.join("\n")
}

/// `NBODY_PHIS` with the loop's lanes in a second block: the phis stay in the
/// header, which jumps to `%body`, and the back edge comes from `%body`.
fn nbody_phis_two_blocks() -> String {
    let mut lines: Vec<String> = NBODY_PHIS.lines().map(str::to_owned).collect();
    let at = lines.iter().rposition(|line| line.contains("= phi i16")).expect("the loop's last phi") + 1;
    for line in lines.iter_mut().filter(|line| line.contains("= phi")) {
        *line = line.replace("%._crit_edge.3 ]", "%body ]");
    }
    lines.splice(at..at, ["  br label %body".to_owned(), "body:".to_owned()]);
    lines.join("\n")
}

/// A loop whose phis' trees stand in the block after the header kept its
/// sixteen scalar phis: the
/// trees were declined for a bundle outside the phis' block, where
/// `BlockScheduling` schedules the region of each bundle's own block.
#[test]
fn loop_carried_doubles_become_vector_phis_when_the_loop_is_two_blocks() {
    let text = run(&nbody_phis_two_blocks());
    // The pin makes six (`llvm-build-assert-a64/bin/opt
    // -mtriple=aarch64-linux-gnu -passes=slp-vectorizer -S`, source
    // d1106deb71cc); this pass makes four. Not yet the pin's count.
    assert_eq!(text.matches("phi <2 x double>").count(), 4, "{text}");
}

/// fcmp_all -O2 (x86_64): every phi tree was checked for a cycle of bundles
/// over the whole block, 84 checks of a 1,032-instruction block for the 12
/// grids, 5,691 M instructions of `slp` for the 48 (clang's whole compile 1,540
/// M), four times the cost for twice the block. `BlockScheduling` only
/// schedules the region the bundles span.
#[test]
fn a_phi_trees_cycle_check_looks_at_the_region_of_its_bundles_not_the_block() {
    let nodes = |text: &str| {
        crate::slpschedule::REGION_NODES.with(|count| count.set(0));
        let out = run(text);
        assert_eq!(out.matches("phi <2 x double>").count(), 4, "premise: the phis are vectorized\n{out}");
        crate::slpschedule::REGION_NODES.with(std::cell::Cell::get)
    };
    let (bare, padded) = (nodes(NBODY_PHIS), nodes(&nbody_phis_padded(400)));
    assert!(bare > 0, "premise: the check ran");
    assert_eq!(padded, bare, "400 instructions before the first lane are not in the region");
}

/// `fmul a[i], k` in one lane and `fmul k, a[i+1]` in the next kept two
/// gathers (the operands stood as written): `VLOperands::reorder` puts the
/// loads in one column and the splat `k` in the other.
#[test]
fn commutative_lanes_with_swapped_operands_are_put_in_one_order() {
    let text = run(
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
define void @f(ptr %d, ptr %a, double %k) {\n\
  %a1 = getelementptr double, ptr %a, i64 1\n\
  %x0 = load double, ptr %a, align 8\n\
  %x1 = load double, ptr %a1, align 8\n\
  %m0 = fmul double %x0, %k\n\
  %m1 = fmul double %k, %x1\n\
  %d1 = getelementptr double, ptr %d, i64 1\n\
  store double %m0, ptr %d, align 8\n\
  store double %m1, ptr %d1, align 8\n\
  ret void\n\
}\n",
    );
    assert!(text.contains("load <2 x double>"), "{text}");
    assert!(text.contains("fmul <2 x double>"), "{text}");
    assert!(!text.contains("fmul double"), "{text}");
}

/// Four loop-carried floats, each stepped by the next one's difference with a
/// loaded constant, stayed four scalar phis: the operand of the `fsub`s is the
/// phis themselves in another order, which the tree took for a scalar the
/// tree makes as a vector, read as a gather lane (nbody_single m64 -O3: 18 phi
/// trees dropped). The pin reads them as a shuffle of the vector phi
/// (`isGatherShuffledEntry`).
#[test]
fn a_phi_tree_reads_its_own_phis_in_another_order_through_a_shuffle() {
    let text = run(
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
define float @f(ptr %k, i32 %n) {\n\
entry:\n\
  br label %loop\n\
loop:\n\
  %p0 = phi float [ 0.0, %entry ], [ %n0, %loop ]\n\
  %p1 = phi float [ 1.0, %entry ], [ %n1, %loop ]\n\
  %p2 = phi float [ 2.0, %entry ], [ %n2, %loop ]\n\
  %p3 = phi float [ 3.0, %entry ], [ %n3, %loop ]\n\
  %i = phi i32 [ 0, %entry ], [ %i1, %loop ]\n\
  %k1 = getelementptr float, ptr %k, i64 1\n\
  %k2 = getelementptr float, ptr %k, i64 2\n\
  %k3 = getelementptr float, ptr %k, i64 3\n\
  %c0 = load float, ptr %k, align 4\n\
  %c1 = load float, ptr %k1, align 4\n\
  %c2 = load float, ptr %k2, align 4\n\
  %c3 = load float, ptr %k3, align 4\n\
  %d0 = fsub float %p1, %c0\n\
  %d1 = fsub float %p0, %c1\n\
  %d2 = fsub float %p3, %c2\n\
  %d3 = fsub float %p2, %c3\n\
  %n0 = fadd float %p0, %d0\n\
  %n1 = fadd float %p1, %d1\n\
  %n2 = fadd float %p2, %d2\n\
  %n3 = fadd float %p3, %d3\n\
  %i1 = add i32 %i, 1\n\
  %done = icmp eq i32 %i1, %n\n\
  br i1 %done, label %exit, label %loop\n\
exit:\n\
  %s0 = fadd float %n0, %n1\n\
  %s1 = fadd float %n2, %n3\n\
  %s = fadd float %s0, %s1\n\
  ret float %s\n\
}\n",
    );
    assert!(text.contains("phi <4 x float>"), "{text}");
    assert!(text.contains("shufflevector"), "{text}");
}

/// As above, with two of the lanes other scalars: a gather of two of the
/// tree's own phis and two arguments stayed scalar (nbody_single m64 -O3: 8
/// phi trees dropped on one). The pin extracts the phis' lanes and inserts
/// them with the rest.
#[test]
fn a_phi_tree_reads_some_of_its_own_phis_among_other_scalars() {
    let text = run(
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
define float @f(ptr %k, i32 %n, float %a, float %b) {\n\
entry:\n\
  br label %loop\n\
loop:\n\
  %p0 = phi float [ 0.0, %entry ], [ %n0, %loop ]\n\
  %p1 = phi float [ 1.0, %entry ], [ %n1, %loop ]\n\
  %p2 = phi float [ 2.0, %entry ], [ %n2, %loop ]\n\
  %p3 = phi float [ 3.0, %entry ], [ %n3, %loop ]\n\
  %i = phi i32 [ 0, %entry ], [ %i1, %loop ]\n\
  %k1 = getelementptr float, ptr %k, i64 1\n\
  %k2 = getelementptr float, ptr %k, i64 2\n\
  %k3 = getelementptr float, ptr %k, i64 3\n\
  %c0 = load float, ptr %k, align 4\n\
  %c1 = load float, ptr %k1, align 4\n\
  %c2 = load float, ptr %k2, align 4\n\
  %c3 = load float, ptr %k3, align 4\n\
  %d0 = fsub float %p1, %c0\n\
  %d1 = fsub float %a, %c1\n\
  %d2 = fsub float %p3, %c2\n\
  %d3 = fsub float %b, %c3\n\
  %e0 = fmul float %d0, %d0\n\
  %g0 = fmul float %e0, %e0\n\
  %n0 = fadd float %p0, %g0\n\
  %e1 = fmul float %d1, %d1\n\
  %g1 = fmul float %e1, %e1\n\
  %n1 = fadd float %p1, %g1\n\
  %e2 = fmul float %d2, %d2\n\
  %g2 = fmul float %e2, %e2\n\
  %n2 = fadd float %p2, %g2\n\
  %e3 = fmul float %d3, %d3\n\
  %g3 = fmul float %e3, %e3\n\
  %n3 = fadd float %p3, %g3\n\
  %i1 = add i32 %i, 1\n\
  %done = icmp eq i32 %i1, %n\n\
  br i1 %done, label %exit, label %loop\n\
exit:\n\
  %s0 = fadd float %n0, %n1\n\
  %s1 = fadd float %n2, %n3\n\
  %s = fadd float %s0, %s1\n\
  ret float %s\n\
}\n",
    );
    assert!(text.contains("phi <4 x float>"), "{text}");
    assert!(text.contains("extractelement <4 x float> %0"), "{text}");
}

/// `fadd (fdiv a), (fsub b)` in one lane and `fadd (fsub c), (fdiv d)` in the
/// next kept the swapped lane as written (two gathers per operand column): the
/// look-ahead score called any two binary operators the same opcode
/// (`discriminant` of `Opcode::Binary(_)`), so the `fsub` matched the `fdiv`
/// before it as well as the `fdiv` did (nbody_single m64 -O3: every lane pair
/// of the phi trees gathered, +46,006 instructions on clang).
/// `getSameOpcode` compares the operator: the `fdiv`s share a column.
#[test]
fn commutative_lanes_of_two_operators_put_each_operator_in_one_column() {
    let text = run(
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
define void @f(ptr %d, ptr %p, ptr %q, ptr %r, ptr %s) {\n\
  %p1 = getelementptr float, ptr %p, i64 1\n\
  %q1 = getelementptr float, ptr %q, i64 1\n\
  %r1 = getelementptr float, ptr %r, i64 1\n\
  %s1 = getelementptr float, ptr %s, i64 1\n\
  %d1 = getelementptr float, ptr %d, i64 1\n\
  %p0v = load float, ptr %p, align 4\n\
  %p1v = load float, ptr %p1, align 4\n\
  %q0v = load float, ptr %q, align 4\n\
  %q1v = load float, ptr %q1, align 4\n\
  %r0v = load float, ptr %r, align 4\n\
  %r1v = load float, ptr %r1, align 4\n\
  %s0v = load float, ptr %s, align 4\n\
  %s1v = load float, ptr %s1, align 4\n\
  %x0 = fdiv float %p0v, %q0v\n\
  %y0 = fsub float %r0v, %s0v\n\
  %x1 = fdiv float %p1v, %q1v\n\
  %y1 = fsub float %r1v, %s1v\n\
  %m0 = fadd float %x0, %y0\n\
  %m1 = fadd float %y1, %x1\n\
  store float %m0, ptr %d, align 4\n\
  store float %m1, ptr %d1, align 4\n\
  ret void\n\
}\n",
    );
    assert!(text.contains("fadd <2 x float>") && text.contains("store <2 x float>"), "{text}");
    assert!(!text.contains("extractelement"), "{text}");
}

/// A `<2 x double>` built by two `insertelement`s of `fdiv`s of loads stayed
/// two scalar loads, two `fdiv`s and two inserts: the buildvector is seeded
/// (`vectorizeInsertElementInst`) and becomes one vector `fdiv` of a vector
/// load.
#[test]
fn a_buildvector_of_divisions_becomes_a_vector_division() {
    let text = run(
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
define <2 x double> @f(ptr %a, ptr %b) {\n\
  %a1 = getelementptr double, ptr %a, i64 1\n\
  %b1 = getelementptr double, ptr %b, i64 1\n\
  %x0 = load double, ptr %a, align 8\n\
  %x1 = load double, ptr %a1, align 8\n\
  %y0 = load double, ptr %b, align 8\n\
  %y1 = load double, ptr %b1, align 8\n\
  %d0 = fdiv double %x0, %y0\n\
  %d1 = fdiv double %x1, %y1\n\
  %v0 = insertelement <2 x double> poison, double %d0, i64 0\n\
  %v1 = insertelement <2 x double> %v0, double %d1, i64 1\n\
  ret <2 x double> %v1\n\
}\n",
    );
    assert!(text.contains("fdiv <2 x double>"), "{text}");
    assert!(!text.contains("insertelement"), "{text}");
    assert!(!text.contains("fdiv double"), "{text}");
}

const FIELD_COPIES: &str = include_str!("../tests/slp/interleaved_field_copies.ll");

/// `y->a = x->a; y->b = x->b; ...` of one struct: each load stands after the
/// store before it, and the pin (`opt -passes=slp-vectorizer`) makes two
/// `<2 x i64>` copies, TBAA saying the fields are apart. arm64 kept 4 scalar
/// `ldr`/`str` pairs, where the pin has `ldr q`/`str q` (QuickrBasic
/// `dbug_eval` -Os: +100 B). A copy under one tag may read what it stored, and
/// stays.
#[test]
fn field_copies_one_load_after_each_store_become_vector_copies_where_tbaa_separates_them() {
    let text = run(FIELD_COPIES);
    let save = text.split("define void @save_same_tag").next().unwrap();
    assert_eq!(save.matches("load <2 x i64>").count(), 2, "{text}");
    assert_eq!(save.matches("load i64").count(), 0, "{text}");
    let same = text.split("define void @save_same_tag").nth(1).unwrap();
    assert_eq!(same.matches("load i64").count(), 2, "{same}");
}

const BUTTERFLY: &str = include_str!("../tests/slp/butterfly_seeds.ll");

/// stft_fixed -Os (arm64): four `sdiv x, 2` stored to four different arrays
/// stayed scalar (+60% modelled clocks against the pin's clang): no store
/// chain exists, the pin's `vectorizeOnceUsedSeeds` makes one `<4 x i64>`
/// `sdiv` of the four sums (`-Rpass`: cost -2, tree size 5).
#[test]
fn four_halvings_stored_to_four_arrays_are_one_vector_sdiv() {
    let text = run(BUTTERFLY);
    assert_eq!(text.matches("sdiv <4 x i64>").count(), 1, "{text}");
    assert_eq!(text.matches("sdiv i64").count(), 0, "{text}");
    assert_eq!(text.matches("extractelement <4 x i64>").count(), 4, "{text}");
}

const RDX_TREE: &str = include_str!("../tests/slp/rdx_tree_sdiv.ll");

/// jpeg_fixed (arm64): `s = 131584 + p[0]*181/512 + p[8]*c1/1024 + ...` stayed
/// a scalar chain of eight `sdiv`s; the pin's `tryToReduce` builds a tree over
/// the reduced values (`buildTree(VL, IgnoreList)`): the eight `sdiv`s become
/// one `sdiv <8 x i64>` by the non-uniform power-of-two divisors, their
/// dividends gathered from the scalar `mul`s, and one
/// `llvm.vector.reduce.add.v8i64` ("Vectorized horizontal reduction with cost
/// -4 and with tree size 5").
#[test]
fn a_reduction_of_sdivs_over_gathered_muls_becomes_a_vector_sdiv_and_one_reduction() {
    let text = run(RDX_TREE);
    assert!(text.contains("sdiv <8 x i64>"), "{text}");
    assert!(text.contains("@llvm.vector.reduce.add.v8i64"), "{text}");
    assert_eq!(text.matches("sdiv i64").count(), 1, "only the divide after the sum stays: {text}");
    assert_eq!(text.matches("load i64").count(), 8, "the loads stay scalar: {text}");
}

/// loop_interchange (arm64 -O2): a `trunc` of one value over four lanes was
/// priced 3, as four bulk inserts of `getScalarizationOverhead`; the pin
/// prices a splat one `getVectorInstrCost` insert into poison (free at lane
/// 0) and a broadcast: 1. The loop's x32 scale turned 2 extra into the
/// tree not made (+16 B). Four distinct values do pay every lane: 4 x 2.
#[test]
fn a_splat_gather_is_a_free_insert_and_a_broadcast_and_distinct_values_pay_each_lane() {
    use llrm_mir::module::{Operand, ValueId};
    use llrm_mir::tti::Ty;
    let tti = llrm_arm64::tti::AArch64::of_cpu("generic").unwrap();
    let value = |id| Operand::Value(ValueId(id));
    let cost = |lanes: &[Operand]| {
        crate::slpgather::gather_cost(&tti, llrm_mir::tti::CostKind::RecipThroughput, Ty::Int(16), lanes, &[])
    };
    assert_eq!(cost(&[value(1), value(1), value(1), value(1)]), Some(1));
    assert_eq!(cost(&[value(1), value(2), value(3), value(4)]), Some(8));
}

/// stft_fixed -Os (arm64): four distinct i64 lanes gathered at code size were
/// "not priced" (the target's overhead hook returned none), so no `optsize`
/// seed tree could be costed; the pin pays 1 a lane (`VecInstCost`).
#[test]
fn an_integer_gather_at_code_size_pays_one_a_lane() {
    use llrm_mir::module::{Operand, ValueId};
    use llrm_mir::tti::{CostKind, Ty};
    let tti = llrm_arm64::tti::AArch64::of_cpu("generic").unwrap();
    let lanes: Vec<_> = (1..=4).map(|id| Operand::Value(ValueId(id))).collect();
    assert_eq!(crate::slpgather::gather_cost(&tti, CostKind::CodeSize, Ty::Int(64), &lanes, &[]), Some(4));
}

/// jpeg_fixed -O2 (arm64): every seed attempt made its own scalar-evolution
/// session (dominators, loops, expressions of the whole function), +22%
/// compile instructions over 101 attempts. One session serves the attempts
/// until a tree is emitted: the butterfly's four-seed window and its single
/// emit take at most two.
#[test]
fn seed_attempts_share_one_scalar_evolution_session_until_a_tree_is_emitted() {
    let before = llrm_analysis::scev::analysis::sessions_made();
    run(BUTTERFLY);
    let made = llrm_analysis::scev::analysis::sessions_made() - before;
    assert!(made <= 3, "{made} sessions");
}

/// A function of several blocks, each with two phis that do not pay: every
/// block made its own scalar-evolution session (dominators and loops of the
/// whole function; synth.c made 544 for 0.42 G of its 24 G Ir compile). One
/// serves the function until a tree is emitted.
#[test]
fn the_blocks_of_a_function_share_one_scalar_evolution_session_until_a_tree_is_emitted() {
    let mut text = String::from("define i32 @f(i1 %c, i32 %a, i32 %b, i32 %d, i32 %e2) {\nstart:\n  br label %t0\n");
    let blocks = 6;
    for at in 0..blocks {
        text.push_str(&format!(
            "t{at}:\n  br i1 %c, label %l{at}, label %r{at}\nl{at}:\n  br label %j{at}\nr{at}:\n  br label %j{at}\nj{at}:\n  %p{at} = phi i32 [ %a, %l{at} ], [ %b, %r{at} ]\n  %q{at} = phi i32 [ %d, %l{at} ], [ %e2, %r{at} ]\n  %s{at} = add i32 %p{at}, %q{at}\n  call void @use(i32 %s{at})\n  br label %t{}\n",
            at + 1
        ));
    }
    text.push_str(&format!("t{blocks}:\n  ret i32 0\n}}\ndeclare void @use(i32)\n"));
    let before = llrm_analysis::scev::analysis::sessions_made();
    run(&text);
    let made = llrm_analysis::scev::analysis::sessions_made() - before;
    assert!((1..=2).contains(&made), "{made} sessions for {blocks} blocks");
}

const TRIM_STORE_TREE: &str = include_str!("../tests/slp/trim_store_tree.ll");

/// object_extent_loop (arm64 -O2): `store (fmul (uitofp (trunc i)), 0.5)` over
/// two lanes of a 12-trip loop stayed scalar (+23). The pin's `getTreeCost`
/// trims the `uitofp` subtree to a gather of its two doubles (2 inserts, lane
/// 0 free): total -12, a `fmul <2 x double>` and one vector store.
#[test]
fn a_store_tree_with_an_unprofitable_subtree_is_trimmed_not_dropped() {
    let text = run(TRIM_STORE_TREE);
    assert!(text.contains("fmul <2 x double>"), "{text}");
    assert!(text.contains("store <2 x double>"), "{text}");
}

/// Only the trees of stores, inserts and reductions were trimmed: the products
/// and quotients under two phis cost more as vectors than the gather of the
/// quotients, and the phis stayed scalar. The pin's opt makes this one vector
/// phi; arm64 nbody_fixed -O2 ran 9.3% fewer instructions.
#[test]
fn a_phi_tree_with_an_unprofitable_subtree_is_trimmed_not_dropped() {
    let text = run(include_str!("../tests/slp/trim_phi_tree.ll"));
    assert_eq!(text.matches("phi <2 x i64>").count(), 1, "{text}");
}

/// Two stored products of quotients: only the quotients pay as a vector. The
/// trees of standalone seeds were judged whole, so a part that cost more than
/// its scalars came with one that paid: a BASIC runtime function at x86-64 -O3
/// grew 97 B and ran 5.8% more instructions. The pin trims every tree.
#[test]
fn a_seed_tree_with_an_unprofitable_part_is_trimmed() {
    let text = run(include_str!("../tests/slp/seed_tree_part.ll"));
    assert!(text.contains("sdiv <2 x i64>"), "{text}");
    assert!(!text.contains("mul <2 x i64>") && !text.contains("store <2 x i64>"), "{text}");
}

/// `((s * y ^ t) + s) & u ...`: the product is trimmed to a gather, and the
/// load of `s`, made for it, went with it though the sum reads it too. The sum
/// then read `u`'s load (arm64 -O2, silently), or an entry past the end (a
/// panic). The pin prices a gather of `s`'s lanes for the sum, whose loads
/// are then a vector of their own.
#[test]
fn the_sum_over_a_trimmed_product_still_reads_the_products_load() {
    let text = run(include_str!("../tests/slp/trim_shared_load.ll"));
    let sum = text.lines().find(|line| line.contains("add <2 x i64>")).expect("the tree pays");
    let read = sum.rsplit(", ").next().expect("two operands");
    let made = text.lines().find(|line| line.trim_start().starts_with(&format!("{read} ="))).expect("a definition");
    assert!(made.contains("load <2 x i64>, ptr %s,"), "as the pin: {text}");
}

/// The same with less above the sum: with that gather the trimmed tree costs
/// 1, the whole one 8, and the pin leaves both scalar.
#[test]
fn a_trimmed_tree_pays_for_the_gather_a_kept_entry_needs() {
    let text = run(include_str!("../tests/slp/trim_shared_load_dropped.ll"));
    assert!(!text.contains("<2 x i64>"), "{text}");
}

/// A product and a difference below it read one bundle, trimmed to a gather:
/// its vector was built before the product alone, after the difference that
/// reads it, and isel refused the function ("value with no register").
#[test]
fn a_trimmed_bundle_two_entries_read_is_built_before_both() {
    let text = run(include_str!("../tests/slp/trim_two_readers.ll"));
    assert!(text.contains("mul <4 x i16>"), "{text}");
    let lines: Vec<&str> = text.lines().map(str::trim_start).collect();
    let sub = lines.iter().position(|line| line.contains("sub <4 x i16>")).expect("a difference");
    let read = lines[sub].rsplit(", ").next().expect("two operands");
    let made = lines.iter().position(|line| line.starts_with(&format!("{read} ="))).expect("a definition");
    assert!(made < sub, "{text}");
}

/// Both a sum before the loop and a difference in it read one bundle, trimmed
/// to a gather: its vector was built in the loop, after the sum, and arm64
/// panicked on the function (`a unique value`).
#[test]
fn a_trimmed_bundle_read_before_and_in_a_loop_is_built_before_it() {
    let text = run(include_str!("../tests/slp/trim_reader_before_loop.ll"));
    let entry = text.split("br label").next().expect("the entry block");
    assert!(entry.contains("fadd <4 x float>"), "{text}");
}

/// A phi tree whose loop is laid out with its latch before the block that
/// computes the lanes the latch reads: with the one-block lift it panicked
/// (`a tree scalar: instruction 14's result still has 1 users`), the scalars
/// were erased in layout order, a def before its user.
#[test]
fn a_phi_tree_over_blocks_laid_out_against_the_flow_is_erased_users_first() {
    let text = run(
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
define double @f(ptr %k, i32 %n) {\n\
entry:\n\
  br label %head\n\
head:\n\
  %p0 = phi double [ 0.0, %entry ], [ %n0, %latch ]\n\
  %p1 = phi double [ 1.0, %entry ], [ %n1, %latch ]\n\
  %i = phi i32 [ 0, %entry ], [ %i1, %latch ]\n\
  br label %body\n\
latch:\n\
  %n0 = fadd double %p0, %g0\n\
  %n1 = fadd double %p1, %g1\n\
  %i1 = add i32 %i, 1\n\
  %done = icmp eq i32 %i1, %n\n\
  br i1 %done, label %exit, label %head\n\
body:\n\
  %k1 = getelementptr double, ptr %k, i64 1\n\
  %c0 = load double, ptr %k, align 8\n\
  %c1 = load double, ptr %k1, align 8\n\
  %g0 = fmul double %c0, %c0\n\
  %g1 = fmul double %c1, %c1\n\
  br label %latch\n\
exit:\n\
  %s = fadd double %n0, %n1\n\
  ret double %s\n\
}\n",
    );
    assert!(text.contains("phi <2 x double>"), "{text}");
}

/// A phi tree whose lanes are in the block after the phis' block, with a store
/// of each lane's result between the lanes: only the phis' block was put in
/// order afterwards, so the stores stayed before the vector's extracts
/// (nbody_single -O3: "store ... uses a value whose definition does not
/// dominate"). `BlockScheduling` orders the block of each bundle.
#[test]
fn a_phi_tree_whose_lanes_stand_in_the_next_block_leaves_valid_ir() {
    let mut module = llrm_mir::parse::module(
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
@a = global float 0.0
@b = global float 0.0
@u = global [2 x float] zeroinitializer
define void @f(i32 %n) {
entry:
  br label %head
head:
  %p0 = phi float [ 0.0, %entry ], [ %n0, %body ]
  %p1 = phi float [ 1.0, %entry ], [ %n1, %body ]
  %i = phi i32 [ 0, %entry ], [ %i1, %body ]
  br label %body
body:
  %uy = getelementptr float, ptr @u, i64 1
  %x = load float, ptr @u
  %y = load float, ptr %uy
  %x2 = fmul float %x, %x
  %y2 = fmul float %y, %y
  %n0 = fadd float %p0, %x2
  store float %n0, ptr @a
  %n1 = fadd float %p1, %y2
  store float %n1, ptr @b
  %i1 = add i32 %i, 1
  %done = icmp eq i32 %i1, %n
  br i1 %done, label %exit, label %head
exit:
  ret void
}
",
    )
    .expect("parses");
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager
        .run_module(
            &mut module,
            std::rc::Rc::new(llrm_arm64::machine::Arm64Machine { platform: llrm_arm64::machine::Platform::Linux }),
        )
        .unwrap();
    let text = llrm_mir::print::module(&module);
    assert!(text.contains("phi <2 x float>"), "premise: the tree is vectorized\n{text}");
    assert_eq!(llrm_mir::verify::verify(&module), Vec::<String>::new(), "{text}");
}

/// Functions of consecutive constant stores (`const_store_shapes.ll`: i8 to
/// i64, float and double, 2, 3, 4 and 8 of them) and the vector stores the
/// pin's `opt -passes=slp-vectorizer` makes of them at x86-64 (shape only).
/// The pin keeps two constant stores of an integer scalar: the vector store
/// pays the load of its constant (`getMemoryOpCost` with a constant operand:
/// 2 against 2 scalar stores, not below the threshold). `<4 x i64>`, two
/// registers wide, is the pin's wide slice of two failed `<2 x i64>` windows,
/// and a uniform constant pays one load for all its pieces: eight `store i64 7`
/// made no vector store (4 against 4 for the two windows) where the pin makes
/// two `<4 x i64>`.
const PIN_CONST_STORE_SHAPES: &[(&str, &[&str])] = &[
    ("f_i8_2_same_nat", &[]),
    ("f_i8_2_diff_nat", &[]),
    ("f_i8_3_same_nat", &[]),
    ("f_i8_3_diff_nat", &[]),
    ("f_i8_4_same_nat", &["4 x i8"]),
    ("f_i8_4_diff_nat", &["4 x i8"]),
    ("f_i8_8_same_nat", &["8 x i8"]),
    ("f_i8_8_diff_nat", &["8 x i8"]),
    ("f_i16_2_same_nat", &[]),
    ("f_i16_2_diff_nat", &[]),
    ("f_i16_3_same_nat", &[]),
    ("f_i16_3_diff_nat", &[]),
    ("f_i16_4_same_nat", &["4 x i16"]),
    ("f_i16_4_diff_nat", &["4 x i16"]),
    ("f_i16_8_same_nat", &["8 x i16"]),
    ("f_i16_8_diff_nat", &["8 x i16"]),
    ("f_i32_2_same_nat", &[]),
    ("f_i32_2_diff_nat", &[]),
    ("f_i32_3_same_nat", &[]),
    ("f_i32_3_diff_nat", &[]),
    ("f_i32_4_same_nat", &["4 x i32"]),
    ("f_i32_4_diff_nat", &["4 x i32"]),
    ("f_i32_8_same_nat", &["4 x i32", "4 x i32"]),
    ("f_i32_8_diff_nat", &["4 x i32", "4 x i32"]),
    ("f_i64_2_same_nat", &[]),
    ("f_i64_2_diff_nat", &[]),
    ("f_i64_3_same_nat", &[]),
    ("f_i64_3_diff_nat", &[]),
    ("f_i64_4_same_nat", &["4 x i64"]),
    ("f_i64_4_zero_nat", &["4 x i64"]),
    ("f_i64_8_same_nat", &["4 x i64", "4 x i64"]),
    ("f_i64_8_zero_nat", &["4 x i64", "4 x i64"]),
    ("f_i64_16_same_nat", &["4 x i64", "4 x i64", "4 x i64", "4 x i64"]),
    ("f_i64_16_zero_nat", &["4 x i64", "4 x i64", "4 x i64", "4 x i64"]),
    ("f_i64_4_diff_nat", &[]),
    ("f_i64_8_diff_nat", &[]),
    ("f_float_4_same_nat", &["4 x float"]),
    ("f_float_4_diff_nat", &["4 x float"]),
    ("f_float_8_same_nat", &["4 x float", "4 x float"]),
    ("f_float_8_diff_nat", &["4 x float", "4 x float"]),
    ("f_double_2_same_nat", &["2 x double"]),
    ("f_double_2_diff_nat", &["2 x double"]),
    ("f_double_3_same_nat", &["2 x double"]),
    ("f_double_3_diff_nat", &["2 x double"]),
    ("f_double_4_same_nat", &["2 x double", "2 x double"]),
    ("f_double_4_diff_nat", &["2 x double", "2 x double"]),
    ("f_double_8_same_nat", &["2 x double", "2 x double", "2 x double", "2 x double"]),
    ("f_double_8_diff_nat", &["2 x double", "2 x double", "2 x double", "2 x double"]),
];

/// Two constant `i32` stores became `store <2 x i32>`, 2 `movq` of a loaded
/// constant where the pin keeps the 2 scalar stores: every VF2 integer
/// constant window and the other shapes of `PIN_CONST_STORE_SHAPES`.
#[test]
fn constant_stores_are_vectorized_where_the_pin_does_at_x86_64() {
    use llrm_mir::tti::Tti as _;
    let tti = llrm_x86::tti::X86::of_cpu("x86-64")
        .unwrap()
        .with_tuning(llrm_mir::target::Tuning { vector_float_costs: true, ..llrm_mir::target::Tuning::PIN });
    assert!(tti.vector_values(), "x86-64 holds SSE2 vectors");
    let mut module = parsed(include_str!("../tests/slp/const_store_shapes.ll"));
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
    let text = crate::testing::printed(&module);
    let mut shapes: std::collections::BTreeMap<String, Vec<String>> = std::collections::BTreeMap::new();
    let mut current = String::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("define void @") {
            current = rest.split('(').next().unwrap().to_owned();
            shapes.entry(current.clone()).or_default();
        } else if let Some(rest) = line.trim().strip_prefix("store <") {
            let shape = rest.split('>').next().unwrap().to_owned();
            shapes.get_mut(&current).unwrap().push(shape);
        }
    }
    let wrong: Vec<String> = PIN_CONST_STORE_SHAPES
        .iter()
        .filter_map(|(name, want)| {
            let mut got = shapes[*name].clone();
            got.sort();
            (got != *want).then(|| format!("{name}: pin {want:?}, here {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// nbody_single -O3, sfm16_float_* -O2/O3 (x86_64): a `<2 x float>` was not
/// priced, so two float multiplies of two loads stayed scalar
/// (+300..400 executed instructions in sfm16_float_add); the pin prices it and
/// makes one `<2 x float>` multiply.
#[test]
fn two_float_products_become_a_half_register_vector_on_x86_64() {
    let tuning = llrm_mir::target::Tuning { vector_float_costs: true, ..llrm_mir::target::Tuning::PIN };
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap().with_tuning(tuning);
    let mut module = parsed(
        "define void @f(ptr noalias %a, ptr noalias %b, ptr noalias %c) {\nentry:\n  \
%a1 = getelementptr inbounds float, ptr %a, i64 1\n  %b1 = getelementptr inbounds float, ptr %b, i64 1\n  \
%c1 = getelementptr inbounds float, ptr %c, i64 1\n  \
%x0 = load float, ptr %a, align 4\n  %x1 = load float, ptr %a1, align 4\n  \
%y0 = load float, ptr %b, align 4\n  %y1 = load float, ptr %b1, align 4\n  \
%p0 = fmul float %x0, %y0\n  %p1 = fmul float %x1, %y1\n  \
store float %p0, ptr %c, align 4\n  store float %p1, ptr %c1, align 4\n  ret void\n}\n",
    );
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
    let text = crate::testing::printed(&module);
    assert_eq!(text.matches("fmul <2 x float>").count(), 1, "{text}");
}

/// nbody_single -O3 (x86_64): a scalar that is a lane of two bundles failed
/// the whole tree (DEVIATE SLP1), so its 2-lane trees stayed scalar (+25k
/// executed instructions, 677,510 against the pin's 652,503). The pin keeps
/// the scalar in both entries: here `x1` is in `(x0, x1)` and in `(x1, x2)`,
/// three `<2 x float>` multiplies and one add.
#[test]
fn a_scalar_in_two_bundles_still_makes_both_vectors_on_x86_64() {
    let tuning = llrm_mir::target::Tuning { vector_float_costs: true, ..llrm_mir::target::Tuning::PIN };
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap().with_tuning(tuning);
    let mut module = parsed(
        "define void @f(ptr noalias %a, ptr noalias %b, ptr noalias %c, ptr noalias %o) {\nentry:\n  \
%a1p = getelementptr float, ptr %a, i64 1\n  %a2p = getelementptr float, ptr %a, i64 2\n  \
%b1p = getelementptr float, ptr %b, i64 1\n  %b2p = getelementptr float, ptr %b, i64 2\n  \
%c1p = getelementptr float, ptr %c, i64 1\n  %o1p = getelementptr float, ptr %o, i64 1\n  \
%a0 = load float, ptr %a, align 4\n  %a1 = load float, ptr %a1p, align 4\n  %a2 = load float, ptr %a2p, align 4\n  \
%b0 = load float, ptr %b, align 4\n  %b1 = load float, ptr %b1p, align 4\n  %b2 = load float, ptr %b2p, align 4\n  \
%c0 = load float, ptr %c, align 4\n  %c1 = load float, ptr %c1p, align 4\n  \
%x0 = fmul float %a0, %b0\n  %x1 = fmul float %a1, %b1\n  %x2 = fmul float %a2, %b2\n  \
%w0 = fmul float %x1, %c0\n  %w1 = fmul float %x2, %c1\n  \
%r0 = fadd float %x0, %w0\n  %r1 = fadd float %x1, %w1\n  \
store float %r0, ptr %o, align 4\n  store float %r1, ptr %o1p, align 4\n  ret void\n}\n",
    );
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
    let text = crate::testing::printed(&module);
    assert_eq!(text.matches("fmul <2 x float>").count(), 3, "{text}");
    assert_eq!(text.matches("fadd <2 x float>").count(), 1, "{text}");
}

/// nbody_single -O3 (x86_64): the phis of a store tree were made a vector
/// phi but the scalar phis and the adds they read stayed, a dead cycle the
/// phi windows then took for live (two more `<4 x float>` phi trees, and the
/// insert trees that read the phis lost them). The pin's `vectorizeTree` makes
/// every scalar poison and erases it: no scalar phi is left.
#[test]
fn the_scalar_phis_of_a_store_tree_do_not_outlive_their_vector_phi_on_x86_64() {
    let tuning = llrm_mir::target::Tuning { vector_float_costs: true, ..llrm_mir::target::Tuning::PIN };
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap().with_tuning(tuning);
    let mut body = String::from(
        "define void @f(ptr noalias %a, ptr noalias %o, i64 %n) {\nentry:\n  br label %loop\nloop:\n  \
%i = phi i64 [ 0, %entry ], [ %i1, %loop ]\n",
    );
    for lane in 0..4 {
        body += &format!("  %p{lane} = phi float [ 0.0, %entry ], [ %s{lane}, %loop ]\n");
    }
    for lane in 0..4 {
        body += &format!(
            "  %g{lane} = getelementptr inbounds float, ptr %a, i64 {lane}\n  \
%l{lane} = load float, ptr %g{lane}, align 4\n  %s{lane} = fadd float %p{lane}, %l{lane}\n  \
%q{lane} = getelementptr inbounds float, ptr %o, i64 {lane}\n  store float %s{lane}, ptr %q{lane}, align 4\n"
        );
    }
    body += "  %i1 = add i64 %i, 1\n  %c = icmp eq i64 %i1, %n\n  br i1 %c, label %exit, label %loop\nexit:\n  ret void\n}\n";
    let mut module = parsed(&body);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
    let text = crate::testing::printed(&module);
    assert_eq!(text.matches("phi <4 x float>").count(), 1, "{text}");
    assert_eq!(text.matches("phi float").count(), 0, "{text}");
}

/// nbody_single -O3 (x86_64): the reciprocals each splat across a 2-lane
/// bundle stayed scalar `fdiv`s (660,510 against the pin's 652,503). The
/// pin's `tryToVectorizeSplatGatheredScalars` makes the splat scalars of one
/// operation a root of their own: three `fdiv`s are one `<3 x float>` divide
/// and each bundle broadcasts its lane.
#[test]
fn splat_scalars_of_one_operation_are_a_root_of_their_own_on_x86_64() {
    let tuning = llrm_mir::target::Tuning { vector_float_costs: true, ..llrm_mir::target::Tuning::PIN };
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap().with_tuning(tuning);
    let mut text = String::from("define void @f(ptr noalias %p, ptr noalias %q, float %z, ptr noalias %o) {\nentry:\n");
    for i in 0..3 {
        text += &format!("  %d{i} = fdiv float {i}.5, 7.5\n");
    }
    for k in 0..6 {
        text += &format!(
            "  %a{k}p = getelementptr inbounds float, ptr %p, i64 {k}\n  %a{k} = load float, ptr %a{k}p, align 4\n"
        );
    }
    text += "  %b0 = load float, ptr %q, align 4\n  %q1 = getelementptr inbounds float, ptr %q, i64 1\n  \
%b1 = load float, ptr %q1, align 4\n";
    let mut prev = ("b0".to_string(), "b1".to_string());
    for i in 0..3 {
        text += &format!(
            "  %m{i}0 = call float @llvm.fmuladd.f32(float %a{}, float %d{i}, float %{})\n  \
%m{i}1 = call float @llvm.fmuladd.f32(float %a{}, float %d{i}, float %{})\n",
            2 * i,
            prev.0,
            2 * i + 1,
            prev.1
        );
        prev = (format!("m{i}0"), format!("m{i}1"));
    }
    text += &format!(
        "  %o1 = getelementptr inbounds float, ptr %o, i64 1\n  store float %{}, ptr %o, align 4\n  \
store float %{}, ptr %o1, align 4\n  ret void\n}}\ndeclare float @llvm.fmuladd.f32(float, float, float)\n",
        prev.0, prev.1
    );
    let mut module = parsed(&text);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
    let text = crate::testing::printed(&module);
    assert_eq!(text.matches("fdiv <3 x float>").count(), 1, "{text}");
    assert_eq!(text.matches("fdiv float").count(), 0, "{text}");
}

/// jpeg_single -O2 (x86_64): three `sitofp` scalars each splat across a
/// 2-lane bundle made a root of three lanes, no one prices; the whole store
/// tree was dropped (+126 instructions). An unpriced root is a gather: the
/// three `fmul <2 x float>` stay.
#[test]
fn an_unpriced_splat_root_does_not_drop_the_tree_on_x86_64() {
    let tuning = llrm_mir::target::Tuning { vector_float_costs: true, ..llrm_mir::target::Tuning::PIN };
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap().with_tuning(tuning);
    let mut text =
        String::from("define void @f(ptr noalias %p, ptr noalias %o, i32 %n0, i32 %n1, i32 %n2) {\nentry:\n");
    for i in 0..3 {
        text += &format!("  %s{i} = sitofp i32 %n{i} to float\n");
    }
    for j in 0..4 {
        text += &format!(
            "  %a{j}p = getelementptr inbounds float, ptr %p, i64 {j}\n  %a{j} = load float, ptr %a{j}p, align 4\n  \
%m{j}0 = fmul float %a{j}, %s0\n  %m{j}1 = fmul float %m{j}0, %s1\n  %m{j}2 = fmul float %m{j}1, %s2\n  \
%o{j}p = getelementptr inbounds float, ptr %o, i64 {j}\n  store float %m{j}2, ptr %o{j}p, align 4\n"
        );
    }
    text += "  ret void\n}\n";
    let mut module = parsed(&text);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
    let text = crate::testing::printed(&module);
    assert_eq!(text.matches("fmul <4 x float>").count(), 3, "{text}");
}

/// The pin rejects a two-lane tree whose vector code has more instructions
/// than its scalars (`SLPInstCountCheck`): three levels of `fadd` over
/// gathered scalars cost -2 but make 11 instructions for 10. Ours made the
/// tree, a net loss in instructions on x86_64.
#[test]
fn a_two_lane_tree_with_more_vector_than_scalar_instructions_is_rejected_on_x86_64() {
    let tuning = llrm_mir::target::Tuning { vector_float_costs: true, ..llrm_mir::target::Tuning::PIN };
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap().with_tuning(tuning);
    let mut text = String::from(
        "define void @f(ptr noalias %p, ptr noalias %o, float %a0, float %a1, float %b0, float %b1, float %c0, float %c1) {\nentry:\n",
    );
    for i in 0..2 {
        text += &format!(
            "  %p{i} = getelementptr inbounds float, ptr %p, i64 {i}\n  %v0{i} = load float, ptr %p{i}, align 4\n  \
%v1{i} = fadd float %v0{i}, %a{i}\n  %v2{i} = fadd float %v1{i}, %b{i}\n  %v3{i} = fadd float %v2{i}, %c{i}\n  \
%o{i} = getelementptr inbounds float, ptr %o, i64 {i}\n  store float %v3{i}, ptr %o{i}, align 4\n"
        );
    }
    text += "  ret void\n}\n";
    let mut module = parsed(&text);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
    let text = crate::testing::printed(&module);
    assert_eq!(text.matches("<2 x float>").count(), 0, "{text}");
}

/// nbody_single -O3 (x86_64): the pure calls were those of the tree's own
/// block, so `fmuladd` calls computed in the block before were taken for writes
/// that keep their order, and two bundles of them that interleave (`x1 x2` and
/// `y1 y2` with `y1` reading `x1`) waited on each other: "the bundles wait on
/// each other", no tree. They are pure wherever they stand.
#[test]
fn bundles_in_another_block_do_not_wait_on_their_own_fmuladd() {
    let tuning = llrm_mir::target::Tuning { vector_float_costs: true, ..llrm_mir::target::Tuning::PIN };
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap().with_tuning(tuning);
    let mut module = parsed(
        "declare float @llvm.fmuladd.f32(float, float, float)\n\
define void @f(ptr noalias %a, ptr noalias %b, ptr noalias %c, ptr noalias %d, ptr noalias %o) {\nentry:\n  \
%a1p = getelementptr float, ptr %a, i64 1\n  %b1p = getelementptr float, ptr %b, i64 1\n  \
%c1p = getelementptr float, ptr %c, i64 1\n  %d1p = getelementptr float, ptr %d, i64 1\n  \
%o1p = getelementptr float, ptr %o, i64 1\n  \
%a0 = load float, ptr %a, align 4\n  %a1 = load float, ptr %a1p, align 4\n  \
%b0 = load float, ptr %b, align 4\n  %b1 = load float, ptr %b1p, align 4\n  \
%c0 = load float, ptr %c, align 4\n  %c1 = load float, ptr %c1p, align 4\n  \
%d0 = load float, ptr %d, align 4\n  %d1 = load float, ptr %d1p, align 4\n  \
%x1 = call float @llvm.fmuladd.f32(float %a0, float %b0, float %c0)\n  \
%y1 = call float @llvm.fmuladd.f32(float %x1, float %b0, float %d0)\n  \
%x2 = call float @llvm.fmuladd.f32(float %a1, float %b1, float %c1)\n  \
%y2 = call float @llvm.fmuladd.f32(float %x2, float %b1, float %d1)\n  br label %next\nnext:\n  \
%i0 = insertelement <2 x float> poison, float %y1, i64 0\n  %i1 = insertelement <2 x float> %i0, float %y2, i64 1\n  \
store <2 x float> %i1, ptr %o, align 8\n  ret void\n}\n",
    );
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
    let text = crate::testing::printed(&module);
    assert_eq!(text.matches("call <2 x float> @llvm.fmuladd.v2f32").count(), 2, "{text}");
}

/// nbody_single -O3 (x86_64): an `fmuladd.v2f32` an earlier tree of the run
/// declared (a pending global, not in the module's list yet) was no pure call,
/// so the calls of the later trees were taken for writes and their bundles
/// waited on each other.
#[test]
fn pure_instructions_sees_an_intrinsic_declared_earlier_in_the_run() {
    use llrm_analysis::testing::layout;
    let body = "define <2 x float> @f(<2 x float> %a) {\nentry:\n  \
%r = call <2 x float> @llvm.fmuladd.v2f32(<2 x float> %a, <2 x float> %a, <2 x float> %a)\n  ret <2 x float> %r\n}\n";
    let decl = "declare <2 x float> @llvm.fmuladd.v2f32(<2 x float>, <2 x float>, <2 x float>)\n";
    // The run's module has no such declaration yet, as its `Declared` hands it
    // out last.
    let before = parsed("define void @g() {\nentry:\n  ret void\n}\n");
    let after = parsed(&format!("define void @g() {{\nentry:\n  ret void\n}}\n{decl}{body}"));
    let (layout, outer) = (layout(&before), llrm_mir::passes::Outer::of(&before, None));
    let mut declared = llrm_mir::passes::Declared::of(&before);
    let id = declared.declare("llvm.fmuladd.v2f32", after.context.types.int(32));
    let (_, _, function) = after.functions().find(|(_, global, _)| global.name.as_deref() == Some("f")).expect("@f");
    let unit = llrm_analysis::memory::Unit::within(&after.context, &layout, function, &outer);
    let pure = crate::slptree::pure_instructions(&unit, &declared, function);
    assert_eq!(pure.len(), 1, "{id:?}");
}

/// the original lanes, repeats included (`tryToFindDuplicates`).
#[test]
fn a_store_window_of_six_unique_adds_in_eight_lanes_is_one_vector_add() {
    let mut text = String::from("define void @f(ptr noalias %o, i16 %s) {\nentry:\n");
    for k in 1..=6 {
        text += &format!("  %a{k} = add i16 %s, {k}\n");
    }
    for (i, k) in [1, 2, 3, 4, 5, 6, 1, 2].iter().enumerate() {
        text +=
            &format!("  %p{i} = getelementptr inbounds i16, ptr %o, i64 {i}\n  store i16 %a{k}, ptr %p{i}, align 2\n");
    }
    text += "  ret void\n}\n";
    let tuning = llrm_mir::target::Tuning { vector_float_costs: true, ..llrm_mir::target::Tuning::PIN };
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap().with_tuning(tuning);
    let mut module = parsed(&text);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
    let text = crate::testing::printed(&module);
    assert_eq!(text.matches("add <8 x i16>").count(), 1, "{text}");
}

/// `BlockScheduling` moves that store after the bundle.
#[test]
fn a_store_of_one_add_before_the_last_add_of_a_store_window_does_not_stop_the_vector_add() {
    let mut text = String::from("define void @f(ptr noalias %o, ptr noalias %q, i16 %s) {\nentry:\n");
    text += "  %a1 = add i16 %s, 1\n  store i16 %a1, ptr %q, align 2\n";
    for k in 2..=8 {
        text += &format!("  %a{k} = add i16 %s, {k}\n");
    }
    for i in 0..8 {
        text += &format!(
            "  %p{i} = getelementptr inbounds i16, ptr %o, i64 {i}\n  store i16 %a{}, ptr %p{i}, align 2\n",
            i + 1
        );
    }
    text += "  ret void\n}\n";
    let tuning = llrm_mir::target::Tuning { vector_float_costs: true, ..llrm_mir::target::Tuning::PIN };
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap().with_tuning(tuning);
    let mut module = parsed(&text);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
    let text = crate::testing::printed(&module);
    assert_eq!(text.matches("add <8 x i16>").count(), 1, "{text}");
}

/// A QB module (-Os arm64): `e % 100` and `e % 10` feed
/// scalar divides and byte stores. The pin's tree costs 0 and stays scalar
/// (`urem <2 x i32>` by `<100, 10>` is 11 against 14 for the two scalars,
/// a gather and two extracts: 0 >= 0); ours priced that vector divide 7 and
/// formed it, +20 B of `fmov`/`ins`/`umov`.
#[test]
fn two_remainders_by_different_constants_feeding_scalar_code_stay_scalar_at_size() {
    let text = run("declare i32 @llvm.abs.i32(i32, i1)\n\
define void @f(ptr %p, i32 %x) optsize {\nentry:\n  %e = call i32 @llvm.abs.i32(i32 %x, i1 false)\n  \
%a = urem i32 %e, 100\n  %b = urem i32 %e, 10\n  %q = udiv i32 %a, 10\n  %t1 = trunc i32 %q to i8\n  \
%o1 = or i8 %t1, 48\n  store i8 %o1, ptr %p, align 1\n  %t2 = trunc i32 %b to i8\n  %o2 = or i8 %t2, 48\n  \
%p1 = getelementptr i8, ptr %p, i64 1\n  store i8 %o2, ptr %p1, align 1\n  ret void\n}\n");
    assert!(!text.contains("urem <2 x i32>"), "{text}");
}

/// object_extent_loop_f32 -O3 (x86_64): lane 1 of four `<4 x float>` stored to
/// a column (`A[k][j]`) was no tree, "root Gather": the stores of lanes read
/// from two vectors are a tree of two nodes, a shuffle of the vectors under a
/// vector store (`isFullyVectorizableTinyTree`), priced -1 by the pin
/// ("Stores SLP vectorized with cost -1 and with tree size 2" twice). The
/// body stayed ten times as big and the loop was not unrolled.
#[test]
fn stores_of_lanes_read_from_two_vectors_are_a_shuffle_and_a_vector_store() {
    let mut text = String::from(
        "define void @t(ptr %o, <4 x float> %v0, <4 x float> %v1, <4 x float> %v2, <4 x float> %v3) {\nentry:\n",
    );
    for (j, offset) in [(0, 0), (1, 4), (2, 8), (3, 12)] {
        text += &format!("  %f{j} = extractelement <4 x float> %v{j}, i64 1\n");
        text += &format!(
            "  %p{j} = getelementptr inbounds i8, ptr %o, i64 {}\n  store float %f{j}, ptr %p{j}, align 4\n",
            48 + offset
        );
    }
    text += "  ret void\n}\n";
    let tuning = llrm_mir::target::Tuning { vector_float_costs: true, ..llrm_mir::target::Tuning::PIN };
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap().with_tuning(tuning);
    let mut module = parsed(&text);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
    let text = crate::testing::printed(&module);
    assert_eq!(text.matches("store <2 x float>").count(), 2, "{text}");
    assert_eq!(text.matches("shufflevector <4 x float>").count(), 2, "{text}");
}

/// The same stores of lane 0 (the pin's rows cost +1 each: 2 for the shuffle,
/// no saving on a free lane-0 extract) and of four vectors in a row (cost +3
/// and +1, a gather of four sources) are no tree: the predicate does not make
/// a gather under stores a tree on its own.
#[test]
fn stores_of_lanes_that_the_pin_prices_above_zero_stay_scalar() {
    let mut text = String::from(
        "define void @t(ptr %o, <4 x float> %v0, <4 x float> %v1, <4 x float> %v2, <4 x float> %v3) {\nentry:\n",
    );
    for j in 0..4 {
        text += &format!("  %e{j} = extractelement <4 x float> %v{j}, i64 0\n");
        text += &format!(
            "  %p{j} = getelementptr inbounds i8, ptr %o, i64 {}\n  store float %e{j}, ptr %p{j}, align 4\n",
            4 * j
        );
    }
    text += "  ret void\n}\n";
    let tuning = llrm_mir::target::Tuning { vector_float_costs: true, ..llrm_mir::target::Tuning::PIN };
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap().with_tuning(tuning);
    let mut module = parsed(&text);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
    let text = crate::testing::printed(&module);
    assert_eq!(text.matches("<2 x float>").count() + text.matches("<4 x float> <").count(), 0, "{text}");
    assert_eq!(text.matches("store float").count(), 4, "{text}");
}

/// fpbench -O3 (x86_64): the five-lane bundle of loop phis that earlier
/// entries made (`phi <2 x float>`) was a `phi <5 x float>`, rebuilt each
/// iteration: nbody_single O3 +36,032 Ir, fpbench +617. The pin gathers it
/// ("full overlap", `IsPHIWithLoop && isVectorized(V)`, L11715-L11731).
#[test]
fn a_loop_phi_bundle_made_by_other_entries_is_a_gather_on_x86_64() {
    let tuning = llrm_mir::target::Tuning { vector_float_costs: true, ..llrm_mir::target::Tuning::PIN };
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap().with_tuning(tuning);
    let mut module = parsed(include_str!("../tests/slp/fpbench_phis.ll"));
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
    let text = crate::testing::printed(&module);
    assert!(text.contains("<2 x float>"), "premise: the phis are vectorized\n{text}");
    assert_eq!(text.matches("phi <5 x float>").count(), 0, "{text}");
}

/// `bench_nbody` -O2 (x86_64), as the pipeline leaves it before SLP: the pin
/// vectorizes the loop's accumulator pairs and their stores (`-debug-only=SLP`
/// costs -8, -8, -7, -7). We left the four accumulator phis scalar and four of
/// the eight vector stores: nbody O2 46,034 Ir against the pin's 44,430.
#[test]
fn the_accumulator_pairs_of_nbody_are_vector_phis_on_x86_64() {
    let tuning = llrm_mir::target::Tuning { vector_float_costs: true, ..llrm_mir::target::Tuning::PIN };
    let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap().with_tuning(tuning);
    let mut module = parsed(include_str!("../tests/slp/nbody_o2_slp_input.ll"));
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
    let text = crate::testing::printed(&module);
    assert_eq!(text.matches("phi <2 x double>").count(), 4, "{text}");
    assert_eq!(text.matches("store <2 x double>").count(), 8, "{text}");
}

const GATHERED_MADE_LANES: &str = include_str!("../tests/slp/gathered_made_lanes.ll");

/// `r = [s0*s1, s1*s2, s2*s3, s3*y]` stored: the second operand `[s1, s2, s3,
/// y]` is a gather of scalars the first operand's adds make (pin cost -3). We
/// refused the tree for "a lane used as a gather": four scalar stores stayed.
#[test]
fn a_gather_of_scalars_the_tree_makes_is_read_through_their_extracts() {
    let text = run(GATHERED_MADE_LANES);
    assert_eq!(text.matches("store <4 x i32>").count(), 1, "{text}");
}

const COPYABLE_LOAD_LANE: &str = include_str!("../tests/slp/copyable_load_lane.ll");

/// Stores of `[a[0], a[1]+b[1], a[2]+b[2], a[3]+b[3]]`: the pin reads `a[0]` as
/// `a[0] + 0` (a copyable element, `-debug-only=SLP` cost -4) and stores one
/// `<4 x i32>` add. We left four scalar stores: a lane of another opcode was a
/// gather, so the adds had no bundle to join.
#[test]
fn a_load_among_adds_is_a_copyable_lane_of_one_vector_add() {
    let text = run(COPYABLE_LOAD_LANE);
    assert_eq!(text.matches("add <4 x i32>").count(), 1, "{text}");
    assert_eq!(text.matches("store <4 x i32>").count(), 1, "{text}");
}

const COPYABLE_GATHERED_LANES: &str = include_str!("../tests/slp/copyable_gathered_lanes.ll");

/// `r = [s0 + ld, s1 + s1, s2 + s2, s3 + s3]` stored: the second operand
/// `[ld, s1, s2, s3]` is a load among adds, a copyable lane (pin cost -10),
/// whose other lanes the first operand's bundle makes. Four scalar stores
/// stayed.
#[test]
fn a_copyable_bundle_may_read_scalars_the_tree_makes() {
    let text = run(COPYABLE_GATHERED_LANES);
    assert_eq!(text.matches("store <4 x i32>").count(), 1, "{text}");
}

const CALLS_OF_TWO_OPERANDS: &str = include_str!("../tests/slp/calls_of_two_operands.ll");

/// Calls of a one-argument function (two operands with the callee) in a
/// reduction were read as three-operand ones: `pack_repeats` indexed the third
/// operand and panicked (llrm-cc `funcspec_o3` at x86-64 -O3).
#[test]
fn a_bundle_of_one_argument_calls_is_read_with_its_own_operand_count() {
    let text = run(CALLS_OF_TWO_OPERANDS);
    assert_eq!(text.matches("call i32 @fib").count(), 4, "{text}");
}

const SPLAT_LOAD_OPERAND: &str = include_str!("../tests/slp/splat_load_operand.ll");

/// One load read by three lanes of four scored as any repeated value; arm64
/// broadcasts it in one `ld1r`, so the pin scores it as high as reversed loads
/// (`ScoreSplatLoads`) and puts it in one column beside the vector load. Four
/// scalar stores stayed; the text is the pin's.
#[test]
fn a_load_the_target_can_broadcast_is_kept_in_one_operand() {
    let text = run(SPLAT_LOAD_OPERAND);
    assert!(text.contains("load <2 x float>"), "{text}");
    assert!(text.contains("<i32 0, i32 1, i32 1, i32 1>"), "the repeated load is one column: {text}");
    assert_eq!(text.matches("store <4 x float>").count(), 1, "{text}");
}

/// The accesses of each function of `memory_order.ll` as the pin leaves them.
/// Any store between two loads kept them scalar, in all but `late`, and a load
/// among the stores did in `late`.
#[test]
fn accesses_keep_the_order_alias_analysis_asks_for() {
    let mut module = parsed(include_str!("../tests/slp/memory_order.ll"));
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SlpVectorize);
    let machine = llrm_arm64::machine::Arm64Machine { platform: llrm_arm64::machine::Platform::Linux };
    manager.run_module(&mut module, std::rc::Rc::new(machine)).unwrap();
    let text = crate::testing::printed(&module);
    let accesses = |name: &str| -> Vec<String> {
        let body = text.split(&format!("@{name}(")).nth(1).unwrap_or_else(|| panic!("no {name}"));
        body.split("\n}")
            .next()
            .expect("a body")
            .lines()
            .map(|line| line.split_once(" = ").map_or(line, |(_, operation)| operation).trim())
            .filter(|line| line.starts_with("load") || line.starts_with("store") || line.starts_with("call"))
            .map(|line| line.split([',', '%', '@']).next().expect("an operation").trim().to_string())
            .collect()
    };
    let (load, store) = ("load <2 x double>", "store <2 x double>");
    assert_eq!(accesses("apart"), ["store double", load], "{text}");
    assert_eq!(accesses("before"), [load, "store double", store], "{text}");
    assert_eq!(accesses("after"), ["store double", load, store], "{text}");
    assert_eq!(accesses("late"), [load, store, "load double", "store double"], "{text}");
    assert_eq!(
        accesses("across"),
        ["load double", "store i64", "load double", "store double", "store double"],
        "{text}"
    );
    assert_eq!(accesses("call"), ["call void", load, store], "{text}");
}

/// `d[3] = t[3]` beside three `d[i] = t[i] & c`: the fourth lane is a copyable
/// one, whose load stood after the last `and`. The vector `and` was placed
/// there and read the vector load before it was made. In `waits` that lane
/// waits for another, so the pin makes two lanes only.
#[test]
fn a_bundle_stands_after_its_copyable_lanes() {
    let text = run(include_str!("../tests/slp/copyable_lane_stands_last.ll"));
    let (last, waits) = text.split_once("@waits(").expect("two functions");
    let place = |what: &str| last.find(what).unwrap_or_else(|| panic!("no {what}\n{text}"));
    assert!(place("load <4 x i32>") < place("and <4 x i32>"), "{text}");
    assert!(place("and <4 x i32>") < place("store <4 x i32>"), "{text}");
    assert!(waits.contains("and <2 x i32>") && waits.contains("%m2 = and i32"), "{text}");
}

/// `m = s[0] - k; s[0] = k;` beside `s[1] - k`: the vector load stood at the
/// last load, past the store, so `m` was `k - k`. Only the loads after the
/// store were asked whether they touch it.
#[test]
fn no_load_moves_past_a_store_to_its_place() {
    let text = run(include_str!("../tests/slp/load_before_store.ll"));
    for name in ["same_place", "unknown_place"] {
        let body = text.split(&format!("@{name}(")).nth(1).expect(name).split("\n}").next().expect("a body");
        let load = body.find("= load").expect("a load");
        let store = body.find("store double %k").expect("the store");
        assert!(load < store, "{text}");
    }
}

/// Two loaded, added and stored `i32` were one vector at x86-64 -Os: three
/// instructions for six, as `CostKind::CodeSize` counts, but 16 bytes for 16
/// and 16 more of constant. The BASIC runtime was 14 B larger. Four `i32`
/// moved are still one vector, and so is the pair at -O2.
#[test]
fn an_x86_64_vector_that_saves_no_byte_is_not_made_at_os() {
    let made = |lanes: usize, add: bool, attribute: &str| {
        let mut body = String::new();
        for at in 0..lanes {
            let offset = 4 * at;
            body.push_str(&format!(
                "  %s{at} = getelementptr inbounds i8, ptr %s, i64 {offset}\n  %a{at} = load i32, ptr %s{at}, align 4\n"
            ));
        }
        for at in 0..lanes {
            let value = if add { format!("%x{at}") } else { format!("%a{at}") };
            if add {
                body.push_str(&format!("  {value} = add i32 %a{at}, 7\n"));
            }
            let offset = 4 * at;
            body.push_str(&format!(
                "  %d{at} = getelementptr inbounds i8, ptr %d, i64 {offset}\n  store i32 {value}, ptr %d{at}, align 4\n"
            ));
        }
        let mut module =
            parsed(&format!("define void @f(ptr noalias %d, ptr noalias %s) {attribute} {{\n{body}  ret void\n}}\n"));
        let mut manager = llrm_mir::passes::PassManager::default();
        manager.add(SlpVectorize);
        let tti = llrm_x86::tti::X86::of_cpu("x86-64").unwrap();
        manager.run_module(&mut module, std::rc::Rc::new(X86At(std::rc::Rc::new(tti)))).unwrap();
        crate::testing::printed(&module)
    };
    let pair = made(2, true, "optsize");
    assert!(!pair.contains("<2 x i32>"), "{pair}");
    let speed = made(2, true, "");
    assert!(speed.contains("store <2 x i32>"), "{speed}");
    let four = made(4, false, "optsize");
    assert!(four.contains("store <4 x i32>"), "{four}");
}
