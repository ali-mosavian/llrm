//! LLVM IR to selected machine nodes: clang's front end alone makes the IR, the
//! shared mid-end optimizes it, this backend selects it. Allocation and
//! emission are not here yet.

use std::rc::Rc;

pub use llrm_codegen::driver::flags::apply_pass_flag;
use llrm_mir::program::Program;
use llrm_target::Target;
use llrm_transforms::pipeline::{Applied, Options};

use crate::dagisel::function::{Selection, select_function_with};
use crate::dagisel::hooks::Cpu;
use crate::target::Z80;

/// How far the mid-end goes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Level {
    O0,
    O1,
    O2,
    O3,
    /// -Omax: `Options::aggressive()`.
    Omax,
    Os,
    Oz,
}

impl Level {
    pub fn parse(text: &str) -> Result<Self, String> {
        use llrm_transforms::pipeline::LevelName as Name;
        Ok(match Name::parse(text)? {
            Name::O0 => Self::O0,
            Name::O1 => Self::O1,
            Name::O2 => Self::O2,
            Name::O3 => Self::O3,
            Name::Omax => Self::Omax,
            Name::Os => Self::Os,
            Name::Oz => Self::Oz,
        })
    }

    fn options(self) -> Options {
        Options { backward_threading: false, ..self.mid_end() }
    }

    fn mid_end(self) -> Options {
        match self {
            Self::O0 => Options::none(),
            Self::O1 => Options::basic(),
            Self::O2 => Options::default(),
            Self::O3 => Options::speed(),
            Self::Omax => Options::aggressive(),
            Self::Os => Options::size(),
            Self::Oz => Options::min_size(),
        }
    }
}

/// Everything a compile is told besides the IR.
#[derive(Clone)]
pub struct Request {
    pub cpu: Cpu,
    pub level: Level,
    /// `-f[no-]PASS` switches, applied to the mid-end.
    pub passes: Vec<String>,
    /// `-g`: SDCC's `C$file$line$..` labels ahead of the instructions.
    pub debug: bool,
    /// DEVIATE Z80-SLOT-CONFLICT (owner z80, exit 2027-01-14): the spill slot
    /// sent back to the frame, where the others cannot all be pushes and pops,
    /// is the one in the most load conflicts, not the one loaded. The pin has
    /// no such walk (StackSlotColoring.cpp only shares frame slots). On by
    /// default: a third candidate the allocator prices beside the first
    /// violation's two, so it is taken only where cheaper.
    /// Renewed 2026-12-15 on row Z80-SLOT-CONFLICT
    /// (docs/working/z80-deviation-rows.md); re-measure by 2027-01-07, owner
    /// z80.
    pub slot_by_conflicts: bool,
    /// The pin's block frequencies as they are, a loop of 10 trips weighing as
    /// a loop of 41 (DEVIATE Z80-BFI-TRIPS, `frequency.rs`, is the default).
    pub flat_loop_trips: bool,
    /// DEVIATE z80-oz-best-of (owner z80, exit 2027-03-13): at -Oz the module
    /// is compiled as -Oz, as -Os and as -Os without `minsize`
    /// (`optsize_only`) and the smallest is kept (module bytes, the runtime it
    /// reaches included, each candidate priced after its own unroll and LSR
    /// trials; a tie keeps -Oz). The pin's -Oz is not
    /// smaller than its -Os here: 41 of 109 corpus rows grow (+4681 B), because
    /// header duplication is off at -Oz (LoopRotation.cpp#L80) and the
    /// inline threshold is 5 (inlinecost.rs `OPT_MIN_SIZE_THRESHOLD`), and the
    /// pin has no Z80 byte cost to say where either pays. The rotation that
    /// wins depends on what LSR and the unroll do after it, which no local
    /// price sees (three single-compile rules measured, none without
    /// regressions). Cost: -Oz compiles three times (the second compile
    /// measured median +34 ms, p90 +212 ms, max +6.6 s over the corpus). The
    /// real fix is the rotation/LSR interplay; the exit date is the
    /// revisit.
    /// Renewed 2026-12-15: -Oz off minus on +7,233 B / +65.1 M T (65 of 149
    /// cells; worst memory_expansion +3,449 B); -Os and -O2 unchanged.
    /// Re-measure by 2027-01-14, owner z80.
    pub oz_best_of: bool,
    /// DEVIATE Z80-SP-FRAME (owner z80, exit 2027-03-25): a function whose
    /// frame is addressed from SP is no larger and no slower than with IX
    /// (`sp_frame.rs`). Off, every framed function keeps IX.
    /// Renewed 2026-12-25 on row Z80-SP-FRAME-OFF (z80-deviation-rows.md).
    pub sp_frame: bool,
    /// The functions' `minsize` is dropped before the mid-end: the -Os compile
    /// `oz_best_of` weighs -Oz against. The attribute names a per-function
    /// level of its own (no peeled switch case, no balanced tree), so an -Os
    /// compile of a module clang built at -Oz was not -Os, and the best of
    /// the two never saw what -Os makes.
    pub optsize_only: bool,
    /// DEVIATE Z80-UNROLL-SPEED-TRIAL (owner z80, exit 2027-03-25): the full
    /// unroll the mid-end makes at -O2 and -O3 under this variant
    /// (`llrm_transforms::trial::SpeedUnroll`); `None`: the pin's decisions.
    /// `compile::effective` keeps the variant whose module is smaller in
    /// bytes, then in clocks.
    pub unroll_variant: Option<llrm_transforms::trial::SpeedUnroll>,
    /// DEVIATE LSR-KEY-TRIAL (owner z80, exit 2027-01-14): LSR rates by the
    /// alternate order (`Tti::lsr_alternate_order`); `compile::effective`
    /// keeps it where the module is cheaper.
    pub lsr_alternate: bool,
}

