//! LLVM IR to an arm64 object: `llc`'s job over `opt`'s. Clang's front end
//! alone makes the IR (`-O2 -Xclang -disable-llvm-passes`); the shared mid-end
//! pipeline optimizes it for the machine; the arm64 backend selects, allocates
//! and encodes.

use std::rc::Rc;

use llrm_codegen::driver::trialrun::{Candidate, Trials, run};
use llrm_mir::program::Program;
use llrm_transforms::pipeline::{Applied, Options};

use crate::machine::{Arm64Machine, Platform};

mod stages;

/// `text`, LLVM IR, without the lines and words MIR's reader leaves out of
/// LLVM (`target triple`, comments, `dso_local`), and the triple it stated.
pub fn without_triple(text: &str) -> (Option<String>, String) {
    let mut triple = None;
    let mut kept = String::with_capacity(text.len());
    // The words are one line's, so the text is rewritten once, and only if one
    // is there.
    let rewritten;
    let text = if text.contains(" dso_local") || text.contains(" = ptrtoaddr ") {
        rewritten = text.replace(" dso_local", "").replace(" = ptrtoaddr ", " = ptrtoint ");
        rewritten.as_str()
    } else {
        text
    };
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("target triple") {
            triple = rest.split('"').nth(1).map(str::to_owned);
            continue;
        }
        if line.starts_with(';') {
            continue;
        }
        // DEVIATE 4: newer clang's `ptrtoaddr` is read as `ptrtoint` (the same
        // where a pointer and its address are one width); MIR refuses the
        // instruction on purpose.
        kept.push_str(line);
        kept.push('\n');
    }
    (triple, kept)
}

/// The platform whose triple `triple` is.
pub fn platform_of(triple: &str) -> Option<Platform> {
    if triple.starts_with("arm64-apple-") || triple.starts_with("aarch64-apple-") {
        Some(Platform::Darwin)
    } else if triple.starts_with("aarch64-") && triple.contains("linux") {
        Some(Platform::Linux)
    } else {
        None
    }
}

/// The platform of an AArch64 `triple` that names none (`aarch64--`): Linux,
/// the pin's default; `None` for another architecture.
pub fn platform_or_default(triple: &str) -> Option<Platform> {
    platform_of(triple).or_else(|| matches!(triple.split('-').next()?, "aarch64" | "arm64").then_some(Platform::Linux))
}

/// `text` read as a program for `platform`, its datalayout the platform's.
pub fn program(
    text: &str,
    platform: Platform,
) -> Result<Program, String> {
    let (_, text) = without_triple(text);
    let parsing = llrm_support::debug::span("arm64 parse IR");
    let mut module = llrm_mir::parse::module(&text).map_err(|error| error.to_string())?;
    drop(parsing);
    llrm_mir::parse::upgrade_lifetimes(&mut module);
    // Atomics are calls the mid-end moves nothing across; the selector makes
    // them instructions.
    llrm_mir::atomic::hidden(&mut module)?;
    match module.datalayout.as_deref() {
        Some(stated) if stated == platform.datalayout() => {}
        Some(stated) => {
            return Err(format!(
                "the module's datalayout `{stated}` is not {:?}'s `{}`",
                platform,
                platform.datalayout()
            ));
        }
        None => {
            return Err(format!("the module states no datalayout; {:?}'s is `{}`", platform, platform.datalayout()));
        }
    }
    Program::new(vec![module], Rc::new(Arm64Machine { platform }))
}

