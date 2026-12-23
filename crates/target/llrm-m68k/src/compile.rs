//! A function from IR to assembly text: the shared DAG stages, then the
//! m68k machine function, allocation, expansion and printing.

use std::rc::Rc;

use llrm_mir::memory::has;
use llrm_mir::module::Module;

use crate::dagisel::function::select_function_with;
use crate::dagisel::hooks::Cpu;
use crate::expand::{Line, finish_with};
use crate::flags::{preserve_flags, restore_remade_flags};
use crate::machine::{M68k, M68kMachine};
use crate::mc;
use crate::mfunc::{Shape, emit_with, expand_cmov};
use crate::regalloc::{
    branch_fold, commute_tied, eliminate_phis_with, fold_reserved_copies, machine_sink, remove_identity_copies,
    remove_redundant_copies, two_address,
};

/// A line of the function: a label or an instruction.
#[derive(Clone, Debug)]
pub enum Item {
    Label(String),
    Inst(mc::Inst),
    /// Bytes placed as they are: code assembled elsewhere, or data.
    Bytes(Vec<u8>),
    /// A jump table: the absolute address of each label, as 32-bit words
    /// (`EK_BlockAddress`).
    Table(Vec<String>),
    /// A jump table of 16-bit offsets from its own start (`.word label -
    /// table`), placed where the `jmp` through it ends (M68K-WORD-TABLE).
    WordTable(Vec<String>),
    /// The source place of the instructions that follow (`.loc`): printed only
    /// for `-g`.
    Loc(crate::expand::Row),
}

/// The pin's code model (`-mcmodel`), which decides how a global is reached
/// (`M68kSubtarget::classifyGlobalReference`, without PIC): small, PC-relative
/// with a 16-bit displacement; medium and large, absolute. The assembler
/// relaxes only branches, so data farther than 32 KiB from the code needs
/// medium or large.
///
/// DEVIATE: medium is absolute on the 68020 and later as well. The pin picks
/// PC-relative there (`M68kSubtarget::classifyLocalReference`,
/// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/M68k/M68kSubtarget.cpp#L199-L208>),
/// but its only PC-relative data form is `(d16,%pc)` (`MxPCD`,
/// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/M68k/M68kInstrInfo.td#L417-L422>
/// is the indexed `(bd32,%pc,Xn)` form), so a global past 32 KiB fails to link:
/// `relocation truncated to fit: R_68K_PC16` for `memcpy_runtime`'s two
/// 70016-byte arrays (command and output in
/// `docs/working/m68k-medium-pin-pc16.md`). Reason: medium has to reach any
/// offset; `abs.l` does at every cpu, and a `(bd32,%pc)` form would be beyond
/// the pin and 2 B longer. Position independence is not modelled (`-fPIC` is
/// ignored). Owner: m68k. Review: 2026-12-15, or when the pin selects a 32-bit
/// PC-relative form for data, whichever is first.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CodeModel {
    #[default]
    Small,
    Medium,
    Large,
    /// No `-mcmodel` given: small, as the pin, unless the module's globals
    /// together pass what a 16-bit displacement reaches
    /// ([`CodeModel::SMALL_REACH`]); then medium, as gcc's absolute data.
    /// Resolved by the driver once the module is known.
    Auto,
}

impl CodeModel {
    /// The bytes of globals past which a `(d16,%pc)` reference cannot be
    /// assumed to reach.
    pub const SMALL_REACH: usize = 32768;

    /// What [`CodeModel::Auto`] keeps free of [`CodeModel::SMALL_REACH`] for
    /// the runtime the module pulls into the image (soft-float and compare
    /// routines), when its object calls one the lowering introduces: a module
    /// that calls none pulls nothing. The linker puts every `.text` before the
    /// `.data` and `.bss`, so a reference from a module's code to its data
    /// crosses them. `fcmp_all` (22.8 KB of code at 68000 -O2) fails to link
    /// with `R_68K_PC16` against `.bss` once its soft-float routines are in.
    /// DEVIATE M68K-AUTO-MODEL-LIBS (owner m68k, exit 2027-03-01): the pin has
    /// no `Auto` (small is always PC-relative), see the row.
    pub const LIBRARY_ROOM: usize = 16384;

    /// Whether a module of `estimate` bytes of `.text` (the size table's) and
    /// `data_bytes` of globals passes [`CodeModel::SMALL_REACH`] whatever the
    /// object turns out to be: [`crate::opcosts::TEXT_FLOOR_PERCENT`] of the
    /// estimate with the data is past it.
    pub fn far_past_reach(
        estimate: usize,
        data_bytes: usize,
    ) -> bool {
        estimate * crate::opcosts::TEXT_FLOOR_PERCENT / 100 + data_bytes > CodeModel::SMALL_REACH
    }

    /// Whether a module of `estimate` bytes of `.text` and `data_bytes` of
    /// globals stays within the reach whatever the object turns out to be,
    /// the runtime's room included: [`crate::opcosts::TEXT_CEILING_PERCENT`]
    /// of the estimate is the most the text can be.
    pub fn clearly_within_reach(
        estimate: usize,
        data_bytes: usize,
    ) -> bool {
        estimate * crate::opcosts::TEXT_CEILING_PERCENT / 100 + data_bytes + Self::LIBRARY_ROOM <= Self::SMALL_REACH
    }

    /// Whether a module whose build without trials has `measured` bytes of
    /// `.text` passes what is left of the reach (`room` is the runtime's)
    /// whatever its trials do: they change the text by a few percent, down at
    /// most to [`CodeModel::MEASURED_FLOOR_PERCENT`] of the measured build.
    pub fn measured_past_reach(
        measured: usize,
        data_bytes: usize,
        room: usize,
    ) -> bool {
        measured * Self::MEASURED_FLOOR_PERCENT / 100 + data_bytes > Self::SMALL_REACH - room
    }

    /// The least a module's `.text` is after its trials, as a percentage of
    /// the build without them. Measured 2026-12-11 on 1,459 module builds at
    /// -O1 and -Os (`tests/run/c`, bench, the QuickrBasic units; both CPUs):
    /// 0.94 at the lowest for the 95 over 4,000 B (exec.c 68000 -O1, 17,472
    /// to 16,388), 1.04 at the highest. A module the floor misjudges costs a
    /// second build, not a different object.
    pub const MEASURED_FLOOR_PERCENT: usize = 90;

    /// `self`, with [`CodeModel::Auto`] settled for globals of `data_bytes`.
    pub fn resolved(
        self,
        data_bytes: usize,
    ) -> CodeModel {
        match self {
            CodeModel::Auto if data_bytes > CodeModel::SMALL_REACH => CodeModel::Medium,
            CodeModel::Auto => CodeModel::Small,
            other => other,
        }
    }

    /// `-mcmodel=NAME`: `small`, `medium` or `large`.
    pub fn parse(name: &str) -> Result<CodeModel, String> {
        match name {
            "small" => Ok(CodeModel::Small),
            "medium" => Ok(CodeModel::Medium),
            "large" => Ok(CodeModel::Large),
            other => Err(format!("`{other}` is not a code model (small, medium, large)")),
        }
    }

    /// Whether a global's address is an absolute one.
    pub fn absolute_data(self) -> bool {
        match self {
            CodeModel::Small | CodeModel::Auto => false,
            CodeModel::Medium | CodeModel::Large => true,
        }
    }
}

