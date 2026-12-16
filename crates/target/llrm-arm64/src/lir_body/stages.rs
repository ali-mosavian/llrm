//! Each shared machine phase run on the producer's body, one function at a
//! time (`LLRM_ARM64_STAGES=1`): what the phase did, or the first x86 fact it
//! met. The body is the selector's, phis and all, so the phases before
//! `PhiElimination` read SSA. A refused phase is skipped and the next one gets
//! the last good body, so every phase reports once per function.

use std::cell::RefCell;
use std::rc::Rc;

use llrm_codegen::backend::classes::RegisterClasses;
use llrm_codegen::backend::lanes::enter;
use llrm_codegen::backend::{cpu::tuned_for, peep::Rules, shadow::Selector, target::Segments};
use llrm_codegen::flow::{self, Checked};
use llrm_codegen::model::lir::LirBody;
use llrm_lir::registers::Regs;
use llrm_target::Target;

use crate::description::Arm64;

/// A phase's outcome on one function.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stage {
    pub name: String,
    pub outcome: Outcome,
    /// The instructions the body has after the phase.
    pub insns: usize,
    /// Whether the phase changed any instruction: "ran" on a body it had
    /// nothing to do with is no evidence the phase works for the target.
    pub changed: bool,
}

fn shape(body: &LirBody) -> Vec<String> {
    body.iter_insns().map(|insn| format!("{:?}", insn.what)).collect()
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Outcome {
    /// Ran and returned a well-formed body.
    Ran,
    /// Ran; the verifier's complaints are all the producer's own (the first
    /// is shown), not the phase's.
    Inherited(String),
    /// Not run: its input is not SSA.
    NotRun,
    /// The phase refused (`module::kind: message`).
    Refused(String),
    /// The phase returned a body the verifier rejects.
    Malformed(String),
    /// The phase panicked (`file:line: message`).
    Panicked(String),
}

thread_local! {
    static WHERE: RefCell<String> = const { RefCell::new(String::new()) };
    /// The target's register classes: they depend on the target alone, and
    /// were rebuilt for each of the four phase runs of a function.
    static CLASSES: Rc<RegisterClasses> = Rc::new(made());
    #[cfg(test)]
    static CLASSES_BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn made() -> RegisterClasses {
    #[cfg(test)]
    CLASSES_BUILT.with(|built| built.set(built.get() + 1));
    RegisterClasses::of(&Arm64)
}

/// How many times this thread made the classes, for the tests.
#[cfg(test)]
pub(super) fn classes_built() -> usize {
    CLASSES_BUILT.with(std::cell::Cell::get)
}

fn classes() -> Rc<RegisterClasses> {
    CLASSES.with(Rc::clone)
}

/// Run every kept phase over `body`; the last good body is returned with each
/// phase's outcome.
pub fn run(body: LirBody) -> Result<(LirBody, Vec<Stage>), String> {
    let arch = Arm64;
    let profile = tuned_for(&arch, "generic", false)?;
    let regs = llrm_lir::registers::Regs(arch.registers());
    let segments = Segments::of(&arch.machine(), regs, arch.operand_bytes());
    let classes = classes();
    let omitted: Vec<&str> = arch.omitted_phases().iter().map(|(name, _)| *name).collect();
    let phases = flow::machine_with(
        &Default::default(),
        None,
        None,
        None,
        false,
        profile,
        &segments,
        &classes,
        &Rules::NONE,
        &arch.frame_registers(),
        Selector::Old,
        &omitted,
    )?;
    let roles = &arch.layout().spaces.roles;
    // The lane table is per thread: without it the phases read x86's.
    let _file = enter(Regs(&crate::REGISTER_INFO));
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|info| {
        let at = info.location().map(|at| format!("{}:{}", at.file(), at.line())).unwrap_or_default();
        WHERE.with(|cell| *cell.borrow_mut() = at);
    }));
    // The phases up to PhiElimination read SSA and it makes the first body that
    // is not.
    let ssa_phases = phases.iter().position(|phase| phase.class_name() == "PhiElimination").unwrap_or(0);
    let mut body = body;
    let produced = complaints(&body, true, roles);
    let function_name = body.name.clone();
    let mut shown = shape(&body);
    let mut stages = vec![Stage {
        name: "Produced".into(),
        outcome: produced
            .first()
            .map_or(Outcome::Ran, |first| Outcome::Malformed(format!("{} complaints, first: {first}", produced.len()))),
        insns: shown.len(),
        changed: false,
    }];
    for (at, mut phase) in phases.into_iter().enumerate() {
        let name = phase.class_name().to_owned();
        let input = body.clone();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            flow::checked(input, phase.as_mut(), at <= ssa_phases, None, &classes, &segments, &arch)
        }));
        let outcome = match result {
            Ok(Ok(out)) => {
                let now = complaints(&out, at < ssa_phases, roles);
                let new = now.iter().find(|one| !produced.contains(one));
                let outcome = match (new, now.first()) {
                    (Some(new), _) => Outcome::Malformed(new.clone()),
                    (None, Some(first)) => Outcome::Inherited(first.clone()),
                    (None, None) => Outcome::Ran,
                };
                body = out;
                outcome
            }
            Ok(Err(Checked::Refused(why))) => {
                Outcome::Refused(format!("{}::{}: {}", why.module, why.kind, why.message))
            }
            Ok(Err(Checked::Malformed(why))) => Outcome::Malformed(why.0),
            Err(payload) => {
                let message = payload
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| payload.downcast_ref::<&str>().map(|text| (*text).to_owned()))
                    .unwrap_or_default();
                Outcome::Panicked(format!("{}: {message}", WHERE.with(|cell| cell.borrow().clone())))
            }
        };
        let now = shape(&body);
        if std::env::var("LLRM_ARM64_STAGES_DUMP").is_ok_and(|want| want == name) {
            eprintln!("=== {name} @{} before\n{}\n=== after\n{}", function_name, shown.join("\n"), now.join("\n"));
        }
        stages.push(Stage { name, outcome, insns: now.len(), changed: now != shown });
        shown = now;
    }
    std::panic::set_hook(previous);
    Ok((body, stages))
}

