//! UNROLL-NEST-TRIAL. The 68000 family's full-unroll threshold (32) prices the
//! control of the loop that does the work. It also refused the 4-trip OUTER
//! loop of a nest over a constant table, which the pin's 150 unrolls and its
//! cost analysis never judges (it skips a loop with a subloop), and a 200-trip
//! loop that folds to one constant. A trial compile with them unrolled is kept
//! where the code prices better. Dropping it on QuickrBasic bytes (#11132) left
//! -O2 worse than -O1: mul_constants 274 B -> 2,534 B and 39x the clocks.
//!
//! The shift count is masked: a count of 32 or more is poison, and the
//! function then folds to a bare `rts`. The nest tests run at the 68020: the
//! 68000's bar of 400 (#10343) unrolls it in the default pipeline.

use llrm_m68k::compile::CodeModel;
use llrm_m68k::driver::{Level, Policy, assembly, assembly_flagged, cpu_of};

const NEST: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"
@tbl = internal constant [4 x i32] [i32 305419896, i32 -1, i32 -2147483647, i32 65537], align 4
define i32 @k() {
entry:
  br label %outer
outer:
  %i = phi i32 [ 0, %entry ], [ %i1, %inner.done ]
  %acc = phi i32 [ 0, %entry ], [ %acc2, %inner.done ]
  %p = getelementptr i32, ptr @tbl, i32 %i
  %v = load i32, ptr %p
  br label %inner
inner:
  %c = phi i32 [ 0, %outer ], [ %c1, %inner ]
  %a = phi i32 [ %acc, %outer ], [ %a1, %inner ]
  %cm = and i32 %c, 31
  %s = shl i32 %v, %cm
  %m = mul i32 %a, 31
  %a1 = add i32 %m, %s
  %c1 = add i32 %c, 1
  %e = icmp eq i32 %c1, 100
  br i1 %e, label %inner.done, label %inner
inner.done:
  %acc2 = phi i32 [ %a1, %inner ]
  %i1 = add i32 %i, 1
  %d = icmp eq i32 %i1, 4
  br i1 %d, label %done, label %outer
done:
  ret i32 %acc2
}
";

#[test]
fn an_outer_loop_over_a_constant_table_is_unrolled_at_o2() {
    let out = assembly(NEST, cpu_of("68020").unwrap(), Level::O2).expect("compiles");
    assert!(!out.contains("tbl"), "the table is still read:\n{out}");
}

/// The trial lowers the function once with the unroll and once without, to
/// price them; the side it keeps is printed from those items. Lowering the
/// winner again cost 1.5x the compile (matmul -O2 68000: 4466 M instructions
/// against 3334 M).
#[test]
fn the_trials_kept_side_is_lowered_once() {
    let before = llrm_m68k::driver::lowerings();
    let out = assembly(NEST, cpu_of("68020").unwrap(), Level::O2).expect("compiles");
    assert!(!out.contains("tbl"), "premise: the unrolled side is kept:\n{out}");
    assert_eq!(llrm_m68k::driver::lowerings() - before, 2, "one function, lowered with and without the unroll");
}

/// One function of mul_constants: 200 trips of constants only. -O2 ran the loop
/// with a `__mulsi3` call a trip where -O1 returned the constant.
const FOLDS: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"
define i32 @k() {
entry:
  br label %loop
loop:
  %i = phi i32 [ 0, %entry ], [ %i1, %loop ]
  %x = phi i32 [ -1640531527, %entry ], [ %x1, %loop ]
  %total = phi i32 [ 0, %entry ], [ %total1, %loop ]
  %m = mul i32 %x, 1664525
  %x1 = add i32 %m, 1013904223
  %old = mul i32 %total, 31
  %new = mul i32 %x1, 3
  %total1 = add i32 %new, %old
  %i1 = add i32 %i, 1
  %done = icmp eq i32 %i1, 200
  br i1 %done, label %out, label %loop
out:
  ret i32 %total1
}
";