/// How far the mid-end goes: gcc's and clang's `-O` levels, as `llc` takes
/// them.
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
    /// The level `-O<text>` names.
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
        // The pin's AArch64 pass config adds the atomic tidy at every level but
        // -O0.
        Options { atomic_cfg_tidy: true, lower_switches: false, ..self.generic_options() }
    }

    fn generic_options(self) -> Options {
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

/// `true` is -O2 and `false` no mid-end, as the callers that predate levels
/// pass it.
impl From<bool> for Level {
    fn from(optimize: bool) -> Self {
        if optimize { Self::O2 } else { Self::O0 }
    }
}

/// `program` through the shared mid-end at -O2.
pub fn optimized(program: &mut Program) -> Result<(), String> {
    optimized_at(program, Level::O2)
}

/// The `-f` switches of the command line (`-fno-unroll-loops`,
/// `-fno-inline=NAME`, `-fexcess-precision=`), applied to every mid-end
/// run of the process: the same parser as every other backend's `llc`.
static POLICY: std::sync::Mutex<llrm_codegen::driver::policy::Policy> =
    std::sync::Mutex::new(llrm_codegen::driver::policy::Policy::new());

/// Records `flag` if the driver passes it on to a backend; false when it is not
/// one.
pub fn pass_flag(flag: &str) -> bool {
    POLICY.lock().unwrap().take(flag)
}

/// What the pin runs before selection at every level, -O0 included: the
/// selector never sees `memset_pattern` (PreISelIntrinsicLowering), nor
/// `llvm.is.constant` and `llvm.objectsize` (LowerConstantIntrinsics).
pub fn lowered_before_selection(program: &mut Program) -> Result<(), String> {
    program.modules.iter_mut().try_for_each(llrm_transforms::memsetpattern::expanded)?;
    // `shouldExpandAtomicRMWInIR`: with LSE every operation but `nand` is an
    // instruction (`ldadd`.. `ldumax`); `nand` is a loop. The pin's loop at -O1
    // and up is `ldaxr`/`stlxr`, at -O0 a compare-exchange.
    // DEVIATE A64-NAND-CAS arm64 2027-01-31 (closes when `nand` is the pin's
    // `ldaxr`/`stlxr` loop at -O1 and up) cost +4 Ir per `fetch_nand`, i32, O1:
    // ours is the -O0 compare-exchange loop at every level.
    program
        .modules
        .iter_mut()
        .try_for_each(
            |module| llrm_transforms::atomicexpand::expanded(module, 64, |op, _| op != llrm_mir::opcode::RmwOp::Nand),
        )?;
    program.modules.iter_mut().try_for_each(llrm_transforms::lowerconstantintrinsics::module_lowered)
}

thread_local! {
    /// Whether the output carries aliases (an object does; assembly text
    /// refuses them): GlobalMerge names merged externals by alias.
    static ALIASES_OK: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// `body` where the output carries aliases only if `ok`.
fn with_aliases<T>(
    ok: bool,
    body: impl FnOnce() -> T,
) -> T {
    let before = ALIASES_OK.with(|cell| cell.replace(ok));
    let out = body();
    ALIASES_OK.with(|cell| cell.set(before));
    out
}

/// `program` through the shared mid-end at `level`.
pub fn optimized_at(
    program: &mut Program,
    level: Level,
) -> Result<(), String> {
    optimized_dumping(program, level, true)
}

/// `optimized_at`, writing the stages where `LLRM_MIR_STAGES` names only if
/// `dumped`: a trial compiles the module again and again, and the stages must
/// be the compile that was kept.
pub fn optimized_dumping(
    program: &mut Program,
    level: Level,
    dumped: bool,
) -> Result<(), String> {
    mid_end(program, level, dumped)?;
    merged_globals(program, level)
}

thread_local! {
    static MID_ENDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times this thread has run the mid-end.
pub fn mid_ends() -> usize {
    MID_ENDS.with(std::cell::Cell::get)
}

/// The mid-end at `level`, and what it leaves lowered for selection.
fn mid_end(
    program: &mut Program,
    level: Level,
    dumped: bool,
) -> Result<(), String> {
    MID_ENDS.with(|runs| runs.set(runs.get() + 1));
    let dump = std::env::var_os("LLRM_MIR_STAGES").filter(|one| !one.is_empty() && dumped).map(Into::into);
    let mut options = level.options();
    {
        let policy = POLICY.lock().unwrap();
        policy.mark(program)?;
        policy.apply(&mut options);
    }
    options.library = c_library(program);
    llrm_transforms::pipeline::applied(program, &Applied { dump, options, ..Applied::default() })?;
    lowered_before_selection(program)
}

/// What runs between the mid-end and selection on the whole program
/// (`addIRPasses`).
fn merged_globals(
    program: &mut Program,
    level: Level,
) -> Result<(), String> {
    // `addIRPasses`: GlobalMerge, after the mid-end, before selection.
    if let Some(mut merge) = program.target.global_merge(level == Level::O3) {
        // DEVIATE GM-TRIAL (`crate::trial`): the trial compile merges as the
        // pin does, nothing at -Os.
        merge.optsize_counts &= !crate::trial::unmerged();
        merge.external &= ALIASES_OK.with(std::cell::Cell::get);
        for module in &mut program.modules {
            let before = module.globals.len();
            if llrm_transforms::globalmerge::merged(module, &program.layout, &merge)? && merge.optsize_counts {
                // Each merged global leaves; one struct stays.
                crate::trial::note_merged(before + 1 - module.globals.len());
            }
        }
    }
    Ok(())
}

/// The routines the C link of this target resolves, by their IR names (the
/// object writer decorates them): what `SimplifyLibCalls` may form. The math
/// routines are those the target's library has, by the name it calls them.
fn c_library(program: &Program) -> Vec<llrm_mir::libfunc::Routine> {
    use llrm_mir::libfunc::{Generic, HOSTED_COMPARE, HOSTED_MATH, Routine, TargetLibraryInfo};
    let names = ["puts", "putchar", "fwrite", "fputc", "fputs"].into_iter().chain(HOSTED_COMPARE);
    let library = program.target.library().unwrap_or_else(|| std::rc::Rc::new(Generic::for_pointer(64)));
    let mut routines = Routine::stated(names, str::to_owned, 0);
    routines.extend(Routine::named_by(
        &TargetLibraryInfo::new(&*library),
        HOSTED_MATH.iter().copied(),
        str::to_owned,
        0,
    ));
    routines
}

/// `name` through the DAG path: the pin's table and the shared stages.
fn dag_select(
    module: &llrm_mir::module::Module,
    name: &str,
    layout: &llrm_mir::datalayout::DataLayout,
    platform: Platform,
    lines: bool,
) -> Result<crate::mfunc::MFunc, String> {
    let blocks = crate::dag::function::select_function_in(module, name, layout, platform)?;
    crate::dag::emit::emit(name, &blocks, lines)
}

/// Whether calls are priced by what their callee writes (`crate::ipra`):
/// the target opts in, `LLRM_ARM64_NO_IPRA` not set.
fn interprocedural_register_use(platform: Platform) -> bool {
    use llrm_mir::tti::Tti;
    crate::tti::AArch64::of_cpu(platform.cpu()).is_some_and(|tti| tti.interprocedural_register_use())
        && !llrm_support::env_flag!("LLRM_ARM64_NO_IPRA")
}

/// Whether `function` carries one of the attributes `names`.
fn flagged(
    function: &llrm_mir::module::Function,
    names: &[&str],
) -> bool {
    function
        .attrs
        .iter()
        .any(
            |attr| matches!(
                attr,
                llrm_mir::opcode::Attribute::Flag(flag) if names.contains(&flag.as_str())
            ),
        )
}

/// One defined function of `program`'s module, selected, allocated and
/// lowered, with the registers a call to it destroys (`crate::ipra`).
fn lower_function(
    program: &Program,
    id: llrm_mir::context::GlobalId,
    platform: Platform,
    lines: bool,
) -> Result<crate::lowered::Lowering, String> {
    llrm_mir::counts::bump(llrm_mir::counts::Event::Selections);
    let module = &program.modules[0];
    let global = module.global(id);
    let function = global.function().ok_or("not a function")?;
    let name = global.name.owned().ok_or("an unnamed function")?;
    let selecting = llrm_support::debug::span("arm64 select");
    let mut machine =
        dag_select(module, &name, &program.layout, platform, lines).map_err(|why| format!("@{name}: {why}"))?;
    drop(selecting);
    dump("Select", &machine);
    let before_allocation = llrm_support::debug::span("arm64 machine passes before allocation");
    crate::mfunc::remove_unreachable_blocks(&mut machine);
    // The pin's SSA optimizations ahead of its ILP ones (ccmp, early
    // if-conversion); an `optnone` function skips them.
    let size = flagged(function, &["minsize", "optsize"]);
    if !flagged(function, &["optnone"]) {
        llrm_support::debug::timed("arm64 early ssa", || crate::lir_body::stages::run_early(&mut machine, size))
            .map_err(|why| format!("@{name}: {why}"))?;
        dump("EarlySsa", &machine);
    }
    // `AArch64ConditionalCompares` runs just before early if-conversion and
    // skips an `optnone` function too; `LLRM_ARM64_CCMP=off` is
    // `-aarch64-enable-ccmp=false`.
    let ccmp = std::env::var("LLRM_ARM64_CCMP");
    if !flagged(function, &["optnone"]) && ccmp.as_deref() != Ok("off") {
        // `stress` is `-aarch64-stress-ccmp`: every candidate converts.
        // DEVIATE CCMP-OS (owner x87, exit 2027-03-24, checked 2026-12-24): the
        // pin takes the code-size branch of `shouldConvert` at
        // `minsize`; here at `optsize` too (-Os is optsize alone, D8).
        llrm_support::debug::timed("arm64 ccmp", || {
            crate::ccmp::run(&mut machine, flagged(function, &["minsize", "optsize"]), ccmp.as_deref() == Ok("stress"))
        });
        dump("ConditionalCompares", &machine);
    }
    // `EarlyIfConverter` skips an `optnone` function (`skipFunction`).
    if !flagged(function, &["optnone"])
        && let Some(mode) = crate::ifcvt::mode_from_env()
    {
        llrm_support::debug::timed("arm64 early if-conversion", || crate::ifcvt::run(&mut machine, mode));
        dump("EarlyIfConversion", &machine);
    }
    // The shared phases that need SSA see the body as selection made it,
    // phis and all; the private phases below see it after phi elimination.
    if llrm_support::env_flag!("LLRM_ARM64_STAGES") {
        llrm_support::debug::timed("arm64 stage observation", || crate::lir_body::stages::observe(&machine))?;
    }
    llrm_support::debug::timed("arm64 phi elimination", || {
        machine.alloc_odds = Some(crate::layout::edge_odds(module, function, &program.layout, &machine));
        let done = crate::lir_body::stages::eliminate_phis(&mut machine, size);
        machine.alloc_odds = None;
        done
    })
    .map_err(|why| format!("@{name}: {why}"))?;
    dump("PhiElimination", &machine);
    if llrm_support::env_flag!("LLRM_ARM64_VERIFY") {
        let undefined = crate::mfunc::undefined_reads(&machine);
        if !undefined.is_empty() {
            return Err(format!("@{name}: read before written: {undefined:?}"));
        }
    }
    machine.frame_pointer = llrm_codegen::backend::framefree::frame_pointer_policy(&function.attrs).map(str::to_owned);
    machine.unwind = crate::cfi::Unwind::of(function);
    let optsize = flagged(function, &["optsize", "minsize"]);
    machine.optnone = flagged(function, &["optnone"]);
    if !machine.optnone {
        llrm_support::debug::timed("arm64 preheaders", || crate::licm::make_preheaders(&mut machine, optsize));
    }
    llrm_support::debug::timed("arm64 prepass", || crate::prepass::run(&mut machine, optsize));
    dump("Prepass", &machine);
    if !llrm_support::env_flag!("LLRM_ARM64_NO_COMBINE") {
        llrm_support::debug::timed("arm64 combine", || crate::combine::run(&mut machine, optsize));
        dump("Combine", &machine);
        // The pin's MachineCSE follows its combiner: a reassociation makes a
        // sum the body may hold already.
        llrm_support::debug::timed("arm64 cse after combine", || crate::prepass::share(&mut machine, optsize));
        dump("Cse", &machine);
    }
    llrm_support::debug::timed("arm64 cmpzero", || crate::cmpzero::run(&mut machine));
    dump("CmpZero", &machine);
    llrm_support::debug::timed("arm64 flagcse", || crate::flagcse::run(&mut machine));
    dump("FlagCse", &machine);
    // The pin runs it after MachineCSE and MachineCombiner, which make the
    // value read once and the `msub` it must leave alone.
    llrm_support::debug::timed("arm64 condbrtuning", || crate::condbrtuning::run(&mut machine));
    dump("CondBrTuning", &machine);
    llrm_support::debug::timed("arm64 memcluster", || crate::memcluster::run(&mut machine));
    dump("MemCluster", &machine);
    llrm_support::debug::timed("arm64 sibcall", || crate::sibcall::run(&mut machine));
    dump("SibCall", &machine);
    machine.calls_never_return = {
        let has = |attrs: &[llrm_mir::opcode::Attribute], name: &str| {
            attrs.iter().any(|attr| matches!(attr, llrm_mir::opcode::Attribute::Flag(flag) if flag == name))
        };
        crate::frame::calls_never_return(
            &machine,
            llrm_mir::opcode::unwind_table(&function.attrs).is_some(),
            |callee| {
                module
                    .named(callee)
                    .and_then(|id| module.global(id).function())
                    .is_some_and(|called| has(&called.attrs, "noreturn") && has(&called.attrs, "nounwind"))
            },
        )
    };
    llrm_support::debug::timed("arm64 order copies", || crate::prepass::order_copies(&mut machine));
    dump("OrderCopies", &machine);
    if crate::lir_body::checking() {
        // The body carries the edge odds by block position; no pass between
        // here and the conversion adds or removes a block.
        machine.alloc_odds = Some(crate::layout::edge_odds(module, function, &program.layout, &machine));
        machine = crate::lir_body::round_trip(&machine)?;
    }
    drop(before_allocation);
    let allocating = llrm_support::debug::span("arm64 register allocation");
    // `x16`/`x17` are the lowerer's scratch pair where an offset does not
    // encode; they are the allocator's while the frame stays small. A
    // spill slot is at most 16 B, a register mostly 8: between the two
    // bounds the allocation is kept only if the frame came out small.
    let (tight, loose) =
        llrm_support::debug::timed("arm64 scratch estimate", || crate::frame::scratch_estimate(&machine));
    let snapshot = llrm_support::debug::timed("arm64 machine snapshot", || (tight && !loose).then(|| machine.clone()));
    crate::lir_view::set_frame_pointer_free(
        platform != Platform::Darwin
            && !(machine.dynamic
                || machine.realign().is_some()
                || machine.frame_address_taken
                || machine.outgoing > crate::frame::SAFE_SP_DISPLACEMENT
                || llrm_codegen::backend::framefree::keeps_frame_pointer(
                    machine.frame_pointer.as_deref(),
                    machine.calls,
                )),
    );
    crate::lir_view::set_base_pointer(machine.base_pointer());
    crate::lir_view::set_quad_callee_saved_free(!machine.calls);
    machine.alloc_odds = llrm_support::debug::timed("arm64 edge odds", || {
        Some(crate::layout::edge_odds(module, function, &program.layout, &machine))
    });
    // The shared greedy allocator, unless `LLRM_ARM64_LINEAR` asks for the
    // linear scan. A function greedy refuses is an error of the compile, as
    // on every other target, not one for the scan.
    let allocate = |machine: &mut crate::mfunc::MFunc, scratch: bool| -> Result<_, String> {
        crate::lir_view::set_scratch_free(scratch);
        if llrm_support::env_flag!("LLRM_ARM64_LINEAR") {
            return Ok(crate::regalloc::allocate(machine));
        }
        crate::lir_view::allocate(machine, optsize).map_err(|why| format!("@{name}: greedy refused: {why}"))
    };
    let mut allocation = allocate(&mut machine, tight)?;
    if let Some(before) = snapshot
        && crate::frame::frame_bound(&machine, 0) >= crate::frame::SCRATCH_FREE_BELOW
    {
        machine = before;
        allocation = allocate(&mut machine, false)?;
    }
    drop(allocating);
    dump("RegAlloc", &machine);
    let after_allocation = llrm_support::debug::span("arm64 lowering after allocation");
    crate::copyprop::run(&mut machine);
    crate::postrasink::run(&mut machine);
    dump("PostRaSink", &machine);
    let variables = crate::frame::variable_offsets(&machine, &allocation, platform == Platform::Darwin);
    let blocks = crate::frame::lower(&machine, &allocation, platform == Platform::Darwin)
        .map_err(|why| format!("@{name}: {why}"))?;
    let blocks = crate::expand_pseudo::run(blocks);
    let mut tables = crate::jumptable::tables_of(&machine);
    let dead_ends = crate::mfunc::dead_end_labels(&machine);
    let (blocks, likelihood, dead_ends) = crate::layout::fold_with_odds(
        blocks,
        &mut tables,
        &crate::layout::odds_by_label_number(
            &crate::layout::edge_odds(module, function, &program.layout, &machine),
            &machine,
        ),
        optsize,
        &crate::mfunc::returned_registers(&machine),
        &dead_ends,
        &machine.block_symbols.iter().map(|(label, _)| label.clone()).collect::<Vec<_>>(),
        &machine.indirect_jumps(),
    );
    let blocks = crate::pairs::fold(blocks);
    let mut blocks = crate::ldst_update::fold(blocks, &crate::mfunc::returned_registers(&machine), &tables);
    crate::branchrelax::run(&mut blocks).map_err(|why| format!("@{name}: {why}"))?;
    crate::jumptable::compress(&mut blocks, &mut tables).map_err(|why| format!("@{name}: {why}"))?;
    let priced = crate::trial::add(&machine, &blocks, &likelihood);
    let written = crate::ipra::written(&machine);
    drop(after_allocation);
    Ok((
        crate::emit::Function {
            tables,
            symbol: crate::data::symbol_name(platform, &name),
            binding: crate::data::binding_of(global.linkage),
            blocks,
            variables,
            pool: machine.pool.clone(),
            unwind: machine.unwind != crate::cfi::Unwind::None,
            dead_ends,
            block_symbols: machine.block_symbols.clone(),
        },
        written,
        priced,
    ))
}

/// Every defined function of `program`'s one module, selected, allocated and
/// lowered.
pub fn functions(program: &Program) -> Result<Vec<crate::emit::Function>, String> {
    functions_with(program, false)
}

/// [`functions`], each carrying its source places where `lines`.
pub fn functions_with(
    program: &Program,
    lines: bool,
) -> Result<Vec<crate::emit::Function>, String> {
    lowered_with(program, lines, None)
}

/// [`functions_with`], each function taken from `memo` where a build of this
/// compile lowered it from the same inputs (`crate::lowered`).
fn lowered_with(
    program: &Program,
    lines: bool,
    memo: Option<&crate::lowered::Memo>,
) -> Result<Vec<crate::emit::Function>, String> {
    let module = &program.modules[0];
    let platform = platform_of_machine(program);
    crate::lir_view::set_darwin(platform == Platform::Darwin);
    crate::ipra::clear();
    let texts = llrm_support::debug::timed("arm64 memo key", || {
        memo.map(|memo| (memo, llrm_codegen::backend::reuse::Texts::of(module)))
    });
    let lower = |id: llrm_mir::context::GlobalId| -> Result<(crate::emit::Function, crate::ipra::Written), String> {
        let fresh = || lower_function(program, id, platform, lines);
        let Some((memo, texts)) = &texts else { return fresh().map(|(function, written, _)| (function, written)) };
        let name = module.global(id).name.owned().ok_or("an unnamed function")?;
        let text = llrm_support::debug::timed("arm64 memo key", || texts.text(&name))
            .ok_or_else(|| format!("@{name}: not printed"))?;
        crate::lowered::lowered(memo, &name, text, &texts.around, fresh)
    };
    if !interprocedural_register_use(platform) {
        let mut out = Vec::new();
        for (id, _, function) in module.functions() {
            if function.is_declaration() {
                continue;
            }
            out.push(lower(id)?.0);
        }
        return Ok(out);
    }
    // Callees first, so a call is priced by what its callee wrote.
    let mut lowered: llrm_support::hash::HashMap<llrm_mir::context::GlobalId, crate::emit::Function> =
        Default::default();
    let graph = llrm_mir::callgraph::CallGraph::new(module);
    for (component, _) in graph.bottom_up_components() {
        for id in component.iter().copied() {
            let global = module.global(id);
            let Some(function) = global.function() else { continue };
            if function.is_declaration() {
                continue;
            }
            let name = global.name.owned().ok_or("an unnamed function")?;
            let optnone = flagged(function, &["optnone"]);
            let usable = !optnone && !global.linkage.is_interposable();
            let (done, written) = lower(id)?;
            if usable {
                crate::ipra::record(&name, written);
            }
            lowered.insert(id, done);
        }
    }
    let mut out = Vec::new();
    for (id, _, function) in module.functions() {
        if !function.is_declaration() {
            out.push(lowered.remove(&id).ok_or("a function was not lowered")?);
        }
    }
    Ok(out)
}

/// With `ISEL_DUMP=1`, the function's operations after machine phase `phase`,
/// one per line (`=== Phase @name`), as the x86 backend prints its LIR.
fn dump(
    phase: &str,
    machine: &crate::mfunc::MFunc,
) {
    if !llrm_support::env_flag!("ISEL_DUMP") {
        return;
    }
    eprintln!("=== {phase} @{}", machine.name);
    for block in &machine.blocks {
        eprintln!("{}:", block.label);
        for op in &block.ops {
            eprintln!("    {op:?}");
        }
    }
}

fn platform_of_machine(program: &Program) -> Platform {
    // The machine is the one `program` was made with; its datalayout names the
    // platform.
    match program.modules[0].datalayout.as_deref() {
        Some(text) if text == Platform::Linux.datalayout() => Platform::Linux,
        _ => Platform::Darwin,
    }
}

/// `text`, LLVM IR for `platform`, as an object: through the mid-end and the
/// backend.
pub fn object(
    text: &str,
    platform: Platform,
    name: &str,
    level: impl Into<Level>,
) -> Result<llrm_object::Object, String> {
    object_with(text, platform, name, level, false).map(|described| described.object)
}

/// What an object holds and how, besides the code the level makes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Emit {
    /// `-g`.
    pub debug: bool,
    /// The definitions with a section of their own. A Mach-O linker drops any
    /// unused one as it is (`.subsections_via_symbols`), so it has none.
    pub own: llrm_object::own::OwnSections,
}

impl From<bool> for Emit {
    fn from(debug: bool) -> Self {
        Emit { debug, ..Emit::default() }
    }
}

/// [`object`], as `emit` says.
pub fn object_with(
    text: &str,
    platform: Platform,
    name: &str,
    level: impl Into<Level>,
    emit: impl Into<Emit>,
) -> Result<llrm_debug::Described, String> {
    let Emit { debug, own } = emit.into();
    let own = if platform == Platform::Linux { own } else { Default::default() };
    let (program, lowered) = compiled(text, platform, level.into(), debug, false)?;
    let emitting = llrm_support::debug::span("arm64 object emit");
    let object = crate::emit::object(&program.modules[0], &program.layout, platform, name, &lowered, own)?;
    drop(emitting);
    let debug = if debug { crate::debug::info(&program.modules[0], platform, &object, &lowered, name)? } else { None };
    Ok(llrm_debug::Described { object, debug })
}

/// `text` through the mid-end and the backend. At -Os on a target with the
/// rotation trial, DEVIATE ROTATION-TRIAL and ROTATION-HOT (see
/// [`crate::trial`]): a module whose pass noted a loop it rotated or
/// left is compiled again with the decision reversed, and the finished code
/// decides.
fn compiled(
    text: &str,
    platform: Platform,
    level: Level,
    debug: bool,
    refuse_aliases: bool,
) -> Result<(Program, Vec<crate::emit::Function>), String> {
    let compile = || compiled_trying(text, platform, level, debug, refuse_aliases);
    if matches!(level, Level::Os | Level::Oz) { llrm_transforms::reuse::memoized(compile) } else { compile() }
}

/// [`compiled`], the runs of its builds kept by the caller.
fn compiled_trying(
    text: &str,
    platform: Platform,
    level: Level,
    debug: bool,
    refuse_aliases: bool,
) -> Result<(Program, Vec<crate::emit::Function>), String> {
    /// What the mid-end noted for a trial to reverse.
    #[derive(Default)]
    struct Notes {
        left: Vec<String>,
        rotated: Vec<String>,
        merged: usize,
        hinted: bool,
        negative: bool,
        looped: bool,
        divides: bool,
        refused: Vec<llrm_transforms::trial::Site>,
    }
    type Built = (Program, Vec<crate::emit::Function>, crate::trial::Price, Notes);
    let size = matches!(level, Level::Os | Level::Oz);
    let asked = crate::trial::asked(platform, size);
    // DEVIATE SD535: -Os only; -Oz is `minsize`, where the pin keeps the
    // divides.
    let divide_trial = level == Level::Os && !llrm_support::env_flag!("LLRM_ARM64_NO_TRIAL");
    // DEVIATE INLINEHINT-GROWTH-TRIAL: -Os, where the target lets the hint
    // yield (see `crate::trial::keeps_unhinted`).
    let hint_trial = divide_trial
        && crate::tti::AArch64::of_cpu(platform.cpu())
            .is_some_and(|tti| llrm_mir::tti::Tti::opt_size_inline_guard_yields_to_inlinehint(&tti));
    // DEVIATE OS-INLINE-TRIAL: -Os, where the target builds the calls its size
    // guard refused inlined too (`Tti::opt_size_inline_finished_trial`).
    let inline_trial = divide_trial
        && crate::tti::AArch64::of_cpu(platform.cpu())
            .is_some_and(|tti| llrm_mir::tti::Tti::opt_size_inline_finished_trial(&tti));
    // The sites the compile in force inlines whatever the guard says.
    let forced: std::cell::RefCell<Vec<llrm_transforms::trial::Site>> = std::cell::RefCell::new(Vec::new());
    let dumping = std::cell::Cell::new(true);
    // A compile that may build the module again keeps what it lowered.
    let memo = (asked.is_some() || divide_trial || hint_trial || inline_trial).then(crate::lowered::Memo::default);
    let stages = stages::Stages::new(text, platform, level, debug, refuse_aliases);
    let once = |(unrotated, more, unmerged, divided, hinted): (bool, bool, bool, bool, u8)| -> Result<Built, String> {
        let settings = stages::MidEnd { unrotated, more_rotation: more, hinted, inlined: forced.borrow().clone() };
        let program = stages.built(settings, unmerged, dumping.get())?;
        let mut notes = Notes::default();
        if divide_trial {
            notes.divides = crate::trial::divides_by_constant(&program.modules[0]);
        }
        if asked.is_some() || notes.divides || hint_trial || inline_trial {
            use llrm_transforms::trial;
            notes.left = trial::take_left().0;
            notes.rotated = trial::take_rotated();
            notes.merged = crate::trial::take_merged();
            notes.hinted = !trial::take_hint_yields().is_empty();
            notes.negative = !trial::take_negative_yields().is_empty();
            notes.looped = !trial::take_loop_yields().is_empty();
            notes.refused = if inline_trial { trial::take_refused() } else { Vec::new() };
            // A module nothing was noted in is compiled once, unpriced: the
            // pricing is a second walk of every function.
            let noted = !(notes.left.is_empty() && notes.rotated.is_empty() && notes.merged == 0)
                || notes.divides
                || notes.hinted
                || notes.negative
                || notes.looped
                || !notes.refused.is_empty();
            if noted
                || !forced.borrow().is_empty()
                || (unrotated, more, unmerged, divided, hinted) != (false, false, false, false, 0)
            {
                crate::trial::start();
            }
        }
        let lowered = if divided {
            crate::trial::keeping_divides(|| lowered_with(&program, debug, memo.as_ref()))?
        } else {
            lowered_with(&program, debug, memo.as_ref())?
        };
        let cost = crate::trial::price(&lowered);
        Ok((program, lowered, cost, notes))
    };
    if asked.is_none() && !divide_trial && !hint_trial && !inline_trial {
        let (program, lowered, _, _) = once((false, false, false, false, 0))?;
        return Ok((program, lowered));
    }
    let hot = asked.unwrap_or(false);
    use llrm_transforms::trial;
    let _ = (
        trial::take_left(),
        trial::take_rotated(),
        crate::trial::take_merged(),
        trial::take_hint_yields(),
        trial::take_negative_yields(),
        trial::take_loop_yields(),
        trial::take_refused(),
    );
    // Only the compile that is kept writes the stages, where it is made again.
    dumping.set(false);
    let mut best = once((false, false, false, false, 0))?;
    let notes = std::mem::take(&mut best.3);
    // TRIAL-CAP (`Tuning::trial_builds`): each trial below builds the whole
    // module again; past the cap a module makes fewer, the first in the order
    // the trials are tried.
    let largest =
        best.1.iter().map(|function| function.blocks.iter().map(crate::emit::words).sum::<usize>()).max().unwrap_or(0);
    // Each trial is built against the base alone; those that pay are then
    // added largest saving first, each kept only where it is chosen over the
    // code so far. A trial built on another's code can find nothing left to
    // save (split_loops: unrotated -12 B kept first left the refused calls
    // no group to inline, -68 B alone), and the first added is the best
    // alone, so the object is never larger than any one trial makes it.
    #[derive(Clone, Copy, PartialEq)]
    enum Trial {
        Unrotated,
        Unmerged,
        Hinted(u8),
        Inlined,
        RotationHot,
        Divides,
    }
    #[derive(Clone, Default)]
    struct State {
        unrotated: bool,
        more: bool,
        unmerged: bool,
        divided: bool,
        hinted: u8,
        inlined: Vec<llrm_transforms::trial::Site>,
    }
    impl State {
        fn with(
            &self,
            trial: Trial,
            sites: &[llrm_transforms::trial::Site],
        ) -> State {
            let mut next = self.clone();
            match trial {
                Trial::Unrotated => next.unrotated = true,
                Trial::Unmerged => next.unmerged = true,
                // Hinted calls (1) and negative-cost calls (2) are kept
                // instead of each other; the loop calls (4) with either.
                Trial::Hinted(4) => next.hinted |= 4,
                Trial::Hinted(mode) => next.hinted = (next.hinted & 4) | mode,
                Trial::Inlined => next.inlined = sites.to_vec(),
                Trial::RotationHot => next.more = true,
                Trial::Divides => next.divided = true,
            }
            next
        }
    }
    let build = |state: &State| -> Result<Built, String> {
        *forced.borrow_mut() = state.inlined.clone();
        once((state.unrotated, state.more, state.unmerged, state.divided, state.hinted))
    };
    let keeps = |trial: Trial, kept: crate::trial::Price, now: crate::trial::Price| match trial {
        Trial::Unrotated => crate::trial::keeps_unrotated(kept, now),
        Trial::Unmerged => crate::trial::keeps_unmerged(kept, now),
        Trial::Hinted(_) => crate::trial::keeps_unhinted(kept, now),
        Trial::Inlined => crate::trial::keeps_inlined(kept, now),
        Trial::RotationHot => crate::trial::keeps_rotated(kept, now),
        Trial::Divides => crate::trial::keeps_divided(kept, now),
    };
    let name = |trial: Trial| match trial {
        Trial::Unrotated => "unrotated",
        Trial::Unmerged => "unmerged",
        Trial::Hinted(1) => "keep-hinted-calls",
        Trial::Hinted(2) => "keep-negative-calls",
        Trial::Hinted(_) => "keep-loop-calls",
        Trial::Inlined => "inline-refused",
        Trial::RotationHot => "rotation-hot",
        Trial::Divides => "divides",
    };
    let log = |what: &str, kept: crate::trial::Price, now: crate::trial::Price, keeps: bool| {
        if llrm_support::debug::enabled("trial") {
            eprintln!("trial {what}: {kept:?} -> {now:?}: {}", if keeps { "kept" } else { "put back" });
        }
    };
    let mut trials = Vec::new();
    if !notes.rotated.is_empty() {
        trials.push(Trial::Unrotated);
    }
    if notes.merged > 0 {
        trials.push(Trial::Unmerged);
    }
    if hint_trial {
        for (noted, mode) in [(notes.hinted, 1), (notes.negative, 2), (notes.looped, 4)] {
            if noted {
                trials.push(Trial::Hinted(mode));
            }
        }
    }
    if inline_trial && !notes.refused.is_empty() {
        trials.push(Trial::Inlined);
    }
    if hot && !notes.left.is_empty() {
        trials.push(Trial::RotationHot);
    }
    if notes.divides {
        trials.push(Trial::Divides);
    }
    // A trial's builds: the inline trial's two (every group, then the groups
    // kept), the others' one; each trial is tried alone and with the others.
    let builds = |trial: Trial| if trial == Trial::Inlined { 2 } else { 1 };
    let full = 2 * trials.iter().map(|one| builds(*one)).sum::<usize>();
    let budget = std::cell::Cell::new(crate::dag::function::tuning().trial_builds(true, largest, full));
    if budget.get() == 0 {
        return Ok((best.0, best.1));
    }
    let base = State::default();
    // DEVIATE OS-INLINE-TRIAL: the calls the size guard refused and the pin's
    // cost accepts, inlined on the code of `on` (`kept` its build), group by
    // group (the sites that share a caller or a callee), each group kept where
    // its functions come out fewer bytes; a mixed verdict takes a third
    // compile of the kept groups. None where no group is kept.
    let inlined_on = |on: &State, kept: &Built| -> Result<Option<(Vec<llrm_transforms::trial::Site>, Built)>, String> {
        let sites = notes.refused.clone();
        let mut before = crate::trial::bytes_by_function(&kept.1);
        let all = build(&on.with(Trial::Inlined, &sites))?;
        let mut other = crate::trial::bytes_by_function(&all.1);
        // A caller neither compile defines was inlined away in both (`clip`
        // into `line`): its sites are priced with the functions that remain.
        for site in &sites {
            if !before.contains_key(&site.caller) && !other.contains_key(&site.caller) {
                before.insert(site.caller.clone(), 0);
                other.insert(site.caller.clone(), 0);
            }
        }
        let verdict = trial::accepted(&sites, &before, &other);
        let chosen: Vec<_> =
            sites.iter().zip(&verdict).filter(|(_, keep)| **keep).map(|(site, _)| site.clone()).collect();
        if llrm_support::debug::enabled("trial") {
            eprintln!("trial inline-refused: {} site(s), {} groups kept", sites.len(), chosen.len());
        }
        Ok(if chosen.is_empty() {
            None
        } else if chosen.len() == sites.len() {
            Some((chosen, all))
        } else {
            let built = build(&on.with(Trial::Inlined, &chosen))?;
            Some((chosen, built))
        })
    };
    let finished = |state: State, best: Built| -> Result<(Program, Vec<crate::emit::Function>), String> {
        *forced.borrow_mut() = state.inlined.clone();
        if std::env::var_os("LLRM_MIR_STAGES").is_some_and(|one| !one.is_empty()) {
            dumping.set(true);
            build(&state)?;
        }
        Ok((best.0, best.1))
    };
    struct Search<'a> {
        build: &'a dyn Fn(&State) -> Result<Built, String>,
        inlined_on: &'a dyn Fn(&State, &Built) -> Result<Option<(Vec<llrm_transforms::trial::Site>, Built)>, String>,
        keeps: &'a dyn Fn(Trial, crate::trial::Price, crate::trial::Price) -> bool,
        log: &'a dyn Fn(&str, crate::trial::Price, crate::trial::Price, bool),
        name: &'a dyn Fn(Trial) -> &'static str,
        builds: &'a dyn Fn(Trial) -> usize,
    }
    impl Trials for Search<'_> {
        type Trial = Trial;
        type State = State;
        type Built = Built;

        fn builds(
            &self,
            trial: Trial,
        ) -> usize {
            (self.builds)(trial)
        }

        // The groups to inline are decided again on the code so far (QB
        // refs.c: four groups against the base, two on the others').
        fn extend(
            &mut self,
            trial: Trial,
            state: &State,
            best: &Built,
            _alone: bool,
        ) -> Result<Option<Candidate<State, Built>>, String> {
            if trial == Trial::Inlined {
                let Some((sites, built)) = (self.inlined_on)(state, best)? else { return Ok(None) };
                return Ok(Some(Candidate { state: state.with(trial, &sites), built }));
            }
            let next = state.with(trial, &[]);
            let built = (self.build)(&next)?;
            Ok(Some(Candidate { state: next, built }))
        }

        fn keeps(
            &self,
            trial: Trial,
            kept: &Built,
            now: &Built,
            alone: bool,
        ) -> bool {
            let pays = (self.keeps)(trial, kept.2, now.2);
            let what =
                if alone { (self.name)(trial).to_owned() } else { format!("{} with the others", (self.name)(trial)) };
            (self.log)(&what, kept.2, now.2, pays);
            pays
        }

        // Fewest bytes first, less work breaking a tie.
        fn order(
            &self,
            (_, first): (Trial, &Built),
            (_, second): (Trial, &Built),
        ) -> std::cmp::Ordering {
            first.2.bytes.cmp(&second.2.bytes).then(first.2.work.total_cmp(&second.2.work))
        }
    }
    // A trial that saved nothing alone may save on the code the others made
    // (a QB module: the loop calls kept, -144 B, only once the hinted and
    // negative-cost calls are): the runner tries it once more there.
    let mut search =
        Search { build: &build, inlined_on: &inlined_on, keeps: &keeps, log: &log, name: &name, builds: &builds };
    let (state, best) = run(&mut search, &trials, base, best, budget.get())?;
    finished(state, best)
}