/// The shared phases the pin runs first on the selected SSA body
/// (`addMachineSSAOptimization` up to `addILPOpts`): early tail duplication,
/// then the phi and dead-instruction clean-ups it leaves.
const EARLY_SSA: [&str; 3] = ["EarlyTailDuplicate", "OptimizePHIs", "DeadMachineInstructionElim"];

/// Run [`EARLY_SSA`] on `function`, phis and all, and put the result back in
/// its place. `size` is `-Os`. A phase that refuses the body is skipped; one
/// that breaks it is an error.
pub fn run_early(
    function: &mut crate::mfunc::MFunc,
    size: bool,
) -> Result<(), String> {
    run_shared(function, size, &EARLY_SSA)
}

/// The shared `MachineSink` then `PhiElimination` on `function`, as the pin
/// runs them. `LoweredPHIs` gives identical phis one register, so a dispatch
/// copied into every handler's predecessors makes one copy per value. `size`
/// is `-Os`.
pub fn eliminate_phis(
    function: &mut crate::mfunc::MFunc,
    size: bool,
) -> Result<(), String> {
    run_shared(function, size, &["MachineSink", "PhiElimination"])
}

/// The shared phases named in `wanted`, in pipeline order, on `function`.
fn run_shared(
    function: &mut crate::mfunc::MFunc,
    size: bool,
    wanted: &[&str],
) -> Result<(), String> {
    let arch = Arm64;
    let profile = tuned_for(&arch, "generic", size)?;
    let regs = llrm_lir::registers::Regs(arch.registers());
    let segments = Segments::of(&arch.machine(), regs, arch.operand_bytes());
    let classes = classes();
    let omitted: Vec<&str> = arch.omitted_phases().iter().map(|(name, _)| *name).collect();
    let phases = flow::machine_with(
        &Default::default(),
        None,
        None,
        None,
        false,
        profile,
        &segments,
        &classes,
        &Rules::NONE,
        &arch.frame_registers(),
        Selector::Old,
        &omitted,
    )?;
    let _file = enter(Regs(&crate::REGISTER_INFO));
    let mut lowered = super::to_lir(function).map_err(|super::Unmapped(form)| format!("unmapped form {form}"))?;
    let mut ran = 0;
    // The body is SSA until `PhiElimination` has run: its output is checked as
    // phi-free code, each value of a shared incoming register written in
    // several blocks.
    let mut in_ssa = true;
    for mut phase in phases.into_iter() {
        if ran == wanted.len() {
            break;
        }
        if wanted[ran] != phase.class_name() {
            continue;
        }
        ran += 1;
        in_ssa &= phase.class_name() != "PhiElimination";
        match flow::checked(lowered.body.clone(), phase.as_mut(), in_ssa, None, &classes, &segments, &arch) {
            Ok(body) => lowered.body = body,
            Err(Checked::Refused(_)) => {}
            Err(Checked::Malformed(why)) => return Err(format!("{}: {}", wanted[ran - 1], why.0)),
        }
    }
    *function = super::from_lir(&lowered, function)
        .map_err(|super::Unmapped(form)| format!("@{}: no way back for {form}", function.name))?;
    Ok(())
}