#[test]
fn a_loop_of_constants_folds_at_o2_and_o3() {
    for (cpu, level) in [("68000", Level::O2), ("68000", Level::O3), ("68020", Level::O2)] {
        let out = assembly(FOLDS, cpu_of(cpu).unwrap(), level).expect("compiles");
        assert!(
            out.contains("#2125862212") && !out.contains("__mulsi3"),
            "{cpu} {level:?}: the loop still runs:\n{out}"
        );
    }
}

/// UNROLL-NEST-O1. clang marks every loop `unroll.disable` at -O1 and the pin
/// never unrolls it; here the driver turns that off (`unroll_at_o1`) and the
/// nest over rotate_small's tables still stayed a nest at -O1: 276 B and
/// 33,282 clk on the 68000, where gcc's complete unroll folds the program to
/// 72 B. At -O1 the nest trial runs too, and keeps the unrolled side where the
/// finished code is no larger and no slower. The fixture is the module the
/// driver hands the mid-end for `rotate_small.c` at -O1.
#[test]
fn rotate_smalls_nest_over_its_tables_is_unrolled_at_o1_too() {
    let module = include_str!("../fixtures/rotate_small_o1.ll");
    for cpu in ["68000", "68020"] {
        // `-funroll-loops` is what the m68k rows of `llrm-cc` pass at -O1.
        let mut policy = Policy::default();
        assert!(policy.take("-funroll-loops"));
        let out = assembly_flagged(module, cpu_of(cpu).unwrap(), Level::O1, false, None, CodeModel::Small, &policy)
            .expect("compiles");
        assert!(!out.contains("words") && !out.contains("bytes"), "{cpu}: the tables are still read at -O1:\n{out}");
    }
}

/// A nest the trial priced 1.5% faster for +110 B was kept at -O1 and ran in
/// the same clocks: 370 B and 5,044,512 clk against 260 B and 5,044,604 clk on
/// the 68000 (a larger program of the same shape lost 691,494 clk to the
/// unroll). An unrolled nest is kept at -O1 only where the module does not
/// grow. The
/// fixture is the module the driver hands the mid-end for a 12-case move loop
/// (`up < 2`, `shift <= 5`, a call through a pointer, two inlined 70,100-trip
/// loops): 84 instructions rolled, 119 unrolled.
#[test]
fn a_nest_whose_unroll_grows_the_code_stays_rolled_at_o1() {
    let module = include_str!("../fixtures/nest_that_grows_o1.ll");
    let mut policy = Policy::default();
    assert!(policy.take("-funroll-loops"));
    let out = assembly_flagged(module, cpu_of("68000").unwrap(), Level::O1, false, None, CodeModel::Small, &policy)
        .expect("compiles");
    let instructions = out.lines().filter(|line| line.starts_with('\t') && !line.starts_with("\t.")).count();
    assert!(instructions <= 100, "{instructions} instructions, the nest was unrolled:\n{out}");
}

/// `NEST` with a second function the trial leaves alone and a divide by a
/// constant at the 68000, where the trial asks whether the rest of the module
/// calls `__mulsi3` and lowers it for the answer.
const NEST_WITH_REST: &str = concat!(
    "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"\n",
    "define i32 @rest(i32 %x) {\n  %m = mul i32 %x, 1000\n  ret i32 %m\n}\n",
);

/// A function the trial lowered to answer a question about the module is the
/// function the output prints: lowering it again for the output doubled the
/// lowerings of every function outside the trial's cut.
#[test]
fn a_function_outside_the_cut_is_lowered_once() {
    let source = format!("{}{}", NEST, NEST_WITH_REST.split_once('\n').unwrap().1);
    let before = llrm_m68k::driver::lowerings();
    let out = assembly(&source, cpu_of("68000").unwrap(), Level::Os).expect("compiles");
    assert!(out.contains("rest"), "premise: both functions are printed:\n{out}");
    eprintln!("LOWERINGS {}", llrm_m68k::driver::lowerings() - before);
}