/// What the compiler may do beyond the pin's output.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// The pin's code model: how a global's address is formed
    /// ([`CodeModel::absolute_data`]).
    pub code_model: CodeModel,
    /// Run the shared IR mid-end (`-O2`) first, as `llc -O2` is given
    /// optimized IR by `opt`.
    pub mid_end: bool,
    /// Size is wanted over clocks in every function (`-Os`; the x86 path's
    /// `Cpu::size`). A function marked `optsize` or `minsize` wants it too.
    pub size: bool,
    /// At a speed level a choice takes a candidate only when it is no larger
    /// and no slower (`-O1`); otherwise it is priced by the CPU's byte rate.
    pub strict: bool,
    /// Schedule in source order (`-pre-RA-sched=source`) rather than with the
    /// ILP list scheduler `llc` defaults to.
    pub source_order: bool,
    /// Form `(An)+` and `-(An)` accesses, which gcc does and the pin does not.
    pub indexed: bool,
    /// Push and pop the saved registers where that is no larger and no
    /// slower than the pin's `suba.l` and `movem` into slots.
    pub push_frame: bool,
    /// Outgoing arguments as pushes where that is cheaper than stores into the
    /// reserved call area ([`crate::callpush`]).
    pub push_arguments: bool,
    /// `addq` and `subq` for an immediate of 1 to 8, which the pin has no
    /// instruction for; an `any_extend` of a byte or word as a copy
    /// (DEVIATE M68K-ANYEXT, [`crate::dagisel::anyext`]).
    pub short: bool,
    /// A `tst` is dropped past instructions that set the codes between it and
    /// the definition of its register, which move above the definition
    /// ([`crate::cmpelim`]).
    pub hoist_flag_setters: bool,
    /// `cmpi.l #(2^s-1)` after the `lsr.l #s` of the same value is dropped
    /// ([`crate::cmpshift`]).
    pub reuse_shift_flags: bool,
    /// A table switch jumps through 16-bit offsets, gcc's `casesi` (DEVIATE
    /// M68K-WORD-TABLE, [`crate::wordtable`]).
    pub word_jump_tables: bool,
    /// A `tst` of the register an `add` of it to itself just doubled reads the
    /// carry the `add` left instead, and a `cmpi.l #-1` of a `subq.l #1`
    /// result reads its borrow ([`crate::cmpcarry`]).
    pub reuse_shift_out_flags: bool,
    /// A load and the step of its pointer in another block are one `(An)+`
    /// ([`crate::loopinc`]).
    pub post_inc_across_blocks: bool,
    /// A spill slot lives in a free address register where one is free over
    /// its range (DEVIATE SLOT-REG, [`crate::slotreg`]). On in the shipped
    /// options; `LLRM_NO_SLOT_REG` turns it off.
    pub slot_registers: bool,
    /// An instruction reads a spilled value from its slot
    /// ([`crate::spillfold`]). A slot read that way cannot live
    /// in an address register, so a function with spills is also built without
    /// it and the cheaper kept.
    pub spill_fold: bool,
    /// The shared flow's `MachineCSE` runs on the function in SSA form, before
    /// phi elimination ([`crate::regalloc::shared_cse`]). A function it
    /// changed is also built without it and the cheaper kept
    /// ([`crate::trial`]): shared values live longer, and across calls they
    /// spill (11-12 corpus: 222 cells larger, 136 smaller, without the trial).
    pub shared_cse: bool,
    /// The shared flow's `EarlyTailDuplicate` runs first among the SSA
    /// optimizations ([`crate::regalloc::shared_early_tail_duplicate`]).
    pub shared_early_tail_dup: bool,
    /// A value read in a block after an earlier one defines it is read from its
    /// register, as in the pin's MIR: what the hosted stages (MachineLICM) need
    /// to see it as loop-invariant ([`crate::mfunc::emit_with`]).
    pub direct_copies: bool,
    /// The shared flow's early `MachineLICM` runs on the function in SSA form,
    /// before `MachineCSE` ([`crate::regalloc::shared_licm`]). It sees a
    /// loop-invariant only where `direct_copies` made no copy of it.
    pub shared_licm: bool,
    /// The build the -O1 and -Os trial makes with the shared `MachineLICM` on:
    /// those builds run it only here, and keep it where it pays
    /// ([`crate::trial::keeps_faster`] at -O1, [`crate::trial::keeps`] at -Os).
    pub licm_trial: bool,
    /// The shared flow's `PhiElimination` and `TwoAddress` take the function
    /// from SSA to the allocator, in place of the private `eliminate_phis`,
    /// `commute_tied` and `two_address` ([`crate::regalloc::shared_prelude`]).
    /// Off: the private passes are what the corpus was tuned on.
    pub shared_prelude: bool,
    /// A small conditional block is copied into the predecessors that jump to
    /// it, inside a loop ([`llrm_spike_mf::taildup`]); not in a size build, and
    /// kept only where the build with the copies beats the build without.
    pub tail_duplicate: bool,
    /// A load of an incoming stack argument is made again where it is read
    /// ([`crate::regalloc::Registers`], M68K-ARGREMAT).
    pub rematerialize_arguments: bool,
    /// How a size-built function chooses between an inline expansion and a call
    /// to the runtime ([`crate::libcalls`], M68K-SIZE-LIBCALL).
    pub size_libcalls: crate::libcalls::Mode,
    /// The kinds that choice made for the module, as [`crate::libcalls::mask`];
    /// none given, the module is scanned for the function.
    pub libcalls: Option<u8>,
    /// A loop's top is chosen by the jumps its fall-throughs remove, not by
    /// the edges they cover (M68K-TOP, [`crate::regalloc::place_blocks`]).
    pub loop_top_by_jumps: bool,
    /// A callee called again and again is called through an address register
    /// where that makes the function cheaper ([`crate::calltarget`]).
    pub call_targets: bool,
    /// A call of a function this module defines is `jsr (name,%pc)`, 4 B for
    /// the 6 of `jsr name`. Only for a driver that has checked the module's
    /// code is within 16-bit reach of itself ([`crate::driver`]).
    pub pc_calls: bool,
    /// A sum in an address register adds a sign-extended word with `adda.w`
    /// ([`crate::sextacc`]).
    pub sext_adds: bool,
    /// A byte extended to a long and read only as a word is `ext.w`
    /// ([`crate::narrowext`]).
    pub narrow_sext: bool,
    /// A block that only returns is copied into the predecessors that go only
    /// there (`TailDuplicator`); kept when the function is cheaper for it.
    pub return_dup: bool,
    /// A value an address register would hold across a loop it is not used in
    /// is held in a data register (`crate::classsplit`); kept when cheaper.
    pub class_split: bool,
    /// The destination of a long compare may be an address register
    /// (`cmpa.l`, [`crate::addrcmp`]); kept when the function is cheaper.
    pub compare_destinations: bool,
    /// A pointer add whose result a store or another either-class operand
    /// reads stays in an address register (`lea`/`addq`/`adda`,
    /// [`crate::addrarith`]); kept when the function is cheaper.
    pub address_data_uses: bool,
    /// A 64-bit add or subtract is `add`/`addx` (`ADDC`/`ADDE`, the pin's
    /// lowering); a function it changed is also built with the compare form
    /// and the cheaper kept: `addx` needs data registers on both halves.
    pub carry_chain: bool,
    /// The coalescer joins the copies of values that live in more than one
    /// block with the ones that do not (`JoinGlobalCopies`, the allocator's
    /// tuning); a function that saved a register is also built without, and
    /// the cheaper kept. False is the pin's M68k.
    pub global_copies: bool,
    /// A pass-through copy temp takes either register kind
    /// ([`crate::regalloc::relax_copy_only_classes`], DEVIATE C17); a function
    /// that saved a callee-saved register is also built with it, and the
    /// cheaper kept.
    pub relax_classes: bool,
    /// Make a `moveq` constant again where it is read ([`crate::moveqremat`]).
    pub remat_constants: bool,
    /// A `moveq` constant read only by data operands is held in a data
    /// register ([`crate::moveqremat::hold_in_data_registers`]): a function
    /// built for size is also built without, and the smaller kept.
    pub data_constants: bool,
    /// A trial build whose rewrite found nothing stops after the rewrites,
    /// with no items: it would be the build already kept.
    pub stop_if_unchanged: bool,
    /// Each function is built once, with none of the trials: the build that
    /// measures a module's size (`CodeModel::Auto`) without the cost of the
    /// builds that would only change it by a few percent.
    pub measure: bool,
    /// Multiplies by `(2^n +- 1) << k` (DEVIATE M68K-MUL-LATE,
    /// [`crate::dagisel::mulprice`]).
    pub mul: crate::dagisel::mulprice::Mode,
    /// The coalescer tries first the block whose copies read a value carried
    /// around the loop (`joins_loop_carried_first`, DEVIATE C15); false is the
    /// pin's block order.
    pub loop_carried_first: bool,
    /// Print the source places (`.loc`) of the instructions (`-g`).
    pub debug: bool,
}

impl Options {
    /// The pin's output, instruction for instruction: what `llc` and `llvm-mc`
    /// can be compared with.
    pub const PINNED: Options = Options {
        code_model: CodeModel::Small,
        mid_end: false,
        size: false,
        size_libcalls: crate::libcalls::Mode::Auto,
        libcalls: None,
        strict: false,
        source_order: false,
        indexed: false,
        push_frame: false,
        push_arguments: false,
        short: false,
        hoist_flag_setters: false,
        reuse_shift_flags: false,
        word_jump_tables: false,
        reuse_shift_out_flags: false,
        post_inc_across_blocks: false,
        slot_registers: false,
        spill_fold: false,
        shared_cse: false,
        shared_early_tail_dup: false,
        direct_copies: false,
        shared_licm: false,
        licm_trial: false,
        shared_prelude: false,
        tail_duplicate: false,
        rematerialize_arguments: false,
        loop_top_by_jumps: false,
        call_targets: false,
        pc_calls: false,
        sext_adds: false,
        narrow_sext: false,
        return_dup: false,
        class_split: false,
        compare_destinations: false,
        address_data_uses: false,
        carry_chain: true,
        global_copies: true,
        relax_classes: false,
        stop_if_unchanged: false,
        measure: false,
        remat_constants: false,
        data_constants: false,
        mul: crate::dagisel::mulprice::Mode::Pin,
        loop_carried_first: false,
        debug: false,
    };
}

impl Default for Options {
    fn default() -> Options {
        Options {
            code_model: CodeModel::Small,
            mid_end: true,
            size: false,
            size_libcalls: crate::libcalls::Mode::Auto,
            libcalls: None,
            strict: false,
            source_order: false,
            indexed: true,
            push_frame: true,
            push_arguments: true,
            short: true,
            hoist_flag_setters: true,
            reuse_shift_flags: true,
            word_jump_tables: true,
            reuse_shift_out_flags: true,
            post_inc_across_blocks: true,
            slot_registers: !llrm_support::env_flag!("LLRM_NO_SLOT_REG"),
            spill_fold: !llrm_support::env_flag!("LLRM_NO_SPILL_FOLD"),
            shared_cse: true,
            shared_early_tail_dup: true,
            direct_copies: false,
            shared_licm: true,
            licm_trial: false,
            shared_prelude: false,
            tail_duplicate: true,
            rematerialize_arguments: true,
            loop_top_by_jumps: true,
            call_targets: true,
            pc_calls: false,
            sext_adds: true,
            narrow_sext: true,
            return_dup: true,
            class_split: true,
            compare_destinations: true,
            address_data_uses: true,
            carry_chain: true,
            global_copies: true,
            relax_classes: true,
            stop_if_unchanged: false,
            measure: false,
            remat_constants: true,
            data_constants: true,
            mul: crate::dagisel::mulprice::Mode::Trial,
            loop_carried_first: true,
            debug: false,
        }
    }
}

/// The function after selection, allocation and expansion: its label, then
/// each block's label where a branch names it, and the instructions.
pub fn items(
    module: &Module,
    name: &str,
    cpu: Cpu,
) -> Result<Vec<Item>, String> {
    items_with(module, name, cpu, Options::default())
}