impl Request {
    pub fn new(level: Level) -> Self {
        Self {
            cpu: Cpu::Z80,
            level,
            passes: Vec::new(),
            debug: false,
            slot_by_conflicts: true,
            flat_loop_trips: false,
            oz_best_of: true,
            sp_frame: true,
            optsize_only: false,
            unroll_variant: None,
            lsr_alternate: false,
        }
    }
}

/// `text` without the lines MIR's reader leaves out of LLVM (`target triple`,
/// comments) and `dso_local`.
fn without_triple(text: &str) -> String {
    text.lines()
        .filter(|line| !line.starts_with("target triple") && !line.starts_with(';'))
        .map(|line| line.replace(" dso_local", ""))
        .collect::<Vec<_>>()
        .join("\n")
}

/// `text` through the mid-end at the request's level.
pub fn program(
    text: &str,
    request: &Request,
) -> Result<Program, String> {
    MID_END_RUNS.with(|runs| runs.set(runs.get() + 1));
    let unrolled = || {
        let made = || llrm_transforms::trial::with_speed_unroll(request.unroll_variant, || program_of(text, request));
        if request.lsr_alternate { llrm_transforms::trial::with_lsr_alternate_order(made) } else { made() }
    };
    let made = unrolled();
    let decisions = llrm_transforms::trial::take_speed_unrolls();
    SPEED_UNROLLS.with(|count| count.set(decisions));
    // The mid-end's module as printed, hashed: kept for a compile that made
    // unroll decisions (what a variant could change), and compared by a
    // variant's compile (`with_unrolled`).
    let earlier = UNROLLED.with(|held| held.borrow().clone());
    let wanted = !earlier.is_empty()
        || (request.unroll_variant.is_none() && matches!(request.level, Level::O2 | Level::O3) && decisions.any());
    let printed = made
        .as_ref()
        .ok()
        .filter(|_| wanted)
        .map(
            |program| {
                use std::hash::{Hash, Hasher};
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                program.modules.iter().for_each(|module| llrm_mir::print::module(module).hash(&mut hasher));
                let instructions = program
                    .modules
                    .iter()
                    .flat_map(|module| &module.globals)
                    .filter_map(|global| global.function())
                    .map(|function| function.instruction_count())
                    .sum();
                Fingerprint { hash: hasher.finish(), instructions }
            },
        );
    FINGERPRINT.with(|held| held.set(printed));
    if let (Some(base), Some(now)) = (earlier.first(), printed) {
        if llrm_support::env_set("LLRM_DEBUG_UNROLL") {
            eprintln!(
                "unroll {:?}: {} instructions against {}",
                request.unroll_variant, now.instructions, base.instructions
            );
        }
        if earlier.iter().any(|one| one.hash == now.hash) {
            return Err(UNCHANGED.to_owned());
        }
        if now.instructions > base.instructions + UNROLL_TRIAL_GROWTH {
            return Err(GROWN.to_owned());
        }
    }
    made
}

pub use llrm_transforms::walk::SizeRow;

/// The size audit of one program: per function, the bytes `function_bytes`
/// says it will be against the bytes it is written as
/// (`tests/size_calibration.rs`).
pub fn size_audit(
    text: &str,
    request: &Request,
) -> Result<Vec<SizeRow>, String> {
    let built = program(text, request)?;
    let costs = built.target.trial_costs();
    let module = &built.modules[0];
    let mut rows: Vec<SizeRow> = module
        .functions()
        .filter(|(_, _, function)| !function.is_declaration())
        .map(|(_, global, function)| SizeRow {
            name: global.name.as_deref().unwrap_or("?").to_owned(),
            model: llrm_transforms::walk::function_bytes(module, &built.layout, &costs, function),
            written: 0,
            counts: llrm_transforms::walk::operation_counts(module, &built.layout, function, &costs),
        })
        .collect();
    for (name, bytes) in crate::compile::function_sizes(text, request)? {
        if let Some(row) = rows.iter_mut().find(|row| row.name == name) {
            row.written = i64::from(bytes);
        }
    }
    Ok(rows)
}

/// What a mid-end module is, for comparing a variant's to the base compile's:
/// its text hashed, and its instructions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fingerprint {
    pub hash: u64,
    pub instructions: usize,
}

/// What [`program`] says of a variant whose mid-end made the module an earlier
/// compile's made.
pub const UNCHANGED: &str = "the unroll variant leaves the module as it is";

/// What [`program`] says of a variant whose mid-end made a module of more than
/// [`UNROLL_TRIAL_GROWTH`] instructions beyond the base compile's: its
/// selection, the bulk of a compile, is not run.
pub const GROWN: &str = "the unroll variant makes a module of far more instructions";

/// The instructions a variant's module may have beyond the base compile's and
/// still be selected: a compile-time budget of Z80-UNROLL-SPEED-TRIAL. The
/// variants that won on the corpus add at most 518 (byval_struct -O2, 76 B to
/// 31 B); fcmp_all and div_constants_short -O2 add 2076 and 1549 and their wide
/// variants are 90% and 16% bigger in bytes.
pub const UNROLL_TRIAL_GROWTH: usize = 1000;

/// Runs `body` with `earlier` (the [`mid_end_fingerprint`] of the base compile
/// and of the variants after it) as the modules a variant's compile must differ
/// from: a variant that comes out as one of them fails with [`UNCHANGED`], one
/// far bigger than the base with [`GROWN`], both before the selection.
pub fn with_unrolled<T>(
    earlier: &[Fingerprint],
    body: impl FnOnce() -> T,
) -> T {
    let before = UNROLLED.with(|held| held.replace(earlier.to_vec()));
    let value = body();
    UNROLLED.with(|held| held.replace(before));
    value
}