/// One tab-separated line per phase, for a corpus tally.
pub fn report(
    function: &str,
    stages: &[Stage],
) -> String {
    let mut out = String::new();
    for (at, stage) in stages.iter().enumerate() {
        let (word, why) = match &stage.outcome {
            Outcome::Ran => ("ran", ""),
            Outcome::Inherited(why) => ("inherited", why.as_str()),
            Outcome::NotRun => ("notrun", "input is not SSA"),
            Outcome::Refused(why) => ("refused", why.as_str()),
            Outcome::Malformed(why) => ("malformed", why.as_str()),
            Outcome::Panicked(why) => ("panicked", why.as_str()),
        };
        out.push_str(&format!(
            "STAGE\t{at}\t{}\t{function}\t{word}\t{}\t{}\t{}\n",
            stage.name,
            stage.insns,
            u8::from(stage.changed),
            why.replace('\n', " ")
        ));
    }
    out
}

/// Run the phases on `function`'s producer body and print the report.
pub fn observe(function: &crate::mfunc::MFunc) -> Result<(), String> {
    let lowered = super::to_lir(function).map_err(|super::Unmapped(form)| format!("unmapped form {form}"))?;
    let (_, stages) = run(lowered.body)?;
    eprint!("{}", report(&function.name, &stages));
    let (copy_webs, mixed) = multiple_definitions(function);
    eprintln!("DEFS\t{}\t{copy_webs}\t{mixed}", function.name);
    Ok(())
}

/// The verifier's complaints about `body`, each without its position (an
/// instruction's place moves between phases; the complaint stays).
fn complaints(
    body: &LirBody,
    in_ssa: bool,
    roles: &llrm_mir::spaces::Spaces,
) -> Vec<String> {
    llrm_codegen::backend::verify::verify_for(body, in_ssa, roles)
        .into_iter()
        .map(|one| match one.split_once(' ') {
            Some((place, rest)) if place.starts_with("0x") => rest.to_owned(),
            _ => one,
        })
        .collect()
}

/// The virtual registers defined more than once: (all by copies, which is a
/// phi's lowering; some by another operation, which is not SSA either way).
fn multiple_definitions(function: &crate::mfunc::MFunc) -> (usize, usize) {
    use llrm_support::hash::HashMap;
    let mut defs: HashMap<crate::mc::visit::Reg, (usize, bool)> = HashMap::default();
    for op in function.blocks.iter().flat_map(|block| block.ops.iter()) {
        let copy = matches!(op, crate::mfunc::Op::Copy { .. });
        for register in op.defs_and_uses().0 {
            let seen = defs.entry(register).or_insert((0, true));
            seen.0 += 1;
            seen.1 &= copy;
        }
    }
    let virtual_ = |register: &crate::mc::visit::Reg| match register {
        crate::mc::visit::Reg::Gpr(crate::mc::inst::Gpr(n)) => *n >= crate::mc::inst::Gpr::FIRST_VIRTUAL,
        crate::mc::visit::Reg::Fpr(crate::mc::inst::Vreg(n)) => *n >= crate::mc::inst::Gpr::FIRST_VIRTUAL,
    };
    let many = defs.iter().filter(|(register, (count, _))| *count > 1 && virtual_(register));
    let copies = many.clone().filter(|(_, (_, only))| *only).count();
    if std::env::var("LLRM_ARM64_STAGES_MIXED").is_ok() {
        for (register, _) in many.clone().filter(|(_, (_, only))| !*only) {
            for op in function.blocks.iter().flat_map(|block| block.ops.iter()) {
                if op.defs_and_uses().0.contains(register) {
                    eprintln!("MIXED {} {register:?}: {op:?}", function.name);
                }
            }
        }
    }
    (copies, many.count() - copies)
}
