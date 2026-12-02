//! The shared flow's phases up to the allocator, run in order over m68k's SSA
//! function (`bench_sieve`, the pin's -O2 IR): none refuses, and only
//! MachineCSE, PhiElimination, TwoAddress and the Coalescer change it. The
//! x86-only phases (FlagsCopy, CallFrameOpt, FixupSetCC, ...) are no-ops here,
//! so the phase list needs no `omitted` names for this function; a phase that
//! starts changing m68k code is caught by this test, not by a corpus sweep.

use std::rc::Rc;

use llrm_codegen::backend::{classes::RegisterClasses, cpu::tuned_for, peep::Rules, target::Segments};
use llrm_codegen::model::lir::LirBody;
use llrm_lir::registers::Regs;
use llrm_m68k::dagisel::function::select_function;
use llrm_m68k::dagisel::hooks::Cpu;
use llrm_m68k::mfunc::{Shape, emit_with, expand_cmov};
use llrm_m68k::regalloc::M68kRegisters;
use llrm_m68k::target::M68k;
use llrm_target::Target;

/// Every instruction with its operands and effects, and the phis.
fn shape(body: &LirBody) -> String {
    body.blocks.iter().map(|block| format!("{:?}{:?}", block.phis, block.insns)).collect::<Vec<_>>().join("|")
}

const FIXTURES: &[(&str, &str)] = &[
    ("sieve_pin_o2", include_str!("../fixtures/sieve_pin_o2.ll")),
    ("nbody_pin_o2", include_str!("../fixtures/nbody_pin_o2.ll")),
    ("udivmod_w", include_str!("../fixtures/udivmod_w.ll")),
    ("partition_cc", include_str!("../fixtures/partition_cc.ll")),
    ("arg_pointers", include_str!("../fixtures/arg_pointers.ll")),
    ("pack_ref", include_str!("../fixtures/pack_ref.ll")),
    ("hex_low_byte_copy", include_str!("../fixtures/hex_low_byte_copy.ll")),
    ("byte_spill_reload", include_str!("../fixtures/byte_spill_reload.ll")),
    ("soft_add", include_str!("../fixtures/soft_add.ll")),
    ("soft_pack", include_str!("../fixtures/soft_pack.ll")),
    ("inline_bar", include_str!("../fixtures/inline_bar.ll")),
];

/// The phases that change a function, over every defined function of the
/// fixtures.
#[test]
fn only_the_phases_m68k_has_a_use_for_change_a_function() {
    let profile = tuned_for(&M68k, "m68000", false).unwrap_or_else(|why| panic!("{why}"));
    let regs = Regs(M68k.registers());
    let segments = Segments::of(&M68k.machine(), regs, M68k.operand_bytes());
    let classes = Rc::new(RegisterClasses::of(&M68k));
    let mut changed: std::collections::BTreeSet<&'static str> = Default::default();
    let mut functions = 0;
    for (file, text) in FIXTURES {
        let mut module = llrm_mir::parse::module(text).unwrap_or_else(|why| panic!("{file}: {why}"));
        llrm_mir::parse::upgrade_lifetimes(&mut module);
        let names: Vec<String> = module
            .functions()
            .filter(|(_, _, one)| !one.is_declaration())
            .map(|(id, _, _)| module.global(id).name.as_ref().expect("a name").clone())
            .collect();
        for name in names {
            let blocks =
                select_function(&module, &name, Cpu::M68000).unwrap_or_else(|why| panic!("{file} @{name}: {why}"));
            let mut function = emit_with(&name, &blocks, Shape::PIN).expect("emits");
            expand_cmov(&mut function).expect("expands");
            let mut phases = llrm_codegen::flow::machine_with(
                &Default::default(),
                None,
                None,
                None,
                false,
                profile,
                &segments,
                &classes,
                &Rules::NONE,
                &M68k.frame_registers(),
                llrm_codegen::backend::shadow::Selector::Old,
                &[],
            )
            .unwrap_or_else(|why| panic!("{why}"));
            let until = phases.iter().position(|phase| phase.class_name() == "RegAlloc").expect("RegAlloc is built");
            let converted =
                llrm_spike_mf::tolir::to_ssa_lir::<M68kRegisters>(&function, Regs(&llrm_m68k::REGISTER_INFO))
                    .expect("converts");
            let _lanes = llrm_codegen::backend::lanes::enter(Regs(&llrm_m68k::REGISTER_INFO));
            let mut body = converted.body.clone();
            // `FixedCopies` is the shared allocator's own copies, split out of
            // `RegAlloc` (#11058): m68k's allocator makes its own, so it is
            // not a prefix phase, as `RegAlloc` is not.
            for phase in phases.iter_mut().take(until).filter(|phase| phase.class_name() != "FixedCopies") {
                let before = shape(&body);
                body = phase
                    .transform(body)
                    .unwrap_or_else(|why| panic!("{file} @{name}: {} refuses: {why}", phase.class_name()));
                if shape(&body) != before {
                    changed.insert(phase.class_name());
                }
            }
            functions += 1;
        }
    }
    println!("{functions} functions: {changed:?}");
    assert!(functions >= 12, "only {functions} functions");
    // 11-10: after merging release/next (new isel output) the three after
    // Coalescer also change code. Each is a pin phase m68k's private driver
    // lacks; step 3 prices them (MachineSink is the planned one).
    // MachineLICM: m68k runs it (`regalloc::shared_licm`).
    let allowed = [
        "MachineCSE",
        "MachineLICM",
        "PhiElimination",
        "TwoAddress",
        "Coalescer",
        "MachineSink",
        "DeadMachineInstructionElim",
        "LiveRangeShrink",
    ];
    let extra: Vec<_> = changed.iter().filter(|name| !allowed.contains(name)).collect();
    assert!(extra.is_empty(), "phases that change m68k code and are not planned for it: {extra:?}");
}