/// [`items`] with `options`.
///
/// A function an optional rewrite touched (the `adda`/`suba` fold, the copy of
/// a return block into its predecessors) is also built without it, and the
/// cheaper kept (`crate::trial`): each is priced before the code is known. A
/// function that saved a register is last built with the pin's join order,
/// which replaces the tuned one only when cheaper.
///
/// A function that saved a callee-saved register is also built once more with
/// the class relaxation ([`Options::relax_classes`]) on the choices the trials
/// made, and the relaxed build kept only where cheaper: the relaxation exists
/// to free a scratch register for a value, so a build that saves none has
/// nothing to gain. One extra build, not the sequence again: the sequence
/// cost a corpus 1.64 times the instructions, one file twice.
pub fn items_with(
    module: &Module,
    name: &str,
    cpu: Cpu,
    options: Options,
) -> Result<Vec<Item>, String> {
    let optimized;
    let module = if options.mid_end {
        let narrow = if !options.strict && !size_build(module, name, options) {
            NarrowMultiplies::Speed
        } else {
            NarrowMultiplies::Off
        };
        optimized = mid_end_narrowing(
            module,
            &M68k::for_cpu(cpu),
            Some(Rc::new(M68kMachine { cpu })),
            narrow,
            narrow == NarrowMultiplies::Speed,
            true,
        )?;
        &optimized
    } else {
        module
    };
    let options = Options { mid_end: false, global_copies: options.global_copies, ..options };
    let wants_size = size_build(module, name, options);
    let price = crate::timing::Price::of(wants_size);
    // The relaxation is the last choice of a build, so it is made before the
    // two builds of the shared `MachineCSE` are compared.
    let held = prefixes_of(name);
    let prefixes = &*held;
    if options.measure {
        // the first build of the trial sequence, which a module that stays
        // pc-relative takes from `prefixes` and does not build again
        let first =
            Options { measure: false, slot_registers: false, data_constants: false, relax_classes: false, ..options };
        return Ok(first_build(module, name, cpu, first, prefixes)?.0);
    }
    let wants_slots = options.slot_registers;
    // DEVIATE M68K-ONE-BUILD, continued: a speed build is not built again for
    // the relaxation or the shared `MachineCSE` (-O2 68020 over 165 programs:
    // no cell passes a gcc/clang clock bar either way). The slot registers
    // stay on in the one build.
    let one_build = !wants_size && !options.strict;
    let finished = |options: Options| -> Result<(Vec<Item>, bool, Options), String> {
        let (plain, saved, chosen, shared) =
            items_trials(module, name, cpu, Options { relax_classes: false, ..options }, prefixes)?;
        if !options.relax_classes || !saved || one_build {
            return Ok((plain, shared, chosen));
        }
        let relaxed_options = Options { relax_classes: true, stop_if_unchanged: true, ..chosen };
        let (relaxed, touched) = items_once(module, name, cpu, relaxed_options, prefixes)?;
        let relax = touched.relax_classes && crate::trial::keeps(&relaxed, &plain, cpu, price);
        // the later trials inherit these options: an early stop would return
        // them an empty build
        let relaxed_options = Options { stop_if_unchanged: false, ..relaxed_options };
        Ok(if relax { (relaxed, shared, relaxed_options) } else { (plain, shared, chosen) })
    };
    // The trials run without the slot registers, so their choices are the
    // pass's being off; it is tried once on the build they end on. A speed
    // build is the one build, with the pass on.
    // the held constants are tried last, on the build every other choice ended
    // on
    let held = options.data_constants && wants_size;
    let options = Options { slot_registers: options.slot_registers && one_build, data_constants: false, ..options };
    let (mut kept, shared, mut kept_options) = finished(options)?;
    if prefixes.capped.get() {
        return Ok(kept);
    }
    // The shared `MachineCSE` lengthens live ranges, and across calls they
    // spill. A function it changed is built through the whole sequence both
    // ways (the other trials' choices depend on the shape), the cheaper kept.
    if shared && !one_build {
        let (without, _, without_options) = finished(Options { shared_cse: false, ..options })?;
        if !crate::trial::keeps(&kept, &without, cpu, price) {
            trial_won(name, "shared_cse", crate::trial::keeps(&without, &kept, cpu, price));
            (kept, kept_options) = (without, without_options);
        }
    }
    // A function with no spill slot has nothing to move.
    if wants_slots && !one_build && prefixes.had_slots.get() {
        let (items, touched) =
            items_once(module, name, cpu, Options { slot_registers: true, ..kept_options }, prefixes)?;
        let mut best = kept;
        if touched.slot_registers && crate::trial::keeps(&items, &best, cpu, price) {
            best = items;
            kept_options = Options { slot_registers: true, ..kept_options };
        }
        // a slot read in place stays in the frame: the same build without the
        // fold may move it
        if touched.spill_folded {
            let options = Options { slot_registers: true, spill_fold: false, ..kept_options };
            let (items, touched) = items_once(module, name, cpu, options, prefixes)?;
            if touched.slot_registers && crate::trial::keeps(&items, &best, cpu, price) {
                trial_won(name, "spill_fold", true);
                best = items;
                kept_options = options;
            }
        }
        kept = best;
    }
    if held {
        let (items, touched) = items_once(
            module,
            name,
            cpu,
            Options { data_constants: true, stop_if_unchanged: true, ..kept_options },
            prefixes,
        )?;
        if touched.data_constants && crate::trial::keeps(&items, &kept, cpu, price) {
            trial_won(name, "data_constants", crate::trial::keeps(&items, &kept, cpu, price));
            kept = items;
        }
    }
    // The pin runs `MachineLICM` at every level; here -O1 and -Os make it a
    // build, on the choices the other trials ended on, kept only where it pays:
    // fewer clocks at -O1, fewer bytes (then clocks) at -Os.
    if licm_trial_wanted(options, wants_size) && licm_changes(module, name, cpu, options, prefixes)? {
        let (hoisted, _) = items_once(module, name, cpu, Options { licm_trial: true, ..kept_options }, prefixes)?;
        let better = if wants_size {
            crate::trial::keeps(&hoisted, &kept, cpu, price)
        } else {
            crate::trial::keeps_faster(&hoisted, &kept, cpu)
        };
        if better {
            trial_won(name, "licm", true);
            kept = hoisted;
        }
    }
    Ok(kept)
}

/// The trials of [`items_with`] on a module the mid-end has run on: the items,
/// whether the first build saved a callee-saved register, and the options the
/// trials ended on.
/// `LLRM_DEBUG=builds`: a trial's other build beat the one kept.
fn trial_won(
    name: &str,
    trial: &str,
    strictly: bool,
) {
    if llrm_support::debug::enabled("builds") {
        eprintln!("[{}] {name} {trial}", if strictly { "won" } else { "tie" });
    }
}

/// The rewrites a build tries both ways (a trial set per level). A rewrite left
/// out stands as the first build has it. -Os tries every one; -O1 keeps the
/// multiply (its price counts the `__mulsi3` the program links, mul_synth.rs)
/// and the two that win: over 13 units at -O1, compare_destinations won 426 of
/// 561 builds and address_data_uses 53 of 246, against remat 4 of 335 and
/// global_copies 16 of 408. QuickrBasic at -O1: -15% compile instructions,
/// +0.2-0.3% bytes, corpus clocks geomean 0.996-0.998; known_loads_walks is
/// +2-2.5%, carried by global_copies.
#[derive(Clone, Copy)]
struct TrialSet {
    mul: bool,
    address_data_uses: bool,
    class_split: bool,
    tail_dup: bool,
    return_dup: bool,
    global_copies: bool,
    remat: bool,
    compare_destinations: bool,
}

impl TrialSet {
    fn at(wants_size: bool) -> TrialSet {
        TrialSet {
            mul: true,
            address_data_uses: true,
            class_split: wants_size,
            tail_dup: wants_size,
            return_dup: wants_size,
            global_copies: wants_size,
            remat: wants_size,
            compare_destinations: true,
        }
    }
}

fn items_trials(
    module: &Module,
    name: &str,
    cpu: Cpu,
    options: Options,
    prefixes: &Prefixes,
) -> Result<(Vec<Item>, bool, Options, bool), String> {
    let mut options = options;
    let (mut kept, touched) = first_build(module, name, cpu, options, prefixes)?;
    let saved = touched.global_copies;
    // TRIAL-CAP (`Tuning::trial_builds`): the function's trials are made
    // together or not at all.
    let insts = kept.iter().filter(|item| matches!(item, Item::Inst(_))).count();
    if crate::dagisel::function::tuning().trial_builds(size_build(module, name, options), insts, 1) == 0 {
        prefixes.capped.set(true);
        return Ok((kept, false, options, false));
    }
    if llrm_support::debug::enabled("builds") {
        eprintln!(
            "[builds] {name} trials: tail_dup {} return_dup {} class_split {} compare_destinations {} carry_chain {} global_copies {} mul_trial {} remat_constants {} data_constants {} shared_cse {}",
            touched.tail_dup,
            touched.return_dup,
            touched.class_split,
            touched.compare_destinations,
            touched.carry_chain,
            touched.global_copies,
            touched.mul_trial,
            touched.remat_constants,
            touched.data_constants,
            touched.shared_cse
        );
    }
    let wants_size = size_build(module, name, options);
    // DEVIATE M68K-ONE-BUILD (owner m68k, exit 2027-01-31): the pin builds a
    // function once. At -O2/-O3 each optional rewrite is kept as the first
    // build has it (the cold-chain price, `M68K-MUL-COLD`, answers what the
    // multiply trial did); the size and -O1 builds still try each rewrite
    // both ways. The shared-CSE trial stays: dropping it grew
    // div_constants_short +232 B. -O2 68020 over 165 programs: -154 B, 10
    // smaller, 6 larger; matmul 4472 M to 2258 M instructions.
    if !touched.any() || (!wants_size && !options.strict) {
        return Ok((kept, saved, options, touched.shared_cse));
    }
    let price = crate::timing::Price::of(wants_size);
    let set = TrialSet::at(wants_size);
    // first: the multiply decides the shape of the rest, and its price counts
    // the library routine, which the other rewrites do not touch
    if touched.mul_trial && set.mul {
        use crate::dagisel::mulprice::Mode;
        let without = Options { mul: Mode::Kept, ..options };
        let (plain, _) = items_once(module, name, cpu, without, prefixes)?;
        let linked = crate::routine::mulsi3_share(module, name, cpu, price);
        crate::lowered::read_mulsi3_share(price, linked);
        if touched.mul_synthesized {
            // DEVIATE G2: the pin's shapes are judged as before (clocks
            // count wherever they run); a chain beyond them only against
            // that winner, and its clocks only inside loops
            let shapes = Options { mul: Mode::TrialPinShapes, ..options };
            let (pin, _) = items_once(module, name, cpu, shapes, prefixes)?;
            let (base, base_options) = if crate::trial::prefers_without_linking(&pin, &plain, cpu, price, true, linked)
            {
                (plain, without)
            } else {
                (pin, shapes)
            };
            if crate::trial::prefers_without_linking(&kept, &base, cpu, price, false, linked) {
                trial_won(name, "mul", crate::trial::keeps(&base, &kept, cpu, price));
                kept = base;
                options = base_options;
            }
        } else if crate::trial::prefers_without_linking(&kept, &plain, cpu, price, true, linked) {
            trial_won(name, "mul", crate::trial::keeps(&plain, &kept, cpu, price));
            kept = plain;
            options = without;
        }
    }
    // before the rest: the other trials price their builds with this one's
    // choice made
    if touched.address_data_uses && set.address_data_uses {
        let without = Options { address_data_uses: false, ..options };
        let (plain, _) = items_once(module, name, cpu, without, prefixes)?;
        if !crate::trial::keeps(&kept, &plain, cpu, price) {
            trial_won(name, "address_data_uses", crate::trial::keeps(&plain, &kept, cpu, price));
            kept = plain;
            options = without;
        }
    }
    if touched.class_split && set.class_split {
        let without = Options { class_split: false, ..options };
        let (plain, _) = items_once(module, name, cpu, without, prefixes)?;
        if !crate::trial::keeps(&kept, &plain, cpu, price) {
            trial_won(name, "class_split", crate::trial::keeps(&plain, &kept, cpu, price));
            kept = plain;
            options = without;
        }
    }
    if touched.tail_dup && set.tail_dup {
        let without = Options { tail_duplicate: false, ..options };
        let (plain, _) = items_once(module, name, cpu, without, prefixes)?;
        if !crate::trial::keeps(&kept, &plain, cpu, price) {
            trial_won(name, "tail_dup", crate::trial::keeps(&plain, &kept, cpu, price));
            kept = plain;
            options = without;
        }
    }
    if touched.return_dup && set.return_dup {
        let without = Options { return_dup: false, ..options };
        let (plain, _) = items_once(module, name, cpu, without, prefixes)?;
        if !crate::trial::keeps(&kept, &plain, cpu, price) {
            trial_won(name, "return_dup", crate::trial::keeps(&plain, &kept, cpu, price));
            kept = plain;
            options = without;
        }
    }
    if touched.global_copies && set.global_copies {
        // the default stands unless the other join order is cheaper
        let other = Options { global_copies: false, ..options };
        let (items, _) = items_once(module, name, cpu, other, prefixes)?;
        if crate::trial::keeps(&items, &kept, cpu, price) {
            trial_won(name, "global_copies", crate::trial::keeps(&items, &kept, cpu, price));
            kept = items;
            options = other;
        }
    }
    // The size build does not try it: over 165 programs at -Os the build
    // without rematerialisation was never smaller (0 of 164, same bytes with
    // the trial off) and the trial was one build in each of them.
    if touched.remat_constants && !wants_size && set.remat {
        let without = Options { remat_constants: false, ..options };
        let (plain, _) = items_once(module, name, cpu, without, prefixes)?;
        if !crate::trial::keeps(&kept, &plain, cpu, price) {
            trial_won(name, "remat", crate::trial::keeps(&plain, &kept, cpu, price));
            kept = plain;
            options = without;
        }
    }
    // last: the two builds compared are final, the other choices made
    if touched.compare_destinations && set.compare_destinations {
        let without = Options { compare_destinations: false, ..options };
        let (plain, _) = items_once(module, name, cpu, without, prefixes)?;
        if !crate::trial::keeps(&kept, &plain, cpu, price) {
            trial_won(name, "compare_destinations", crate::trial::keeps(&plain, &kept, cpu, price));
            kept = plain;
        }
    }
    Ok((kept, saved, options, touched.shared_cse))
}

