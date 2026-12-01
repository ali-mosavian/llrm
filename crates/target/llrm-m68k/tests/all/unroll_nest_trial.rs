//! The pin's -O2: a loop with a subloop is held to the target's full-unroll
//! threshold (32) and its cost analysis never judges it. UNROLL-NEST-TRIAL
//! compiled the module again with such a nest unrolled at -O2 and -O3 and kept
//! it where the code priced better; it is dropped (2026-12-01): QB m68k 68020
//! -O2/-O3 was 3,154 / 3,042 B larger with it and its clocks equal within
//! noise (0.9993). The nest over a constant table below stays a loop at -O2,
//! with one lowering.
//!
//! The shift count is masked: a count of 32 or more is poison, and the
//! function then folds to a bare `rts`. At the 68020: the 68000's bar of 400
//! (#10343) unrolls the nest in its default pipeline.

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

/// The trial unrolled this nest at -O2 (the table folded away): 3 KB of QB
/// for no clocks.
#[test]
fn an_outer_loop_over_a_constant_table_stays_a_loop_at_o2() {
    let out = assembly(NEST, cpu_of("68020").unwrap(), Level::O2).expect("compiles");
    assert!(out.contains("tbl"), "the nest was unrolled at -O2:\n{out}");
}

/// No trial at -O2: the function is lowered once, not once with and once
/// without the unroll.
#[test]
fn a_nest_at_o2_is_lowered_once() {
    let before = llrm_m68k::driver::lowerings();
    assembly(NEST, cpu_of("68020").unwrap(), Level::O2).expect("compiles");
    assert_eq!(llrm_m68k::driver::lowerings() - before, 1, "one function, one lowering");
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