// The assembly of the lowered functions, one instruction a line.
pub fn assembly(
    text: &str,
    platform: Platform,
    level: impl Into<Level>,
) -> Result<String, String> {
    let (_, lowered) = compiled(text, platform, level.into(), false, true)?;
    let mut out = String::new();
    for function in lowered {
        out.push_str(&format!("{}:\n", function.symbol));
        for block in &function.blocks {
            out.push_str(&format!("{}:\n", block.label));
            // A frame mark is for the line table, not the assembler.
            for inst in block.insts.iter().filter(|inst| !matches!(inst, crate::mc::inst::Inst::Mark(_))) {
                out.push_str(&format!("\t{inst}\n"));
            }
        }
        for entry in &function.pool {
            out.push_str(&format!("{}:\n", entry.label));
            for chunk in entry.bytes.chunks(8) {
                let mut word = [0u8; 8];
                word[..chunk.len()].copy_from_slice(chunk);
                let directive = if chunk.len() == 4 { ".long" } else { ".quad" };
                out.push_str(&format!("\t{directive} {:#x}\n", u64::from_le_bytes(word)));
            }
        }
        for table in &function.tables {
            out.push_str(&table.assembly(platform));
        }
    }
    Ok(out)
}

/// The object file for `platform`: Mach-O or ELF.
pub fn object_file(
    text: &str,
    platform: Platform,
    name: &str,
    level: impl Into<Level>,
) -> Result<Vec<u8>, String> {
    object_file_with(text, platform, name, level, false)
}

