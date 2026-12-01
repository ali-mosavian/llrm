//! The pin's early MachineLICM moves `xor %a, 77777` (a parameter by a
//! constant) out of its loop; the m68k driver had none, so the `eori.l` ran
//! every trip.

use llrm_m68k::compile::{Options, text_with};
use llrm_m68k::dagisel::hooks::Cpu;

fn text(shared_licm: bool) -> String {
    let mut module = llrm_mir::parse::module(include_str!("../fixtures/licm_invariant.ll")).expect("parses");
    llrm_mir::parse::upgrade_lifetimes(&mut module);
    let options = Options { direct_copies: true, shared_licm, ..Options::default() };
    text_with(&module, "f", Cpu::M68000, options).expect("compiles")
}

/// Whether the `eori.l` comes before the loop's label.
fn xor_before_loop(asm: &str) -> bool {
    let at = |needle: &str| {
        asm.lines().position(|line| line.contains(needle)).unwrap_or_else(|| panic!("no {needle}:\n{asm}"))
    };
    at("eori.l") < at(".LBB0_1:")
}

/// The premise: without the stage the xor is in the loop.
#[test]
fn without_licm_the_xor_runs_every_trip() {
    let asm = text(false);
    assert!(!xor_before_loop(&asm), "the shape changed:\n{asm}");
}

#[test]
fn with_licm_the_xor_of_a_parameter_is_made_before_the_loop() {
    let asm = text(true);
    assert!(xor_before_loop(&asm), "the xor stayed in the loop:\n{asm}");
}

/// A loop entered from a block that also leaves elsewhere has no preheader.
/// The shared stage made one on that edge (#11018), and the host refused the
/// block it cannot map back: "f: a stage changed the number of blocks", a
/// compile refusal at both CPUs (foldload's byte copy, `mid_end: false`).
#[test]
fn a_loop_with_no_preheader_compiles_with_the_shared_licm() {
    const NO_PREHEADER: &str = "define i32 @f(i32 %a, i32 %n) {
entry:
  %e = icmp sgt i32 %n, 0
  br i1 %e, label %l, label %x
l:
  %i = phi i32 [ 0, %entry ], [ %i1, %l ]
  %s = phi i32 [ 0, %entry ], [ %s1, %l ]
  %k = xor i32 %a, 77777
  %s1 = add i32 %s, %k
  %i1 = add i32 %i, 1
  %c = icmp slt i32 %i1, %n
  br i1 %c, label %l, label %x
x:
  %r = phi i32 [ 0, %entry ], [ %s1, %l ]
  ret i32 %r
}";
    let ir = format!("target datalayout = \"{}\"\n{NO_PREHEADER}", llrm_m68k::kernels::DATALAYOUT);
    let module = llrm_mir::parse::module(&ir).expect("parses");
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let options = Options { mid_end: false, shared_licm: true, ..Options::default() };
        if let Err(why) = text_with(&module, "f", cpu, options) {
            panic!("{cpu:?}: {why}");
        }
    }
}