/// The data text of the module the last [`selections_with_alternatives`] made.
pub fn data_of_last_selection() -> Option<Result<String, String>> {
    DATA_OF_LAST.with(|held| held.borrow_mut().take())
}

/// The mid-end runs on this thread since the last call.
pub fn take_mid_end_runs() -> usize {
    MID_END_RUNS.with(std::cell::Cell::take)
}

/// The hash of the module the last [`program`] made, kept where it made unroll
/// decisions at -O2 and up.
pub fn mid_end_fingerprint() -> Option<Fingerprint> {
    FINGERPRINT.with(std::cell::Cell::get)
}

thread_local! {
    static MULTI_RECURSIVE: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    static DATA_OF_LAST: std::cell::RefCell<Option<Result<String, String>>> = const { std::cell::RefCell::new(None) };
    static MID_END_RUNS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static FINGERPRINT: std::cell::Cell<Option<Fingerprint>> = const { std::cell::Cell::new(None) };
    static UNROLLED: std::cell::RefCell<Vec<Fingerprint>> = const { std::cell::RefCell::new(Vec::new()) };
    static SPEED_UNROLLS: std::cell::Cell<llrm_transforms::trial::UnrollDecisions> =
        const { std::cell::Cell::new(llrm_transforms::trial::UnrollDecisions { made: 0, refused: 0, inlined: 0, unswitched: 0, trial_inlined: 0, ungated: 0, lsr_orders: 0 }) };
}

/// The full-unroll decisions the last [`program`] made at -O2 and up: what an
/// `unroll_variant` could change.
pub fn speed_unrolls_made() -> llrm_transforms::trial::UnrollDecisions {
    SPEED_UNROLLS.with(std::cell::Cell::get)
}

fn program_of(
    text: &str,
    request: &Request,
) -> Result<Program, String> {
    let mut module = llrm_mir::parse::module(&without_triple(text)).map_err(|error| error.to_string())?;
    module.refuse_aliases("the z80")?;
    llrm_mir::parse::upgrade_lifetimes(&mut module);
    let layout = Z80.layout().datalayout;
    match module.datalayout.as_deref() {
        Some(stated) if stated == layout => {}
        Some(stated) => return Err(format!("the module's datalayout `{stated}` is not the Z80's `{layout}`")),
        None => return Err(format!("the module states no datalayout; the Z80's is `{layout}`")),
    }
    if request.level != Level::O0 {
        MULTI_RECURSIVE.with(|held| *held.borrow_mut() = crate::prepare::multi_recursive(&module));
    }
    if request.optsize_only {
        for global in &mut module.globals {
            if let llrm_mir::module::GlobalKind::Function(function) = &mut global.kind {
                function
                    .attrs
                    .retain(
                        |attr| !matches!(
                            attr,
                            llrm_mir::opcode::Attribute::Flag(one) if one == "minsize"
                        ),
                    );
            }
        }
    }
    if request.debug {
        llrm_mir::dbgimport::types_and_globals(&mut module);
    }
    let mut program = Program::new(vec![module], machine())?;
    if request.level != Level::O0 {
        let dump = std::env::var_os("LLRM_MIR_STAGES").filter(|one| !one.is_empty()).map(Into::into);
        let mut options = request.level.options();
        // No zero- or sign-extending load: the compare of a loaded byte stays a
        // byte compare (`cp #255`), not a word compare of its extension.
        options.extload = false;
        // The DAG builder plans the switch (clusters, table header), as the pin
        // does. DEVIATE Z80-SWITCH-ROWS (owner z80, exit 2027-01-14):
        // against the mid-end lowering, switch_jump_table Os +4 B,
        // switch_table_holes Os +2 B and Oz +82k T,
        // compound_assignment_types Os/Oz +2 B. Layout and allocation
        // noise after the pin's own plan; no pass is wrong.
        // Renewed 2026-12-15 on switch_jump_table Os +4 B, switch_table_holes
        // Os +2 B (first recorded in #8214, 2026-11-08); re-measure by
        // 2027-01-07, owner z80.
        options.lower_switches = false;
        // Bytes first at every level: a recursive callee is a loop before the
        // inliner prices it, as at -Os (DEVIATE TRE-O1, owner z80, exit
        // 2027-01-14).
        options.tail_recursion_early = true;
        // The runtime's `strlen` (`cpir`): LoopIdiomRecognize may form a call.
        // and `memcmp` (SDCC's libc has no `bcmp`).
        options.library = llrm_mir::libfunc::Routine::stated(["strlen", "memcmp"], |name| format!("_{name}"), 0);
        for flag in &request.passes {
            apply_pass_flag(&mut options, flag);
        }
        llrm_transforms::pipeline::applied(&mut program, &Applied { options, only: None, llc_side_only: false, dump })?;
        program.modules.iter_mut().try_for_each(llrm_transforms::memsetpattern::expanded_stepping)?;
        program.modules.iter_mut().for_each(crate::prepare::mark_long_multiplies);
        program.modules.iter_mut().for_each(crate::prepare::mark_constant_fills);
        program.modules.iter_mut().for_each(crate::prepare::mark_wide_shifts);
        program.modules.iter_mut().for_each(crate::prepare::mark_long_shifts);
        program.modules.iter_mut().for_each(crate::prepare::mark_word_products);
        program.modules.iter_mut().for_each(crate::prepare::mark_wide_divides);
        if request.level != Level::O0 {
            program.modules.iter_mut().for_each(crate::prepare::mark_word_chains);
        }
    } else {
        llrm_transforms::pipeline::unoptimized(&mut program)?;
    }
    // The pin lowers `llvm.is.constant` at every level; -O0 reaches here with
    // the call.
    program.modules.iter_mut().try_for_each(llrm_transforms::lowerconstantintrinsics::module_lowered)?;
    Ok(program)
}