/// Whether `function` carries through the extend flag: an `addx`, `subx` or
/// `negx` (a subtract from a constant zero high half is `negx`).
/// A tied def and use share a register once allocated: a write-back form such
/// as `add.w (An)+, Dn` is printed from its use, so a def allocated elsewhere
/// would leave the pointer it should have moved where it was.
fn verify_ties(
    function: &crate::mfunc::MFunction,
    assignment: &llrm_spike_mf::regalloc::Assignment,
) -> Result<(), String> {
    let root = |reg: &llrm_spike_mf::Reg| match reg {
        llrm_spike_mf::Reg::Virt(v) => crate::REGISTER_INFO.root(assignment.0[*v as usize]),
        llrm_spike_mf::Reg::Phys(id) => crate::REGISTER_INFO.root(*id),
    };
    for inst in function.blocks.iter().flat_map(|block| &block.insts) {
        for &(def, used) in &inst.ties {
            if let (llrm_spike_mf::Operand::Def(def), llrm_spike_mf::Operand::Use(used)) =
                (&inst.operands[def], &inst.operands[used])
                && root(def) != root(used)
            {
                return Err(format!(
                    "{}: {:?} ties a def and a use allocated to different registers",
                    function.name, inst.kind
                ));
            }
        }
    }
    Ok(())
}

pub fn uses_extend(function: &crate::mfunc::MFunction) -> bool {
    function
        .blocks
        .iter()
        .flat_map(|block| &block.insts)
        .any(
            |inst| matches!(
                inst.kind,
                llrm_spike_mf::Kind::Op(name) if ["ADDX", "SUBX", "NEGX"].iter().any(|row| name.starts_with(row))
            ),
        )
}

/// The optional rewrites a build used.
#[derive(Clone, Copy, Default)]
struct Touched {
    /// A block was copied into the arms that jump to it
    /// ([`llrm_spike_mf::taildup::tail_duplicate`]).
    tail_dup: bool,
    return_dup: bool,
    class_split: bool,
    /// A compare's destination was left to the allocator's choice of an
    /// address or a data register ([`crate::addrcmp`]).
    compare_destinations: bool,
    /// A pointer add was kept in an address register for a result an
    /// either-class operand reads ([`crate::addrarith::address_adds`]).
    address_data_uses: bool,
    /// The function has an `addx`, `subx` or `negx` ([`uses_extend`]).
    carry_chain: bool,
    /// The build saved a callee-saved register: the join order may have cost
    /// it.
    global_copies: bool,
    /// The build decomposed a multiply ([`crate::dagisel::mulprice::Chain`]).
    mul_trial: bool,
    /// The build widened the class of a pass-through copy temp.
    relax_classes: bool,
    /// The build marked a `moveq` constant rematerializable
    /// ([`crate::moveqremat`]).
    remat_constants: bool,
    /// The build held a `moveq` constant in a data register.
    data_constants: bool,
    /// The shared `MachineCSE` changed the function.
    shared_cse: bool,
    /// A spill slot moved into an address register ([`crate::slotreg`]).
    slot_registers: bool,
    /// An instruction reads a spill slot in place ([`crate::spillfold`]).
    spill_folded: bool,
    /// ... and one of them was a chain beyond the pin's shape (DEVIATE G2): the
    /// trial credits clocks only inside loops, since a straight-line multiply
    /// may never run.
    mul_synthesized: bool,
}

impl Touched {
    fn any(self) -> bool {
        self.tail_dup
            || self.return_dup
            || self.class_split
            || self.compare_destinations
            || self.address_data_uses
            || self.global_copies
            || self.mul_trial
            || self.remat_constants
    }
}

/// Whether `name` is built for size: the level, or an `optsize`/`minsize`
/// attribute.
fn size_build(
    module: &Module,
    name: &str,
    options: Options,
) -> bool {
    options.size
        || module
            .named(name)
            .and_then(|id| module.global(id).function())
            .is_some_and(|one| has(&one.attrs, "optsize") || has(&one.attrs, "minsize"))
}

/// Whether -O1/-Os, which leave the shared `MachineLICM` off, try it in a
/// build of its own.
fn licm_trial_wanted(
    options: Options,
    wants_size: bool,
) -> bool {
    options.shared_licm && !options.licm_trial && (options.strict || wants_size)
}

/// Whether the shared `MachineLICM` runs on a function.
///
/// DEVIATE M68K-LICM-SPEED (owner m68k, exit 2026-12-31): the pin runs it
/// at every level but -O0. -O2/-O3 run it; -O1 and -Os run it in a trial build
/// (`licm_trial`) kept only where it pays: a hoisted address holds a register
/// for the loop and the private passes lose bytes to the spills. Run
/// unconditionally (2026-12-07): -Os +2.0 KB corpus, +1.1/+1.3 KB QuickrBasic
/// (68000/68020); -O1 +1.3/+1.6 KB, +0.8/+1.4 KB, and 0.3% slower (geomean of
/// the corpus programs that change). The trial's variants read this too: a
/// stage that does not run must not change the emission.
fn licm_runs(
    options: Options,
    wants_size: bool,
) -> bool {
    options.shared_licm && (options.licm_trial || (!wants_size && !options.strict))
}

/// Whether the shared `MachineLICM` would change the function as `options`
/// build it: a trial of it has nothing to gain where it would not.
fn licm_changes(
    module: &Module,
    name: &str,
    cpu: Cpu,
    options: Options,
    prefixes: &Prefixes,
) -> Result<bool, String> {
    let rewritten = rewritten(module, name, cpu, options, prefixes)?;
    let hoisted = hoisted(&rewritten, prefixes)?;
    Ok(!same_instructions(&rewritten.prepared.0, &hoisted))
}

fn same_instructions(
    a: &crate::mfunc::MFunction,
    b: &crate::mfunc::MFunction,
) -> bool {
    a.blocks.len() == b.blocks.len() && a.blocks.iter().zip(&b.blocks).all(|(a, b)| a.insts == b.insts)
}

/// The bytes of `items` as assembled (a branch not yet sized counts 6).
pub fn items_bytes(items: &[Item]) -> usize {
    items
        .iter()
        .map(|item| match item {
            Item::Inst(inst) => crate::instprice::size_of(inst).unwrap_or(6),
            Item::Bytes(bytes) => bytes.len(),
            Item::Table(labels) => 4 * labels.len(),
            Item::WordTable(labels) => 2 * labels.len(),
            _ => 0,
        })
        .sum()
}

/// The runtime calls the size-built functions of `module` make, as a
/// [`crate::libcalls::mask`]: chosen once for the module (M68K-SIZE-LIBCALL),
/// by the bytes each function builds to with and without them.
pub fn libcalls_for(
    module: &Module,
    cpu: Cpu,
    options: Options,
) -> u8 {
    libcalls_built_by(module, cpu, options, |name, options| items_with(module, name, cpu, options))
}

/// [`libcalls_for`], a function's build under some options made by `build`.
pub fn libcalls_built_by(
    module: &Module,
    cpu: Cpu,
    options: Options,
    build: impl Fn(&str, Options) -> Result<Vec<Item>, String>,
) -> u8 {
    let kinds = crate::libcalls::chosen(
        module,
        cpu,
        options.size_libcalls,
        |one| options.size || has(&one.attrs, "optsize") || has(&one.attrs, "minsize"),
        |name, kinds| {
            // The price is one build: a call against a loop differs by far more
            // than a trial moves, and each trial set costs several
            // builds (x2.65 compile time).
            let options = Options {
                libcalls: Some(crate::libcalls::mask(kinds)),
                shared_cse: false,
                tail_duplicate: false,
                return_dup: false,
                class_split: false,
                compare_destinations: false,
                address_data_uses: false,
                global_copies: false,
                relax_classes: false,
                remat_constants: false,
                data_constants: false,
                slot_registers: false,
                ..options
            };
            build(name, options).map(|items| items_bytes(&items))
        },
    );
    crate::libcalls::mask(&kinds)
}