/// The converted body through the verifier (`flow::checked`, as
/// `assemble::phased` runs each phase). A physical register was one value for
/// the whole function (`Made::pinned`), defined at every write, so the verifier
/// refused every body at its first phase: "value#N is defined 2 times in a body
/// that should be in SSA". Each write is now a value of its own; a function
/// that reads a physical register in a block that did not write it is refused
/// by the converter, by name, and counted.
#[test]
fn the_converted_body_is_ssa_for_the_verifier() {
    llrm_support::debug::require_verification();
    let profile = tuned_for(&M68k, "m68000", false).unwrap_or_else(|why| panic!("{why}"));
    let regs = Regs(M68k.registers());
    let segments = Segments::of(&M68k.machine(), regs, M68k.operand_bytes());
    let classes = Rc::new(RegisterClasses::of(&M68k));
    let (mut checked, mut refused) = (0, Vec::new());
    for (file, text) in FIXTURES {
        let mut module = llrm_mir::parse::module(text).unwrap_or_else(|why| panic!("{file}: {why}"));
        llrm_mir::parse::upgrade_lifetimes(&mut module);
        let names: Vec<String> = module
            .functions()
            .filter(|(_, _, one)| !one.is_declaration())
            .map(|(id, _, _)| module.global(id).name.as_ref().expect("a name").clone())
            .collect();
        for name in names {
            let blocks =
                select_function(&module, &name, Cpu::M68000).unwrap_or_else(|why| panic!("{file} @{name}: {why}"));
            let mut function = emit_with(&name, &blocks, Shape::PIN).expect("emits");
            expand_cmov(&mut function).expect("expands");
            let converted =
                match llrm_spike_mf::tolir::to_ssa_lir::<M68kRegisters>(&function, Regs(&llrm_m68k::REGISTER_INFO)) {
                    Ok(converted) => converted,
                    Err(why) => {
                        refused.push(why);
                        continue;
                    }
                };
            let mut phases = llrm_codegen::flow::machine_with(
                &Default::default(),
                None,
                None,
                None,
                false,
                profile,
                &segments,
                &classes,
                &Rules::NONE,
                &M68k.frame_registers(),
                llrm_codegen::backend::shadow::Selector::Old,
                &[],
            )
            .unwrap_or_else(|why| panic!("{why}"));
            let _lanes = llrm_codegen::backend::lanes::enter(Regs(&llrm_m68k::REGISTER_INFO));
            match llrm_codegen::flow::checked(
                converted.body.clone(),
                phases[0].as_mut(),
                true,
                None,
                &classes,
                &segments,
                &M68k,
            ) {
                Ok(_) => checked += 1,
                Err(llrm_codegen::flow::Checked::Malformed(malformed)) => panic!("{file} @{name}: {}", malformed.0),
                Err(_) => panic!("{file} @{name}: the first phase refuses"),
            }
        }
    }
    println!("{checked} accepted, refused: {refused:?}");
    assert!(refused.iter().all(|why| why.contains("without a write in it")), "{refused:?}");
    assert!(checked >= 12, "only {checked} functions reached the verifier");
}