/// Every function `text` defines, selected: its name and the result, or why it
/// was refused.
pub fn selections(
    text: &str,
    request: &Request,
) -> Result<Vec<(String, Result<Selection, String>)>, String> {
    Ok(selections_both(text, request)?.into_iter().map(|(name, source, _)| (name, source)).collect())
}

/// [`selections`] with the DAG scheduled by `Source` and again by `ILP`
/// (DEVIATE Z80S1, in `dagisel/pipeline.rs`): the mid-end runs once.
pub fn selections_both(
    text: &str,
    request: &Request,
) -> Result<Vec<Selected>, String> {
    Ok(selections_with_alternatives(text, request)?.0)
}

/// A function's name and its selection scheduled by `Source` and by `ILP`.
pub type Selected = (String, Result<Selection, String>, Result<Selection, String>);

/// [`selections_both`], and again the functions that call `__mulsi3` for
/// their long multiplies, selected with the multiplies by `2^k +- 1` left as
/// shifts and an add: the caller keeps whichever form is smaller in the
/// allocated function (`compile::lines_in`).
pub fn selections_with_alternatives(
    text: &str,
    request: &Request,
) -> Result<(Vec<Selected>, Vec<Selected>), String> {
    selections_reusing(text, request, None).map(|(main, alternatives, _)| (main, alternatives))
}

// What the mid-end made of each function of a module, hashed by its text.
thread_local! {
    /// The functions [`selections_reusing`] selected (not took from `reuse`),
    /// in order.
    static SELECTED_NAMES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The functions selected since the last call: one run of the selection for
/// each.
pub fn take_selected_names() -> Vec<String> {
    SELECTED_NAMES.with(|held| std::mem::take(&mut *held.borrow_mut()))
}

pub type Digests = std::rc::Rc<llrm_support::hash::HashMap<String, u64>>;

/// The selections of an earlier compile of the module. DEVIATE LSR-KEY-TRIAL
/// (owner z80, exit 2027-01-14): the twin compile of a module differs from the
/// base in the functions whose loops LSR rated by the other order; the
/// others come out of the mid-end as they were, so what was selected for them
/// is kept (the selection is the bulk of a compile).
pub struct Reuse<'a> {
    pub main: &'a [Selected],
    pub alternatives: &'a [Selected],
    pub digests: &'a Digests,
}

/// What follows a function's name in the name of an alternative that is
/// another form of it than the multiply's: the divide's speed routines
/// (`DIVIDE`), and those with the multiply's form (`BOTH`).
pub const EXTRA: char = '\u{1}';
pub const DIVIDE: &str = "div";
pub const BOTH: &str = "both";