/// Everything that decides what selection and emission make of a function: the
/// trials of [`items_with`] that change none of it share one result.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Selection {
    source_order: bool,
    indexed: bool,
    short: bool,
    absolute_data: bool,
    wants_size: bool,
    strict: bool,
    carry_chain: bool,
    mul: crate::dagisel::mulprice::Mode,
    libcalls: Vec<crate::libcalls::Kind>,
    direct_copies: bool,
    copy_destinations: bool,
}

thread_local! {
    static RUNS: std::cell::Cell<Runs> = const { std::cell::Cell::new(Runs { builds: 0, selections: 0, early: 0, hoists: 0, late: 0, allocations: 0, expansions: 0, searches: 0 }) };
}

/// How often this thread ran each stage of a build: the regression tests of
/// the shared stages count them.
#[derive(Clone, Copy, Debug)]
pub struct Runs {
    pub builds: usize,
    pub selections: usize,
    /// The rewrites up to the shared `MachineCSE`.
    pub early: usize,
    /// The shared `MachineLICM`.
    pub hoists: usize,
    /// The rewrites from `MachineSink` to allocation.
    pub late: usize,
    /// Builds that reached allocation.
    pub allocations: usize,
    /// Expansions of a function to its instructions (`finish_with`).
    pub expansions: usize,
    /// Call-target searches made (the others took an answer given before).
    pub searches: usize,
}

pub fn runs() -> Runs {
    RUNS.with(std::cell::Cell::get)
}

fn counted(count: impl FnOnce(&mut Runs)) {
    RUNS.with(|runs| {
        let mut now = runs.get();
        count(&mut now);
        runs.set(now);
    });
}

/// The function as emitted, with whether the build decomposed a multiply and
/// took a chain beyond the pin's shape.
type Emission = (crate::mfunc::MFunction, bool, bool);

type Memo<K, V> = llrm_codegen::backend::reuse::Keyed<K, V>;

/// The call targets chosen, and the expansion that priced the choice.
type Found = (Vec<(String, llrm_lir::registers::RegId)>, Option<Vec<Line>>);

/// One question put to [`crate::calltarget::choose`] and its answer: the
/// search reads nothing but these, so a build that reaches the same function
/// with the same allocation (a trial that left it as it was, a lowering of the
/// module that left it as it was) takes the answer.
struct Search {
    function: crate::mfunc::MFunction,
    assignment: Vec<llrm_lir::registers::RegId>,
    slots: Vec<i32>,
    /// What the expansion reads besides: the function's number, the cpu, size,
    /// the frame and argument pushes and the short forms.
    reads: (usize, Cpu, bool, bool, bool, bool),
    found: Found,
}

/// The instructions the searches kept hold: past this the kept ones go.
const SEARCHES_KEPT_INSTS: usize = 3_000_000;

thread_local! {
    /// The searches made on this thread, by function name.
    static SEARCHES: std::cell::RefCell<(usize, llrm_support::hash::HashMap<String, Vec<Search>>)> =
        std::cell::RefCell::new((0, Default::default()));
}

fn remembered_search(
    name: &str,
    same: impl Fn(&Search) -> bool,
) -> Option<Found> {
    SEARCHES.with(|kept| kept.borrow().1.get(name)?.iter().find(|one| same(one)).map(|one| one.found.clone()))
}

fn remember_search(
    name: &str,
    search: Search,
) {
    SEARCHES.with(|kept| {
        let mut kept = kept.borrow_mut();
        if kept.0 > SEARCHES_KEPT_INSTS {
            *kept = (0, Default::default());
        }
        kept.0 += search.function.blocks.iter().map(|block| block.insts.len()).sum::<usize>();
        kept.1.entry(name.to_string()).or_default().push(search);
    });
}

/// The function before allocation, with what its rewrites touched.
type Prepared = (crate::mfunc::MFunction, Touched);

/// What the builds of one function share, stage by stage. Each key is the
/// inputs the stage and those before it read, so a trial that changes only a
/// later option takes the earlier stages' result: selection and emission (a
/// third of a build; only the multiply and carry-chain trials change its
/// inputs), the rewrites up to the shared `MachineCSE`, and the rest of
/// the rewrites before allocation. The options as text: a new option is in
/// every key until it is taken out below.
#[derive(Default)]
struct Prefixes {
    emitted: Memo<Selection, Emission>,
    /// The machine rewrites before the shared stages.
    rewritten: Memo<(Selection, String), Rc<Prepared>>,
    /// ... and the shared `MachineLICM` over them.
    hoisted: Memo<(Selection, String), Rc<crate::mfunc::MFunction>>,
    early: Memo<(Selection, String), Prepared>,
    late: Memo<(Selection, String), Prepared>,
    /// The first build of the trial sequence, by the options it was made with.
    first: Memo<String, (Vec<Item>, Touched)>,
    /// Some build had a spill slot ([`crate::slotreg`] has something to move).
    had_slots: std::cell::Cell<bool>,
    /// The first build is over `Tuning::trial_insts_max`: no other is made.
    capped: std::cell::Cell<bool>,
}

/// The first build of a function's trial sequence: the build every trial is
/// judged against, and what a measuring build of the module is.
fn first_build(
    module: &Module,
    name: &str,
    cpu: Cpu,
    options: Options,
    prefixes: &Prefixes,
) -> Result<(Vec<Item>, Touched), String> {
    prefixes.first.get_or(format!("{options:?}"), || items_once(module, name, cpu, options, prefixes))
}

thread_local! {
    static MEASURED: std::cell::RefCell<Option<llrm_support::hash::HashMap<String, Rc<Prefixes>>>> =
        const { std::cell::RefCell::new(None) };
}

/// The builds a module's measuring pass made, kept for the build that follows
/// it in the same model (`driver::object_flagged`): while one is alive, a
/// function takes its `Prefixes` from the pass, so its first build and the
/// stages it filled are not made again.
pub struct MeasuredBuilds;

impl MeasuredBuilds {
    pub fn begin() -> Self {
        MEASURED.with(|held| *held.borrow_mut() = Some(Default::default()));
        MeasuredBuilds
    }

    /// The module is built in another model than the pass measured: nothing
    /// of it stands.
    pub fn forget(&self) {
        MEASURED.with(|held| *held.borrow_mut() = Some(Default::default()));
    }
}

impl Drop for MeasuredBuilds {
    fn drop(&mut self) {
        MEASURED.with(|held| *held.borrow_mut() = None);
    }
}

fn prefixes_of(name: &str) -> Rc<Prefixes> {
    MEASURED.with(|held| match held.borrow_mut().as_mut() {
        Some(builds) => Rc::clone(builds.entry(name.to_string()).or_default()),
        None => Rc::default(),
    })
}

/// The options that only the stages after `MachineCSE` read, left out of the
/// key of the stage before it.
fn before_late_stage(options: Options) -> Options {
    Options {
        relax_classes: false,
        remat_constants: false,
        data_constants: false,
        stop_if_unchanged: false,
        ..before_allocation(options)
    }
}

/// The options that only the shared stages and those after them read.
fn before_shared_stages(options: Options) -> Options {
    Options { shared_cse: false, licm_trial: false, ..before_late_stage(options) }
}

/// The options that only allocation and the stages after it read.
fn before_allocation(options: Options) -> Options {
    Options {
        global_copies: false,
        tail_duplicate: false,
        return_dup: false,
        slot_registers: false,
        spill_fold: false,
        ..options
    }
}

/// The function's place among the module's defined functions: the number of
/// its `.LBB` labels.
pub fn function_number(
    module: &Module,
    id: llrm_mir::context::GlobalId,
) -> usize {
    module.functions().filter(|(_, _, one)| !one.is_declaration()).position(|(one, _, _)| one == id).unwrap_or(0)
}

/// A function after the machine rewrites and before the shared stages.
struct Rewritten {
    key: (Selection, String),
    prepared: Rc<Prepared>,
}

/// `one` after the shared `MachineLICM`.
fn hoisted(
    one: &Rewritten,
    prefixes: &Prefixes,
) -> Result<Rc<crate::mfunc::MFunction>, String> {
    prefixes
        .hoisted
        .get_or(
            one.key.clone(),
            || {
                counted(|runs| runs.hoists += 1);
                crate::regalloc::shared_licm(&one.prepared.0, one.key.0.wants_size).map(Rc::new)
            },
        )
}