/// [`object_file`], as `emit` says.
pub fn object_file_with(
    text: &str,
    platform: Platform,
    name: &str,
    level: impl Into<Level>,
    emit: impl Into<Emit>,
) -> Result<Vec<u8>, String> {
    use llrm_target::object::Format;
    let object = object_with(text, platform, name, level, emit)?;
    use llrm_debug::DebugObjectTarget;
    let objects = crate::mc::Arm64Objects;
    let macho =
        || objects.write_described("macho", &object.object, object.debug.as_ref()).map_err(|error| error.to_string());
    let elf =
        || objects.write_described("elf", &object.object, object.debug.as_ref()).map_err(|error| error.to_string());
    if let Some(dir) = llrm_target::object::all_writers_dir() {
        for (format, written) in [(Format::MachO, macho()), (Format::Elf, elf())] {
            if let Ok(written) = written {
                llrm_target::object::record_writer(&dir, format, &written);
            }
        }
    }
    match platform {
        Platform::Darwin => macho(),
        Platform::Linux => elf(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ptrtoaddr_is_read_as_ptrtoint() {
        let (_, text) = without_triple("  %a = ptrtoaddr ptr %p to i64\n");
        assert_eq!(text, "  %a = ptrtoint ptr %p to i64\n");
    }

    #[test]
    fn a_triple_without_an_os_is_linux_only_for_aarch64() {
        assert_eq!(platform_or_default("aarch64--"), Some(Platform::Linux));
        assert_eq!(platform_or_default("arm64-apple-macos"), Some(Platform::Darwin));
        assert_eq!(platform_or_default("x86_64-unknown-linux-gnu"), None);
    }
}