/// [`selections_with_alternatives`], taking from `reuse` the selections of the
/// functions the mid-end left as it left them there, and the digests of this
/// compile's functions.
pub fn selections_reusing(
    text: &str,
    request: &Request,
    reuse: Option<Reuse>,
) -> Result<(Vec<Selected>, Vec<Selected>, Digests), String> {
    let mut program = program(text, request)?;
    // the module's data text, from the mid-end this compile ran:
    // `compile::kept_data_text` is not made to run it again
    DATA_OF_LAST.with(|held| *held.borrow_mut() = Some(crate::data::text_of(&program)));
    program.modules.iter_mut().for_each(crate::prepare::split_phi_edges);
    let module = &program.modules[0];
    let names: Vec<String> = module
        .globals
        .iter()
        .filter(|global| global.function().is_some_and(|one| !one.is_declaration()))
        .filter_map(|global| global.name.as_deref().map(str::to_owned))
        .collect();
    let digests: Digests = std::rc::Rc::new(
        llrm_mir::print::functions(module)
            .into_iter()
            .map(|(name, body)| {
                use std::hash::{Hash, Hasher};
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                body.hash(&mut hasher);
                (name, hasher.finish())
            })
            .collect(),
    );
    let kept = |name: &str| {
        reuse
            .as_ref()
            .filter(|before| before.digests.get(name).is_some() && before.digests.get(name) == digests.get(name))
    };
    let select_form = |module: &llrm_mir::module::Module, name: &str| {
        crate::dagisel::function::FLAT_LOOP_TRIPS.with(|one| one.set(request.flat_loop_trips));
        crate::dagisel::pipeline::STRICT_LEVEL
            .with(|one| one.set(matches!(request.level, Level::O1 | Level::Os | Level::Oz)));
        let one = select_function_with(module, name, request.cpu, request.level != Level::O0);
        crate::dagisel::pipeline::STRICT_LEVEL.with(|one| one.set(false));
        one
    };
    // A form whose long adds became carry ops is also selected with them left
    // to the generic expansion, kept on the
    // selection (`Selection::generic`): the allocated function is the cheaper
    // of the two (`compile::lines_of`). DEVIATE Z80-CARRY-PRICE (owner z80,
    // exit 2027-01-14): the pin's `ExpandIntRes_ADDSUB` takes the carry ops
    // whenever `UADDO_CARRY` is legal and prices nothing; `adc hl, rr` ties
    // each sum to `hl`, which costs spills where several longs are live
    // (register_upper_half -Os +28 B; call_keeps -O1 all-calls form +65 B).
    // The selection is scheduled by `Source` and by `ILP` from one DAG.
    // Renewed 2026-12-15 on register_upper_half -Os +28 B, call_keeps -O1 +65 B
    // (first recorded in #8968, 2026-11-11); re-measure by 2027-01-07,
    // owner z80.
    let select =
        |module: &llrm_mir::module::Module, name: &str| -> (Result<Selection, String>, Result<Selection, String>) {
            SELECTED_NAMES.with(|held| held.borrow_mut().push(name.to_owned()));
            crate::dagisel::pipeline::CARRY_OPS.with(|count| count.set(0));
            let mut one = select_form(module, name);
            if crate::dagisel::pipeline::CARRY_OPS.with(std::cell::Cell::get) > 0 {
                crate::dagisel::pipeline::GENERIC_CARRY.with(|flag| flag.set(true));
                let generic = select_form(module, name);
                crate::dagisel::pipeline::GENERIC_CARRY.with(|flag| flag.set(false));
                if let (Ok(one), Ok(generic)) = (&mut one, generic) {
                    one.generic = Some(Box::new(generic));
                }
            }
            match one {
                Ok(one) => {
                    let ilp = one.scheduled_by_ilp();
                    (Ok(one), Ok(ilp))
                }
                Err(why) => (Err(why.clone()), Err(why)),
            }
        };
    // A function with the routine for its long multiplies
    // (`prepare::mark_long_multiplies`) is also selected the other way: a
    // sized one with every multiply inline (`DECOMPOSE_MULS`), an unsized one
    // (at -O1 only) with every multiply a call (`CALL_MULS`); a lone multiply
    // is inline in a sized function and its call is the other form, the
    // widening product of two shorts being 163 B of partial products against
    // the call (`dot` -Os 504 B, -O1 341 B); the caller prices the two
    // (`compile::decomposed_functions`). Returns (sized, the other form is
    // inline).
    let calls_the_routine = |name: &str| -> Option<(bool, bool)> {
        module
            .globals
            .iter()
            .find_map(
                |global| {
                    let one = global.function().filter(|_| global.name.as_deref() == Some(name))?;
                    let sized = ["optsize", "minsize"].into_iter().any(|attr| llrm_mir::memory::has(&one.attrs, attr));
                    let lone = llrm_mir::memory::has(&one.attrs, crate::prepare::LONE_MULTIPLY);
                    (llrm_mir::memory::has(&one.attrs, crate::prepare::LONG_MULTIPLY) || lone)
                        .then_some((sized, sized && !lone))
                },
            )
    };
    // A function with a constant-count `memset`
    // (`prepare::mark_constant_fills`) is also selected with each such fill
    // an inline `ldir` fill (`INLINE_FILLS`); the caller prices the two with
    // the routine linked once.
    let has_fills = |name: &str| -> bool {
        module.globals.iter().any(|global| {
            global.function().is_some_and(|one| {
                global.name.as_deref() == Some(name) && llrm_mir::memory::has(&one.attrs, crate::prepare::CONSTANT_FILL)
            })
        })
    };
    // A function with a variable 64-bit shift (`prepare::mark_wide_shifts`) is
    // also selected with each such shift an in-place loop
    // (`INLINE_SHIFTS`); the caller prices the two with the routine linked
    // once.
    let has_shifts = |name: &str| -> bool {
        module.globals.iter().any(|global| {
            global.function().is_some_and(|one| {
                global.name.as_deref() == Some(name) && llrm_mir::memory::has(&one.attrs, crate::prepare::WIDE_SHIFT)
            })
        })
    };
    // A function with a constant shift of a long (`prepare::mark_long_shifts`)
    // is also selected with each such shift the routine's call
    // (`CALL_SHIFTS`); the caller prices the two with the routine linked once.
    let has_long_shifts = |name: &str| -> bool {
        module.globals.iter().any(|global| {
            global.function().is_some_and(|one| {
                global.name.as_deref() == Some(name) && llrm_mir::memory::has(&one.attrs, crate::prepare::LONG_SHIFT)
            })
        })
    };
    // A function with the product of two zero-extended words
    // (`prepare::mark_word_products`) is also selected with each such product
    // the routine's call (`CALL_PRODUCTS`); the caller prices the two.
    let has_products = |name: &str| -> bool {
        module.globals.iter().any(|global| {
            global.function().is_some_and(|one| {
                global.name.as_deref() == Some(name) && llrm_mir::memory::has(&one.attrs, crate::prepare::WORD_PRODUCT)
            })
        })
    };
    // A function with a long divide (`prepare::mark_wide_divides`) is also
    // selected with the speed routines in a function tuned for size
    // (`SPEED_ROUTINES`).
    let has_divides = |name: &str| -> bool {
        module.globals.iter().any(|global| {
            global.function().is_some_and(|one| {
                global.name.as_deref() == Some(name) && llrm_mir::memory::has(&one.attrs, crate::prepare::WIDE_DIVIDE)
            })
        })
    };
    let main: Vec<Selected> = names
        .iter()
        .map(|name| {
            if let Some(before) = kept(name)
                && let Some(held) = before.main.iter().find(|(one, ..)| one == name)
            {
                return held.clone();
            }
            let (source, ilp) = select(module, name);
            (name.clone(), source, ilp)
        })
        .collect();
    let mut alternatives: Vec<Selected> = names
        .iter()
        .flat_map(|name| -> Vec<Selected> {
            if let Some(before) = kept(name) {
                return before
                    .alternatives
                    .iter()
                    .filter(|(one, ..)| {
                        one == name || one.strip_prefix(name.as_str()).is_some_and(|rest| rest.starts_with(EXTRA))
                    })
                    .cloned()
                    .collect();
            }
            // The all-calls form is priced bytes first at every level (it was
            // -O1 only: at 1 B = 3 T the static loop weights, about
            // 5x under the measured ones, made -368 B for +5970 T look like a
            // gain on call_keeps).
            let fills = has_fills(name);
            let shifts = has_shifts(name);
            let divides = has_divides(name);
            // a function has one alternative: the lone multiply's call does not
            // take it from the speed routines of a long divide
            // (copy_runs -Os: size routine, 953 -> 767 B, 204k -> 729k T)
            let muls = calls_the_routine(name)
                .filter(|(sized, _)| *sized || request.level != Level::O0)
                .filter(|(sized, inline)| !(*sized && !inline && divides));
            let call_shifts = has_long_shifts(name);
            let products = has_products(name);
            if muls.is_none() && !fills && !shifts && !divides && !call_shifts && !products {
                return Vec::new();
            }
            let switch = muls.map(|(_, decompose)| {
                if decompose { &crate::dagisel::pipeline::DECOMPOSE_MULS } else { &crate::dagisel::pipeline::CALL_MULS }
            });
            if let Some(switch) = switch {
                switch.with(|one| one.set(true));
            }
            crate::dagisel::pipeline::INLINE_FILLS.with(|one| one.set(fills));
            crate::dagisel::pipeline::INLINE_SHIFTS.with(|one| one.set(shifts));
            crate::dagisel::pipeline::CALL_SHIFTS.with(|one| one.set(call_shifts));
            crate::dagisel::pipeline::CALL_PRODUCTS.with(|one| one.set(products));
            // the alternative is one switch for every reason a function has
            // one: the speed routines ride along with the shifts (data_int64
            // -Os: a divide beside constant shifts was never priced with the
            // speed routine), not with a multiply's form, which would also
            // carry the divide's price
            crate::dagisel::pipeline::SPEED_ROUTINES
                .with(|one| one.set(divides && muls.is_none() && !fills && !products));
            let (source, ilp) = select(module, name);
            let selected = (name.clone(), source, ilp);
            crate::dagisel::pipeline::INLINE_FILLS.with(|one| one.set(false));
            crate::dagisel::pipeline::INLINE_SHIFTS.with(|one| one.set(false));
            crate::dagisel::pipeline::CALL_SHIFTS.with(|one| one.set(false));
            crate::dagisel::pipeline::CALL_PRODUCTS.with(|one| one.set(false));
            crate::dagisel::pipeline::SPEED_ROUTINES.with(|one| one.set(false));
            if let Some(switch) = switch {
                switch.with(|one| one.set(false));
            }
            let mut found = vec![selected];
            // A sized function with a multiply alternative and a long divide
            // has the divide's speed routines as an alternative of
            // their own (`DIVIDE`) and beside the multiply's
            // (`BOTH`): the module chooser takes the divide's
            // first, the multiply's over it (`compile::settled`), so neither
            // axis holds the function's one slot (bench/switch
            // -Os).
            let alone = !fills && !shifts && !call_shifts && !products;
            if let (true, true, Some((true, decompose))) = (divides, alone, muls) {
                let switch = if decompose {
                    &crate::dagisel::pipeline::DECOMPOSE_MULS
                } else {
                    &crate::dagisel::pipeline::CALL_MULS
                };
                crate::dagisel::pipeline::SPEED_ROUTINES.with(|one| one.set(true));
                let (source, ilp) = select(module, name);
                found.push((format!("{name}{EXTRA}{DIVIDE}"), source, ilp));
                switch.with(|one| one.set(true));
                let (source, ilp) = select(module, name);
                found.push((format!("{name}{EXTRA}{BOTH}"), source, ilp));
                switch.with(|one| one.set(false));
                crate::dagisel::pipeline::SPEED_ROUTINES.with(|one| one.set(false));
            }
            found
        })
        .collect();
    // A function that calls itself twice is also selected without the
    // tail-recursion elimination (`prepare::multi_recursive`): the caller
    // keeps the loop or the plain recursion, whichever the module price
    // says. DEVIATE Z80-TRE-PRICE (owner x87-b, exit 2027-03-24, checked
    // 2026-12-24): the pin eliminates unpriced, and its x86 pays a spill
    // for the carried values where the z80 pays a frame access of 3 B.
    let recursive = MULTI_RECURSIVE.with(|held| std::mem::take(&mut *held.borrow_mut()));
    let wanted: Vec<&String> = recursive
        .iter()
        .filter(|name| names.contains(name) && !alternatives.iter().any(|(one, ..)| one == *name))
        .collect();
    if !wanted.is_empty() {
        let mut without = request.clone();
        without.passes.push("-fno-optimize-sibling-calls".to_owned());
        if let Ok(mut plain) = program_of(text, &without) {
            plain.modules.iter_mut().for_each(crate::prepare::split_phi_edges);
            let plain = &plain.modules[0];
            let convention = |module: &llrm_mir::module::Module, name: &str| {
                module.named(name).and_then(|id| module.global(id).function()).map(|one| one.calling_convention)
            };
            for name in wanted {
                if convention(module, name).is_none() || convention(module, name) != convention(plain, name) {
                    continue;
                }
                let (source, ilp) = select(plain, name);
                alternatives.push((name.clone(), source, ilp));
            }
        }
        MULTI_RECURSIVE.with(|held| held.borrow_mut().clear());
    }
    // the key of each form's finished lines: the function's text, and for an
    // alternative form another one
    let stamp = |forms: &mut Vec<Selected>, salt: u64| {
        for (name, source, ilp) in forms.iter_mut() {
            let Some(&digest) = digests.get(name.as_str()) else { continue };
            for form in [source, ilp].into_iter().filter_map(|form| form.as_mut().ok()) {
                let mut at = Some(form);
                while let Some(one) = at {
                    one.digest = digest ^ salt;
                    at = one.generic.as_deref_mut();
                }
            }
        }
    };
    let (mut main, mut alternatives) = (main, alternatives);
    stamp(&mut main, 0);
    stamp(&mut alternatives, 0x9e37_79b9_7f4a_7c15);
    Ok((main, alternatives, digests))
}