/// Selection, emission and the machine rewrites of `name`.
fn rewritten(
    module: &Module,
    name: &str,
    cpu: Cpu,
    options: Options,
    prefixes: &Prefixes,
) -> Result<Rewritten, String> {
    let id = module.named(name).ok_or_else(|| format!("no function @{name}"))?;
    let wants_size =
        module.global(id).function().is_some_and(|one| llrm_spike_mf::mfunc::built_for_size(options.size, one));
    // DEVIATE M68K-SIZE-LIBCALL (`crate::libcalls`): the 68000 and 68010 always
    // call the counts; their variable shifts are chosen like the 68020's
    let libcalls = if wants_size {
        let mut kinds =
            crate::libcalls::from_mask(options.libcalls.unwrap_or_else(|| libcalls_for(module, cpu, options)));
        kinds.retain(|&kind| crate::libcalls::decided_at(kind, cpu));
        kinds
    } else {
        Vec::new()
    };
    let selection = Selection {
        source_order: options.source_order,
        indexed: options.indexed,
        short: options.short,
        absolute_data: options.code_model.absolute_data(),
        wants_size,
        strict: options.strict,
        carry_chain: options.carry_chain,
        mul: options.mul,
        libcalls: libcalls.clone(),
        direct_copies: options.direct_copies,
        // what the hosted stages read: a result is defined in its copy's
        // register
        copy_destinations: options.direct_copies || options.shared_cse || licm_runs(options, wants_size),
    };
    let (emitted, mul_used, mul_synthesized) = prefixes
        .emitted
        .get_or(
            selection.clone(),
            || {
                let selection = &selection;
                counted(|runs| runs.selections += 1);
                let chain = crate::dagisel::mulprice::Chain::of(selection.mul);
                let blocks = {
                    let _span = llrm_support::debug::span("m68k select");
                    select_function_with(
                        module,
                        name,
                        cpu,
                        selection.source_order,
                        selection.indexed,
                        selection.short,
                        selection.absolute_data,
                        selection.wants_size,
                        selection.carry_chain,
                        crate::timing::Price::of(selection.wants_size),
                        &chain,
                        &selection.libcalls,
                    )?
                };
                let _span = llrm_support::debug::span("m68k emit");
                let mut function = emit_with(
                    name,
                    &blocks,
                    Shape { direct_copies: selection.direct_copies, copy_destinations: selection.copy_destinations },
                )?;
                function.optimize_for_size = selection.wants_size;
                Ok((function, chain.used(), chain.synthesized()))
            },
        )?;
    let key = (selection, format!("{:?}", before_shared_stages(options)));
    let prepared = prefixes.rewritten.get_or(key.clone(), || {
        let mut function = emitted.clone();
        let mut touched = Touched::default();
        touched.carry_chain = options.carry_chain && uses_extend(&function);
        touched.mul_trial = options.mul == crate::dagisel::mulprice::Mode::Trial && mul_used;
        touched.mul_synthesized = mul_synthesized;
        function.returns_twice =
            module.global(id).function().is_some_and(|one| llrm_mir::memory::calls_returns_twice(module, one));
        // `addMachineSSAOptimization`: what selection built and nothing
        // reads, before the selects become branches
        llrm_spike_mf::dead_machine_instruction_elim(&mut function);
        if options.short {
            crate::cmpelim::eliminate_tests(&mut function, options.hoist_flag_setters, options.rematerialize_arguments);
            if options.reuse_shift_flags {
                crate::cmpshift::reuse_shift_flags(&mut function);
            }
            crate::shiftadd::shifts_to_adds(&mut function);
            crate::negadd::negative_adds_to_subq(&mut function);
            crate::boolbyte::scc_booleans(&mut function);
            crate::addrroles::address_roles(&mut function);
            crate::addrarith::address_adds(&mut function, cpu, wants_size, options.compare_destinations, false);
            crate::addrload::address_loads(&mut function);
            // a trial only runs at a size or strict build: elsewhere the
            // first build is the one kept
            if options.address_data_uses && (wants_size || options.strict) {
                touched.address_data_uses =
                    crate::addrarith::address_adds(&mut function, cpu, wants_size, options.compare_destinations, true)
                        > 0;
            }
            crate::foldload::fold_loads(&mut function);
            crate::divrem::remainders_from_quotients(&mut function);
            if wants_size {
                crate::foldarg::fold_argument_loads(&mut function);
            }
            if options.compare_destinations {
                touched.compare_destinations = crate::addrcmp::widen_compare_destinations(&mut function) > 0;
            }
            // priced inside the pass (`Price`), so a function it changed is
            // not built again
            if options.sext_adds {
                crate::sextacc::sign_extended_words(&mut function, cpu, crate::timing::Price::of(wants_size));
            }
            if options.narrow_sext {
                crate::narrowext::narrow_extensions(&mut function, cpu);
            }
            if options.class_split {
                touched.class_split = crate::classsplit::hold_in_data_registers(&mut function) > 0;
            }
            if options.word_jump_tables {
                crate::wordtable::word_offset_tables(&mut function);
            }
            if cpu.at_least(Cpu::M68020) {
                crate::scaledindex::scale_indexes(&mut function);
            }
            if options.indexed && options.post_inc_across_blocks {
                crate::loopinc::post_increment_across_blocks(&mut function);
            }
        }
        function.odds = Some(edge_odds(module, name)?);
        expand_cmov(&mut function)?;
        if options.shared_early_tail_dup {
            function = crate::regalloc::shared_early_tail_duplicate(&function, wants_size)?;
        }
        Ok(Rc::new((function, touched)))
    })?;
    Ok(Rewritten { key, prepared })
}

/// One build of the function, and the optional rewrites that changed it.
fn items_once(
    module: &Module,
    name: &str,
    cpu: Cpu,
    options: Options,
    prefixes: &Prefixes,
) -> Result<(Vec<Item>, Touched), String> {
    // one full select, allocate and emit; a function with optional rewrites
    // runs it again per trial
    counted(|runs| runs.builds += 1);
    let _build = llrm_support::debug::span("m68k build");
    if llrm_support::debug::enabled("builds") {
        eprintln!("[builds] {name}");
    }
    let id = module.named(name).ok_or_else(|| format!("no function @{name}"))?;
    let number = function_number(module, id);
    let sp = llrm_support::debug::span("m68k prealloc");
    let rewritten = rewritten(module, name, cpu, options, prefixes)?;
    let selection = rewritten.key.0.clone();
    let wants_size = selection.wants_size;
    let (function, touched) =
        prefixes.early.get_or((selection.clone(), format!("{:?}", before_late_stage(options))), || {
            counted(|runs| runs.early += 1);
            let (before, mut touched) = (&rewritten.prepared.0, rewritten.prepared.1);
            let mut function =
                if licm_runs(options, wants_size) { (*hoisted(&rewritten, prefixes)?).clone() } else { before.clone() };
            if options.shared_cse {
                let shared = crate::regalloc::shared_cse(&function)?;
                touched.shared_cse = !same_instructions(&function, &shared);
                function = shared;
            }
            Ok((function, touched))
        })?;
    let (mut function, mut touched) =
        prefixes.late.get_or((selection, format!("{:?}", before_late_stage(options))), || {
            counted(|runs| runs.late += 1);
            let (mut function, touched) = (function, touched);
            machine_sink(&mut function);
            // The pin's second `DeadMachineInstructionElim`, after sinking and
            // before PHI elimination: what they left unread.
            llrm_spike_mf::dead_machine_instruction_elim(&mut function);
            if options.short && options.reuse_shift_out_flags {
                crate::cmpcarry::reuse_shift_out_flags(&mut function);
                crate::cmpcarry::reuse_borrow_flags(&mut function);
            }
            crate::regalloc::split_flag_edges(&mut function);
            if !options.shared_prelude {
                eliminate_phis_with(&mut function, false);
            }
            fold_reserved_copies(&mut function);
            if options.short {
                crate::commutative::mark_commutative(&mut function, wants_size);
            }
            if !options.shared_prelude {
                commute_tied(&mut function);
                two_address(&mut function);
            }
            Ok((function, touched))
        })?;
    // the last rewrites, outside the shared stage: a trial of one of them
    // reads the stage's result instead of making it again
    if options.indexed && options.relax_classes && !options.shared_prelude {
        touched.relax_classes = crate::regalloc::relax_copy_only_classes(&mut function);
    }
    if options.remat_constants {
        touched.remat_constants = crate::moveqremat::rematerializable_constants(&mut function) > 0;
    }
    if options.data_constants && wants_size {
        touched.data_constants = crate::moveqremat::hold_in_data_registers(&mut function) > 0;
    }
    if options.stop_if_unchanged && !touched.relax_classes && !touched.data_constants {
        return Ok((Vec::new(), touched));
    }
    drop(sp);
    // spill slots are numbered after the static allocas
    let first_slot = function.locals.iter().map(|local| local.0 + 1).max().unwrap_or(0);
    crate::mirdump::dump("before allocation", &function, None);
    counted(|runs| runs.allocations += 1);
    let allocating = llrm_support::debug::span("m68k allocate");
    let a6_for_calls = options.short && options.call_targets && crate::calltarget::pays(&function, cpu);
    let (assignment, slots) = if llrm_support::env_set("LLRM_M68K_SPIKE") {
        crate::regalloc::allocate_spilling_by_frequency(&mut function, first_slot)?
    } else {
        crate::spillfold::scoped(options.spill_fold, || {
            crate::regalloc::allocate_greedy_after(
                &mut function,
                wants_size,
                options.indexed,
                options.rematerialize_arguments,
                options.global_copies,
                options.loop_carried_first,
                a6_for_calls,
                options.shared_prelude.then_some(&crate::regalloc::shared_prelude as llrm_spike_mf::tolir::Prelude),
            )
        })?
    };
    touched.spill_folded = crate::spillfold::has_folded_reads(&function);
    drop(allocating);
    let mut slots: Vec<i32> = slots.into_iter().map(|(slot, _)| slot).collect();
    let sp = llrm_support::debug::span("m68k postalloc");
    verify_ties(&function, &assignment)?;
    touched.global_copies = options.global_copies && crate::calltarget::saves_a_register(&function, &assignment);
    if options.short {
        crate::addrarith::refine_lea_round_trips(&mut function, &assignment, cpu, wants_size);
        crate::addrarith::refine_address_adds(&mut function, &assignment, cpu, wants_size);
        crate::chain::post_increment_chains(&mut function, &assignment, cpu, wants_size);
        crate::addrcmp::compare_in_address_register(&mut function, &assignment);
        crate::addrcmp::compare_address_registers(&mut function, &assignment);
        crate::addrcmp::word_immediates(&mut function);
        crate::narrow::merge_logic_immediates(&mut function, &assignment);
        crate::narrow::copied_masks_as_extensions(&mut function, &assignment);
        crate::consts::materialize_constants(&mut function, &assignment, cpu, wants_size);
        crate::constreg::constant_into_destination(&mut function, &assignment, cpu, wants_size);
        // DEVIATE M68K-POSTALLOC-ORDER (owner m68k, exit 2027-03-13, review
        // 2027-01-14): the pin selects the 32-bit immediate form at
        // isel (M68kInstrArithmetic.td L993-998) and has neither pass. Rule: a
        // better-form rewrite takes precedence over a last-resort narrowing. So
        // `narrow_logic_immediates` follows `constant_into_destination`
        // (a narrowed `or.w #k` no longer matches its `moveq` form) and
        // precedes `immediate_from_free_register` (on the 68000 `or.w #k`, 8
        // clk, beats `moveq` + `or.l`, 12).
        crate::narrow::narrow_logic_immediates(&mut function, &assignment);
        crate::constreg::immediate_from_free_register(&mut function, &assignment);
        crate::narrow_add::narrow_adds(&mut function, &assignment);
        crate::narrow_add::narrow_compares(&mut function, &assignment);
        crate::narrow_add::narrow_counters(&mut function, &assignment);
    }
    remove_identity_copies(&mut function, &assignment);
    remove_redundant_copies(&mut function, &assignment);
    crate::mirdump::dump("after allocation", &function, Some(&assignment));
    if options.hoist_flag_setters {
        crate::cmpelim::eliminate_adjacent_tests(&mut function, &assignment);
    }
    llrm_spike_mf::spill::remove_dead_slot_stores::<crate::regalloc::M68kRegisters>(
        &mut function,
        &assignment,
        &crate::REGISTER_INFO,
        &slots,
    );
    if options.short {
        crate::spillhoist::hoist_spills(&mut function, &assignment);
    }
    if options.short && options.slot_registers {
        let moved = crate::slotreg::slots_in_address_registers(&mut function, &assignment, &slots);
        touched.slot_registers = !moved.is_empty();
        slots.retain(|slot| !moved.contains(slot));
    }
    if options.short {
        crate::cmpdup::drop_repeated_compares(&mut function, &assignment);
        crate::spillmove::spills_as_moves(&mut function, &assignment, cpu, crate::timing::Price::of(wants_size));
    }
    preserve_flags(&mut function, &assignment)?;
    restore_remade_flags(&mut function);
    crate::ccrcopy::drop_redundant_restores(&mut function, &assignment);
    branch_fold(&mut function, &assignment, wants_size);
    if !wants_size {
        // The pin copies a computed jump's block here, up to
        // `POST_ALLOCATION_COMPUTED_JUMP_SIZE` (TailDuplicator.cpp#L617).
        // DEVIATE DISPATCH-DUP-OS m68k 2026-12-31 or when `exec.c` Os with the
        // copies on is no larger than off (not at -Os: QB 68020
        // `exec.c` +2,604 B, 68000 +2,880 B, nothing else moves; the
        // pin copies at any size, gcc's `duplicate_computed_gotos` is
        // off at -Os)
        llrm_spike_mf::taildup::tail_duplicate_computed_jumps(
            &mut function,
            llrm_spike_mf::taildup::POST_ALLOCATION_COMPUTED_JUMP_SIZE,
            &|inst| inst.kind == crate::mfunc::Kind::Op("JMP32j"),
        );
        if options.tail_duplicate {
            touched.tail_dup =
                llrm_spike_mf::taildup::tail_duplicate::<_, crate::regalloc::M68kRegisters>(&mut function, 2);
        }
        if options.return_dup {
            touched.return_dup = llrm_spike_mf::taildup::duplicate_returns(&mut function, 2);
        }
    }
    crate::regalloc::place_blocks(&mut function, &edge_odds(module, name)?, wants_size, options.loop_top_by_jumps);
    if options.short {
        let returns_value = module
            .global(id)
            .function()
            .is_none_or(
                |one| matches!(
                    module.context.types.get(one.ty),
                    llrm_mir::types::Type::Function { returns, .. } if !module.context.types.is_void(*returns)
                ),
            );
        crate::doloop::doloops(&mut function, &assignment, cpu, returns_value);
    }
    drop(sp);
    let sp = llrm_support::debug::span("m68k expand");
    let mut out = vec![Item::Label(name.to_owned())];
    // The line the function is declared at starts its rows (the prologue is
    // from no instruction).
    if let Some(line) = module.subprogram_line(module.global(id).function().ok_or("not a function")?) {
        out.push(Item::Loc(crate::expand::Row {
            place: llrm_codegen::model::lir::SrcLoc::line(line),
            block_top: false,
            prologue_end: false,
            epilogue_begin: false,
        }));
    }
    let price = crate::timing::Price::of(wants_size);
    let unmetered = |function: &crate::mfunc::MFunction| {
        finish_with(
            function,
            &assignment,
            number,
            &slots,
            cpu,
            options.push_frame,
            options.short,
            options.push_arguments.then_some(price),
        )
    };
    let expand = |function: &crate::mfunc::MFunction| {
        counted(|runs| runs.expansions += 1);
        unmetered(function)
    };
    if options.short && options.pc_calls {
        crate::pccall::local_calls(&mut function, |callee| is_local_callee(module, callee));
    }
    let mut priced = None;
    if options.short && options.call_targets {
        let reads = (number, cpu, wants_size, options.push_frame, options.push_arguments, options.short);
        let same = |one: &Search| {
            one.reads == reads && one.assignment == assignment.0 && one.slots == slots && one.function == function
        };
        let (chosen, expansion) = match remembered_search(name, same) {
            Some(found) => {
                debug_assert!(
                    crate::calltarget::choose(&function, &assignment, cpu, price, unmetered)? == found,
                    "the search answered differently the second time"
                );
                found
            }
            None => {
                counted(|runs| runs.searches += 1);
                let found = crate::calltarget::choose(&function, &assignment, cpu, price, expand)?;
                remember_search(
                    name,
                    Search {
                        function: function.clone(),
                        assignment: assignment.0.clone(),
                        slots: slots.clone(),
                        reads,
                        found: found.clone(),
                    },
                );
                found
            }
        };
        crate::calltarget::through_registers(&mut function, &chosen)?;
        // the search expanded the function as it now stands to price it
        priced = expansion;
    }
    let word_tables = word_table_labels(&function, number);
    let lines = match priced {
        Some(lines) => {
            debug_assert!(unmetered(&function)? == lines, "the priced expansion is not the function's");
            lines
        }
        None => expand(&function)?,
    };
    let folded = {
        let fresh = lines
            .iter()
            .filter_map(|line| if let Line::Label(at) = line { Some(*at + 1) } else { None })
            .max()
            .unwrap_or(0)
            .max(function.blocks.len());
        let tables = table_target_blocks(&function);
        let address_taken = function
            .address_symbols
            .iter()
            .filter_map(|(id, _)| function.blocks.iter().position(|block| block.id == *id))
            .collect();
        crate::latefold::merge_tails(lines.clone(), number, fresh, tables, address_taken, wants_size)
    };
    let head = out;
    let emit = |lines: Vec<Line>| -> Result<Vec<Item>, String> {
        let mut out = head.clone();
        for line in lines {
            let at_label = if let Line::Label(at) = &line { Some(*at) } else { None };
            let table = match &line {
                Line::Inst(inst) if inst.opcode == crate::dagisel::wordjump::NAME => match inst.operands.first() {
                    Some(mc::Operand::Symbol(table, _)) => Some(table.clone()),
                    _ => None,
                },
                _ => None,
            };
            // DEVIATE M68K-FAR-TAIL: the pin's `TAILJMPq` is always `bra`,
            // whose PC16 reaches 32 KiB. Where the model has
            // absolute data (`-mcmodel=medium|large`) a tail call
            // to another function goes through `%a0`, the pin's
            // `TAILJMPj` form. +4 B per external tail call. Owner:
            // m68k (w11). Review: 2026-12-15, or when the pin picks a
            // reaching tail-call form, whichever is first.
            let line = match line {
                Line::Inst(inst)
                    if options.code_model.absolute_data()
                        && inst.opcode == "BRA16"
                        && matches!(
                            &inst.operands[..],
                            [mc::Operand::Symbol(target, 0)] if target != name
                        ) =>
                {
                    let target = inst.operands[0].clone();
                    out.push(Item::Inst(mc::Inst {
                        opcode: "LEA32b",
                        operands: vec![mc::Operand::Reg(crate::reg::A0), target],
                    }));
                    Line::Inst(mc::Inst { opcode: "JMP32j", operands: vec![mc::Operand::Reg(crate::reg::A0)] })
                }
                other => other,
            };
            out.push(match line {
                Line::Label(at) => Item::Label(format!(".LBB{number}_{at}")),
                Line::Inst(inst) => Item::Inst(inst),
                Line::Loc(place) => Item::Loc(place),
            });
            // `AsmPrinter::GetBlockAddressSymbol`: a block whose address is
            // taken is also named by its symbol
            if let Some(at) = at_label.filter(|at| *at < function.blocks.len()) {
                let id = function.blocks[at].id;
                let names = function.address_symbols.iter().filter(|(block, _)| *block == id);
                out.extend(names.map(|(_, name)| Item::Label(name.clone())));
            }
            // the table starts where the `jmp` through it ends
            if let Some(table) = table {
                let labels = word_tables.get(&table).ok_or("a word jump of no table")?.clone();
                out.push(Item::Label(table));
                out.push(Item::WordTable(labels));
            }
        }
        out.extend(jump_tables(&function, number));
        Ok(out)
    };
    // the late fold stays where the level's price says it pays; at size a
    // shared tail is bytes saved
    let out = if wants_size || folded == lines {
        emit(folded)?
    } else {
        crate::trial::cheaper(emit(folded)?, emit(lines)?, cpu, price)
    };
    drop(sp);
    prefixes.had_slots.set(prefixes.had_slots.get() || !slots.is_empty());
    Ok((out, touched))
}

/// The block labels of each word-offset jump table, by the table's symbol.
fn word_table_labels(
    function: &crate::mfunc::MFunction,
    number: usize,
) -> llrm_support::hash::HashMap<String, Vec<String>> {
    function
        .blocks
        .iter()
        .flat_map(|block| &block.insts)
        .filter(|inst| inst.kind == crate::mfunc::Kind::Op(crate::dagisel::wordjump::NAME))
        .filter_map(|inst| {
            let Some(crate::mfunc::Operand::Symbol(table, _)) = inst.operands.first() else { return None };
            let labels = inst
                .operands
                .iter()
                .filter_map(|operand| match operand {
                    crate::mfunc::Operand::Block(id) => function.blocks.iter().position(|block| block.id == *id),
                    _ => None,
                })
                .map(|at| format!(".LBB{number}_{at}"))
                .collect();
            Some((table.clone(), labels))
        })
        .collect()
}