/// The cost model the mid-end reads: the pin's `opt` with no target, whose
/// `Basic` TargetTransformInfo prices the loop-idiom, inline and
/// strength-reduction decisions.
pub fn machine() -> Rc<dyn llrm_mir::target::Machine> {
    Rc::new(Z80Machine)
}

/// `opcosts.txt`.
pub static DESCRIPTION: std::sync::LazyLock<llrm_target::opcosts::Description> = std::sync::LazyLock::new(|| {
    llrm_target::opcosts::Description::parse(include_str!("opcosts.txt")).expect("opcosts.txt parses")
});

struct Z80Machine;

impl llrm_mir::target::Machine for Z80Machine {
    /// The Z80 shifts by one bit per instruction: a variable count is
    /// `__ashlhi3`.
    fn variable_shift_legal(&self) -> bool {
        false
    }

    fn foreign_span(
        &self,
        selectors: (i64, i64),
        offsets: (i64, i64),
        width: i64,
    ) -> Option<(i64, i64)> {
        llrm_mir::target::Neutral.foreign_span(selectors, offsets, width)
    }

    fn spaces(&self) -> llrm_mir::spaces::Spaces {
        llrm_mir::target::Neutral.spaces()
    }

    fn costs(&self) -> llrm_mir::target::OperationCosts {
        crate::clocks::sheet()
    }