/// The blocks a table jump of the function may go to.
fn table_target_blocks(function: &crate::mfunc::MFunction) -> Vec<usize> {
    let mut out: Vec<usize> = function
        .blocks
        .iter()
        .flat_map(|block| &block.insts)
        .filter(|inst| {
            inst.kind == crate::mfunc::Kind::Op("JMP32j")
                || inst.kind == crate::mfunc::Kind::Op(crate::dagisel::wordjump::NAME)
        })
        .flat_map(|inst| &inst.operands)
        .filter_map(|operand| match operand {
            crate::mfunc::Operand::Block(id) => function.blocks.iter().position(|block| block.id == *id),
            _ => None,
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// Each jump table the function dispatches through: its label, then the
/// address of each block it goes to (`EK_BlockAddress`).
///
/// DEVIATE: the table follows the function in the code section; the pin puts
/// it in `.rodata`. The bytes are the same and the object writers place one
/// section. Exit: the data sections of the object writers take code labels.
fn jump_tables(
    function: &crate::mfunc::MFunction,
    number: usize,
) -> Vec<Item> {
    let mut out = Vec::new();
    let mut seen = llrm_support::hash::HashSet::default();
    for inst in function.blocks.iter().flat_map(|block| &block.insts) {
        if inst.kind != crate::mfunc::Kind::Op("JMP32j") {
            continue;
        }
        let Some(crate::mfunc::Operand::Symbol(table, _)) =
            inst.operands.iter().find(|operand| matches!(operand, crate::mfunc::Operand::Symbol(..)))
        else {
            continue;
        };
        if !seen.insert(table.clone()) {
            continue;
        }
        let labels = inst
            .operands
            .iter()
            .filter_map(|operand| match operand {
                crate::mfunc::Operand::Block(id) => function.blocks.iter().position(|block| block.id == *id),
                _ => None,
            })
            .map(|at| format!(".LBB{number}_{at}"))
            .collect();
        out.push(Item::Label(table.clone()));
        out.push(Item::Table(labels));
    }
    out
}

/// Whether `callee` is a function `module` defines that no other definition
/// replaces at link time: a weak or linkonce one can be.
fn is_local_callee(
    module: &Module,
    callee: &str,
) -> bool {
    module
        .named(callee)
        .is_some_and(
            |id| {
                let global = module.global(id);
                global.function().is_some_and(|one| !one.is_declaration())
                    && !matches!(
                        llrm_mir::image::Export::of(global.linkage),
                        llrm_mir::image::Export::Weak
                    )
            },
        )
}

/// The IR's branch probabilities by `(from, to)` block number
/// (`BranchProbabilityInfo`) and where `to` is among `from`'s successors, for
/// block placement.
fn edge_odds(
    module: &Module,
    name: &str,
) -> Result<llrm_spike_mf::placement::Odds, String> {
    let id = module.named(name).ok_or_else(|| format!("no function @{name}"))?;
    let function = module.global(id).function().ok_or_else(|| format!("@{name} is a declaration"))?;
    let text = module.datalayout.as_deref().ok_or("a module with no datalayout")?;
    let layout = llrm_mir::datalayout::DataLayout::parse(text)?;
    let bpi = llrm_analysis::bpi::BranchProbabilityInfo::of(
        llrm_analysis::bpi::Module {
            context: &module.context,
            declarations: &module.globals,
            metadata: &module.metadata,
            layout: &layout,
        },
        function,
    );
    let mut odds = llrm_spike_mf::placement::Odds::default();
    for &block in function.layout() {
        for (index, to) in llrm_mir::loopinfo::children(function, block).enumerate() {
            let probability = bpi.get_edge_probability(function, block, index);
            let entry =
                odds.entry((block.0, to.0)).or_insert((llrm_mir::blockfrequency::BranchProbability::get_zero(), index));
            entry.0 = entry.0 + probability;
        }
    }
    Ok(odds)
}

/// The function as `llc` prints it, less the directives: the label, then each
/// instruction after a tab, and a block's label where a branch names it.
pub fn text(
    module: &Module,
    name: &str,
    cpu: Cpu,
) -> Result<String, String> {
    text_with(module, name, cpu, Options::default())
}

/// [`text`] with `options`.
pub fn text_with(
    module: &Module,
    name: &str,
    cpu: Cpu,
    options: Options,
) -> Result<String, String> {
    printed(items_with(module, name, cpu, options)?, options.debug)
}

/// `items` as assembly text, the `.loc` rows only with `debug`.
pub fn printed(
    items: Vec<Item>,
    debug: bool,
) -> Result<String, String> {
    let mut out = String::new();
    let mut previous = None;
    let mut table: Option<String> = None;
    for item in items {
        match item {
            Item::Label(label) => {
                out.push_str(&format!("{label}:\n"));
                table = Some(label);
            }
            Item::Inst(inst) => out.push_str(&format!("\t{}\n", mc::print(&inst)?)),
            Item::Bytes(bytes) => out.push_str(&format!("\t.byte\t{}\n", bytes.len())),
            Item::Table(labels) => labels.iter().for_each(|label| out.push_str(&format!("\t.long\t{label}\n"))),
            Item::WordTable(labels) => {
                let table = table.as_deref().ok_or("a word table with no label")?;
                labels.iter().for_each(|label| out.push_str(&format!("\t.word\t{label}-{table}\n")))
            }
            Item::Loc(row) if debug => {
                // A row on the line the one before it was on does not start a
                // statement.
                let flags = format!(
                    "{}{}{}",
                    if row.prologue_end { " prologue_end" } else { "" },
                    if row.epilogue_begin { " epilogue_begin" } else { "" },
                    if row.place.line == 0 || (previous == Some(row.place.line) && !row.block_top) {
                        " is_stmt 0"
                    } else {
                        ""
                    },
                );
                previous = (row.place.line != 0).then_some(row.place.line);
                out.push_str(&format!("\t.loc\t0 {} {}{flags}\n", row.place.line, row.place.column));
            }
            Item::Loc(_) => {}
        }
    }
    Ok(out)
}

thread_local! {
    static MID_ENDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times this thread has run the mid-end over a module, for a test
/// that a driver runs it once per module and not once per function.
pub fn mid_end_runs() -> usize {
    MID_ENDS.with(std::cell::Cell::get)
}

/// `module` through the IR pass `llc` runs before selection that matters here,
/// loop strength reduction, priced by [`M68k`]. (`llc` runs no `opt` pipeline;
/// the bench's reference does not either.)
pub fn mid_end(module: &Module) -> Result<Module, String> {
    mid_end_for(module, Cpu::default())
}

/// [`mid_end`] for `cpu`.
pub fn mid_end_for(
    module: &Module,
    cpu: Cpu,
) -> Result<Module, String> {
    mid_end_described_by(module, &M68k::for_cpu(cpu), Some(Rc::new(M68kMachine { cpu })))
}

/// Where a multiply the range proves 16 bits wide is done as `mulu.w`
/// (`narrowrange::multiplies_narrowed`, DEVIATE NRW-2).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NarrowMultiplies {
    Off,
    /// Not in a size build: the extensions are bytes, and a 68020 multiplies
    /// 32 bits in one instruction.
    Speed,
    /// Every build: no 32-bit multiply (68000, 68010) makes the multiply a
    /// call, 16 B at the site beside `mulu.w`'s 2 B, and the routine's 54 B
    /// for a program that calls it nowhere else.
    Always,
}

impl NarrowMultiplies {
    /// The policy for `cpu` at a level that is `speed` (-O2 and up) or not.
    pub fn of(
        cpu: Cpu,
        optimizing: bool,
        speed: bool,
    ) -> Self {
        match (optimizing, matches!(cpu, Cpu::M68000 | Cpu::M68010), speed) {
            (false, ..) => Self::Off,
            (true, true, _) => Self::Always,
            (true, false, true) => Self::Speed,
            (true, false, false) => Self::Off,
        }
    }
}

/// [`mid_end_for`], narrowing multiplies as `narrow_multiplies` says.
pub fn mid_end_for_narrowing(
    module: &Module,
    cpu: Cpu,
    narrow_multiplies: NarrowMultiplies,
    narrow_divides: bool,
    prepared: bool,
) -> Result<Module, String> {
    mid_end_narrowing(
        module,
        &M68k::for_cpu(cpu),
        Some(Rc::new(M68kMachine { cpu })),
        narrow_multiplies,
        narrow_divides,
        prepared,
    )
}

/// [`mid_end`] with another target description: what a test compares the
/// m68k one with.
pub fn mid_end_described_by(
    module: &Module,
    tti: &dyn llrm_mir::tti::Tti,
    machine: Option<Rc<dyn llrm_mir::target::Machine>>,
) -> Result<Module, String> {
    mid_end_narrowing(module, tti, machine, NarrowMultiplies::Off, false, true)
}

/// [`mid_end_described_by`], narrowing the multiplies the range proves narrow
/// (`narrow_multiplies`) and, at speed (`narrow_divides`), the divides.
/// `prepared`: the build optimizes, so `CodeGenPrepare` runs after the LSR.
pub fn mid_end_narrowing(
    module: &Module,
    tti: &dyn llrm_mir::tti::Tti,
    machine: Option<Rc<dyn llrm_mir::target::Machine>>,
    narrow_multiplies: NarrowMultiplies,
    narrow_divides: bool,
    prepared: bool,
) -> Result<Module, String> {
    MID_ENDS.with(|runs| runs.set(runs.get() + 1));
    use llrm_mir::datalayout::DataLayout;
    use llrm_mir::passes::{Declared, Outer};
    let mut module = module.clone();
    let layout = match module.datalayout.as_deref() {
        Some(text) => DataLayout::parse(text)?,
        None => DataLayout::default(),
    };
    let names: Vec<String> = module
        .functions()
        .filter(|(_, _, function)| !function.is_declaration())
        .filter_map(|(_, global, _)| global.name.as_deref().map(str::to_owned))
        .collect();
    let outer = Outer::of(&module, machine);
    let mut declared = Declared::of(&module);
    for name in names {
        let (context, function) = module.function_mut(&name).ok_or("a function that vanished")?;
        if llrm_transforms::exitne::enabled() && tti.prefers_exit_ne() {
            llrm_transforms::exitne::strengthened(context, &layout, function, &outer);
        }
        llrm_transforms::lsr_pass::reduced_with(context, &layout, function, &mut declared, &outer, tti, false);
        // The pin's `CodeGenPrepare` runs after `LoopStrengthReduce`
        // (TargetPassConfig.cpp#L874, #L1113): the latch block LSR's
        // loop-simplify makes again is merged away before isel.
        if prepared {
            let mut analyses = llrm_mir::passes::Analyses::new(Rc::new(outer.clone()));
            llrm_transforms::emptyblocks::eliminated(context, &layout, &mut analyses, function);
        }
        // after it: it folds `zext (trunc iv)` back into the counter
        let for_size = has(&function.attrs, "optsize") || has(&function.attrs, "minsize");
        let wanted = match narrow_multiplies {
            NarrowMultiplies::Off => false,
            NarrowMultiplies::Speed => !for_size,
            NarrowMultiplies::Always => true,
        };
        if let (true, Some(limit)) = (wanted, tti.range_narrowing_width()) {
            llrm_transforms::narrowrange::multiplies_narrowed(context, &layout, function, &outer, limit);
        }
        // at speed only: at -Os the libcall's pushes are fewer bytes than the
        // extensions (narrowrange.rs)
        if let (true, false, Some(limit)) = (narrow_divides, for_size, tti.range_narrowing_width()) {
            llrm_transforms::narrowrange::divides_narrowed(context, &layout, function, &outer, limit);
        }
        // the ids the pass handed out for declarations name nothing until they
        // are placed
        declared.place(&mut module)?;
    }
    Ok(module)
}