    /// One unit an operation, as `costs()` was before it stated T-states: the
    /// pin's thresholds read instruction units, and the size decisions
    /// defaulted to `costs()` (-Os grew copy_runs +362 B reading T-states as
    /// bytes).
    fn size_costs(&self) -> llrm_mir::target::OperationCosts {
        llrm_mir::target::OperationCosts { jump_table: 4, ..llrm_mir::target::Neutral.costs() }
    }

    /// The prices of the Os inline trial's byte estimate (`function_bytes`).
    fn trial_costs(&self) -> llrm_mir::target::OperationCosts {
        crate::clocks::trial_bytes()
    }

    /// Real code bytes for the decisions weighed at a rate (`opcosts.txt`).
    fn byte_costs(&self) -> llrm_mir::target::OperationCosts {
        DESCRIPTION.size_costs()
    }

    /// The speed trial's growth is priced in the bytes the backend writes
    /// (`clocks::calibrate`), the table the size trial uses: the forms' own
    /// bytes are 0.54 of them, so a copy of `sum` that grew the code by
    /// 98 B read as growing it by 4.
    fn speed_trial_costs(&self) -> llrm_mir::target::OperationCosts {
        crate::clocks::trial_bytes()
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

    fn tti(&self) -> Option<Rc<dyn llrm_mir::tti::Tti>> {
        Some(Rc::new(crate::tti::Z80Tti::new()))
    }

    fn max_alloca_align(&self) -> Option<u64> {
        Some(crate::MAX_ALIGN)
    }

    /// `DYNAMIC_STACKALLOC` masks the address.
    fn honors_dynamic_alloca_align(&self) -> bool {
        true
    }

    fn tuning(&self) -> llrm_mir::target::Tuning {
        llrm_mir::target::Tuning {
            max_stores_per_memcpy: MEMCPY_STORES,
            max_stores_per_memcpy_opt_size: MEMCPY_STORES,
            max_stores_per_memset: memset_stores(),
            max_stores_per_memset_opt_size: memset_stores(),
            ..llrm_mir::target::Tuning::PIN
        }
    }
}

/// `MaxStoresPerMemcpy` (and `...OptSize`): the word copies a constant `memcpy`
/// may be before it is an `ldir`.
///
/// DEVIATE Z80-MEMCPY-LIMIT (owner z80, exit 2027-01-14): the pin's x86
/// default is 8 at speed and 4 at size (`Tuning::PIN`, `TargetLoweringBase`),
/// where a copied word is a load and a store with a displacement. Here a word
/// is 8 B / 52 T through `hl` and `de` and 12 B / 76 T between frame slots,
/// against an `ldir` block of 11 B to 20 B and 21 T a byte: one word is cheaper
/// in both bytes and clocks, two are dearer in both (`tests/memcpy_limit.rs`
/// prices it). Reason: variadic copied a 12 B struct argument twice as 6 word
/// pairs, 72 B each. Exit: none; the number is the target's price, as m16's
/// `Dos::tuning` is.
/// Renewed 2026-12-15 on tests/memcpy_limit.rs prices it (a 12 B struct copy
/// was 72 B) (first recorded in #8831, 2026-11-10); re-measure by 2027-01-07,
/// owner z80.
const MEMCPY_STORES: usize = 1;

/// `MaxStoresPerMemset` at every level (the pin's X86 values: 16, 8 at size):
/// one store of the widest width, then the fill is an `ldir`. The pin's x86
/// limits (16 at speed, 8 at size) count 4-byte stores, which are two word
/// stores of 3 B each through IX here: a 34 B zero fill was 102 B against an
/// `ldir` fill of 13 B for 1.1% of its clocks (huffman_decode -O1 +70 B over
/// the -Os form). At -O2/-O3 too: a 64 B row fill stored inline was 224 B and
/// slower than its `ldir` (fill_nest 601 B against 348 B, +5 k T; 3 T a byte
/// does not pay for 213 B), and memory_expansion -4576 B, rep_count -409 B, +18
/// k T in all.
///
/// DEVIATE Z80-MEMSET-LIMIT (owner z80, exit 2027-01-14), as
/// Z80-MEMCPY-LIMIT.
/// Renewed 2026-12-15 on row Z80-MEMSET-LIMIT
/// (docs/working/z80-deviation-rows.md); re-measure by 2027-01-07, owner z80.
const MEMSET_STORES: usize = 1;

fn memset_stores() -> usize {
    MEMSET_STORES
}

thread_local! {
    /// Parses of a module's text for its source file since the last
    /// [`take_source_parses`].
    static SOURCE_PARSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The parses made by [`source_of`] and [`sources_of`] on this thread since
/// the last call.
pub fn take_source_parses() -> usize {
    SOURCE_PARSES.with(|one| one.replace(0))
}

/// The source file of the unit's `!DICompileUnit` and the line function `name`
/// starts at (its `!DISubprogram`'s `scopeLine`), if `text` has them.
pub fn source_of(
    text: &str,
    name: &str,
) -> Option<(String, Option<u32>)> {
    SOURCE_PARSES.with(|one| one.set(one.get() + 1));
    let module = llrm_mir::parse::module(&without_triple(text)).ok()?;
    let (file, _) = llrm_mir::dbgimport::unit_file(&module)?;
    let line = module.named(name).and_then(|id| module.subprogram_line(module.global(id).function()?));
    Some((file, line))
}

/// [`source_of`] for every function of the module, from one parse.
pub fn sources_of(text: &str) -> llrm_support::hash::HashMap<String, (String, Option<u32>)> {
    SOURCE_PARSES.with(|one| one.set(one.get() + 1));
    let mut out = llrm_support::hash::HashMap::default();
    let Ok(module) = llrm_mir::parse::module(&without_triple(text)) else { return out };
    let Some((file, _)) = llrm_mir::dbgimport::unit_file(&module) else { return out };
    for global in &module.globals {
        let Some(name) = global.name.as_deref() else { continue };
        let Some(function) = global.function() else { continue };
        out.insert(name.to_owned(), (file.clone(), module.subprogram_line(function)));
    }
    out
}

/// SDCC's size and spelling of a debug type, as the `.adb` writes it: the class
/// and then the sign (`SI:S` int, `SI:U` unsigned int, `SC:U` char, `DG,SC:U`
/// pointer to char); none for one it has no spelling for.
pub(crate) fn sdcc_type(
    module: &llrm_mir::module::Module,
    id: llrm_mir::module::MetadataId,
) -> Option<(i64, String)> {
    use llrm_mir::debuginfo::{Kind, Scalar, read_type};
    let one = read_type(module, id)?;
    match one.kind {
        Kind::Scalar => {
            let (size, class, sign) = match Scalar::from_value(&one.name)? {
                Scalar::Void => (0, "SV", "S"),
                // DW_ATE_signed_char says signed, whatever SDCC's plain char is
                Scalar::Char | Scalar::Int8 => (1, "SC", "S"),
                Scalar::UInt8 => (1, "SC", "U"),
                Scalar::Int16 => (2, "SI", "S"),
                Scalar::UInt16 => (2, "SI", "U"),
                Scalar::Int32 => (4, "SL", "S"),
                Scalar::UInt32 => (4, "SL", "U"),
                Scalar::Float32 => (4, "SF", "S"),
                _ => return None,
            };
            Some((size, format!("{class}:{sign}")))
        }
        Kind::Pointer => Some((2, format!("DG,{}", sdcc_type(module, one.target?)?.1))),
        _ => None,
    }
}

/// The module's `.adb` (ASxxxx debug records, which sdld merges into the
/// `.cdb`): the module, then each defined function with its result type.
/// None without debug info. The lines come from the `C$` symbols.
pub fn adb(
    text: &str,
    request: &Request,
) -> Option<String> {
    use llrm_spike_mf::VariablePlace;
    let mut program = program(text, request).ok()?;
    program.modules.iter_mut().for_each(crate::prepare::split_phi_edges);
    let module = &program.modules[0];
    let (file, _) = llrm_mir::dbgimport::unit_file(module)?;
    let stem = file.rsplit_once('.').map_or(file.as_str(), |(stem, _)| stem);
    let mut out = format!("M:{stem}\n");
    for one in llrm_mir::debuginfo::functions(module) {
        let procedure = llrm_mir::debuginfo::read_type(module, one.r#type)?;
        let result = match procedure.target {
            Some(result) => sdcc_type(module, result)?.1,
            None => "SV:S".to_owned(),
        };
        let size = 2;
        out.push_str(&format!("F:G${}$0_0$0({{{size}}}DF,{result}),C,0,0,0,0,0\n", one.function));
        out.push_str(&format!("S:G${}$0_0$0({{{size}}}DF,{result}),C,0,0\n", one.function));
        let Ok(selection) = select_function_with(module, &one.function, request.cpu, request.level != Level::O0) else {
            continue;
        };
        // Frame objects sit below IX, the locals first (`expand::layout`).
        let mut below = 0;
        let ends: Vec<i64> = selection
            .locals
            .iter()
            .map(|&bytes| {
                below += bytes;
                below
            })
            .collect();
        for (at, variable) in selection.variables.iter().enumerate() {
            let Some((size, spelling)) = sdcc_type(module, variable.r#type) else { continue };
            let place = match variable.place {
                VariablePlace::Register(register) => format!("R,0,0,{}", crate::expand::register_list(register)),
                VariablePlace::Frame { index, offset } => {
                    format!("B,1,{}", offset - ends.get(index as usize).copied().unwrap_or(0))
                }
            };
            out.push_str(&format!(
                "S:L{stem}.{}${}$1_0${at}({{{size}}}{spelling}),{place}\n",
                one.function, variable.name
            ));
        }
    }
    // A function the module calls but does not define: a symbol of its own.
    for one in llrm_mir::debuginfo::declarations(module) {
        let procedure = llrm_mir::debuginfo::read_type(module, one.r#type)?;
        let result = match procedure.target {
            Some(result) => sdcc_type(module, result)?.1,
            None => "SV:S".to_owned(),
        };
        out.push_str(&format!("S:G${}$0_0$0({{2}}DF,{result}),C,0,0\n", one.function));
    }
    Some(out)
}
