//! A function from IR to scheduled machine nodes: the shared builder, then
//! [`super::pipeline`]'s stages, block by block.
//!
//! DEVIATE: no live-in registers: the C convention passes everything on the
//! stack, so the slice (arithmetic, branches, calls) needs none. Exit: M4.

use std::sync::LazyLock;

use llrm_codegen::backend::isel;
use llrm_codegen::backend::selectiondag::SelectionDAG;
use llrm_codegen::backend::selectiondag::builder::{BuilderTarget, TargetNodes, build_block};
use llrm_codegen::backend::selectiondag::function_lowering::FunctionLoweringInfo;
use llrm_codegen::backend::selectiondag::live_out;
use llrm_codegen::backend::selectiondag::mvt::EVT;
use llrm_codegen::backend::selectiondag::schedule::Unit;
use llrm_codegen::backend::selectiondag::{BooleanContents, DagConfig};
use llrm_mir::datalayout::DataLayout;
use llrm_mir::module::{BlockId, Module, ValueDef};

use super::call::M68kCalling;
use super::hooks::Cpu;
use super::lowering::m68kisd;
use super::pipeline::{Temporaries, select_block_with};
use crate::target::M68k;

static CALLING: LazyLock<M68kCalling> = LazyLock::new(M68kCalling::default);
static CALLING_FP: LazyLock<M68kCalling> = LazyLock::new(|| M68kCalling::with_fp_results(true));

/// The DAG builder lowers the module's `switch` instructions (clusters, bit
/// tests and jump tables, `SwitchLoweringUtils`), as the pin's does with no
/// `LowerSwitch` pass in the codegen pipeline. The mid-end's switch lowering
/// is off wherever this is on.
pub const SWITCHES_IN_DAG: bool = true;

/// The pin's M68k sets no `MaxStoresPer*`: `TargetLoweringBase` gives 8 stores
/// to a constant memset, memcpy and memmove, 4 for size; the shared table is
/// x86's (memset 16 and 8).
pub fn tuning() -> llrm_mir::target::Tuning {
    llrm_mir::target::Tuning {
        max_stores_per_memset: 8,
        max_stores_per_memset_opt_size: 4,
        // DEVIATE INLINE-O1 (owner m68k, exit 2027-01-14): half the pin's 225
        // at -O1, as m64's 112. QB 68020 -O1 bytes against gcc: +23,414 at
        // 225, -978 at 112; 68000: +25,384 -> +1,298; no module newly over.
        // 68020 bench clocks +0.005% on the one program that moves. QB clocks
        // are not measurable on m68k: the clock side is that thin set.
        // -O2, -O3 and -Os are under gcc already and keep the pin's bars.
        // Renewed 2026-12-15 on the QB figures above (68020 O1 +23,414 -> -978
        // B); re-measure by 2027-01-07, owner m68k.
        inline_threshold_o1: Some(112),
        // QB, 68020: no function over it at -Os, one at -O1 (`voice`)
        trial_insts_max: Some(5000),
        // TRIAL-CAP (`Tuning::trial_insts_max`; user ruling 2026-11-26): the
        // -Os trials build the function again once each;
        // m32 and arm64 cap at 2,000. 113 modules: exec.c +150 B and
        // suggest.c +94 B, nothing else moves; at -O1 the same cap grows
        // exec.c by 30 %.
        trial_insts_max_at_size: Some(2000),
        ..llrm_mir::target::Tuning::PIN
    }
}

/// The builder's view of m68k: 32-bit pointers, `i8` to `i32` in registers,
/// and the `CALL`/`RET` nodes of the pin.
/// `fp_results`: a float result is in `%fp0` ([`super::fpret`]).
pub fn builder_target(fp_results: bool) -> BuilderTarget {
    BuilderTarget {
        // `setBooleanContents(ZeroOrNegativeOneBooleanContent)`: `Scc` sets
        // 0xFF
        dag: DagConfig {
            boolean_contents: BooleanContents::ZeroOrNegativeOne,
            big_endian: true,
            fixed_args_in_every_block: true,
            ..BuilderTarget::for_pointer_bits(32).dag
        },
        shift_amount: EVT::I32,
        jump_tables: SWITCHES_IN_DAG,
        string_instructions: false,
        // no FPU at any CPU: a float travels as the integer of its width
        soft_float: true,
        // past the inline limit a copy or a fill is a call (the
        // pin: `memcpy`, `memmove`, `memset`)
        libcalls: Some(vec![
            ("memcpy".to_owned(), 0, "memcpy".to_owned()),
            ("memmove".to_owned(), 0, "memmove".to_owned()),
            ("memset".to_owned(), 0, "memset".to_owned()),
        ]),
        target_nodes: Some(TargetNodes {
            call: m68kisd::CALL,
            ret: m68kisd::RET,
            stack_pointer: "sp",
            big_endian: true,
            calling: Some(if fp_results { &*CALLING_FP } else { &*CALLING }),
        }),
        // the ABI packs stack arguments at 4 (gcc callers do); DEVIATE VA-ALIGN
        // in `BuilderTarget`
        va_arg_align_cap: Some(super::lowering::VA_SLOT),
        // `Machine::max_alloca_align`: the frame realigns the stack pointer
        max_alloca_align: None,
        // `atomic_load_N` and `atomic_store_N` are `move`s
        // (M68kInstrAtomics.td)
        native_atomics: true,
        // `LowerATOMICFENCE`: every fence is an empty asm barrier.
        fence_instruction: None,
        ..BuilderTarget::for_pointer_bits(32)
    }
    .with_tuning(tuning())
    // the builder's hooks; without it each one is the pin's default
    .with_tti(Some(std::rc::Rc::new(crate::machine::M68k::default())))
}

/// A phi input this block exports: `incoming` is the register its value was
/// copied to (`PHINodesToUpdate`), `result` the phi's own register.
#[derive(Clone, Copy, Debug)]
pub struct PhiUpdate {
    pub phi_block: BlockId,
    pub result: u32,
    pub incoming: u32,
    /// The phi's width in bits, for a register no node of the block names.
    pub bits: u32,
}

/// One block, selected and scheduled.
pub struct Selected {
    pub block: BlockId,
    /// The IR block this was selected for: `block` itself, or the block a
    /// lowering made out of it (`&&` chains, `switch`).
    pub parent: BlockId,
    pub dag: SelectionDAG,
    pub units: Vec<Unit>,
    pub phis: Vec<PhiUpdate>,
    /// On the entry block: the argument registers and the builder registers
    /// they are copied to (`EmitLiveInCopies`).
    pub live_ins: Vec<(llrm_lir::registers::RegId, u32)>,
    /// On the entry block: the function's static allocas, `(frame index, size,
    /// alignment)`.
    pub locals: Vec<(i32, i64, i64)>,
    /// IR `unreachable` ends the block. The pin emits nothing for it (the
    /// machine CFG comes from the IR); here a block with no terminator falls
    /// into the next one, so emission states the end.
    pub ends_unreachable: bool,
    /// The blocks each of the function's jump tables goes to, by table number
    /// (`MachineJumpTableInfo`; the same on every block).
    pub tables: Vec<Vec<u32>>,
    /// The blocks an `indirectbr` that ends this block may go to.
    pub indirect: Vec<u32>,
    /// The symbol of each block whose address is taken, defined at its label
    /// (`AsmPrinter::GetBlockAddressSymbol`; the same on every block).
    pub address_symbols: Vec<(u32, String)>,
}

/// Function `name` of `module`, block by block in layout order.
pub fn select_function(
    module: &Module,
    name: &str,
    cpu: Cpu,
) -> Result<Vec<Selected>, String> {
    select_function_with(
        module,
        name,
        cpu,
        false,
        false,
        false,
        false,
        false,
        true,
        Default::default(),
        &Default::default(),
        &[],
    )
}

/// [`select_function`], with `source_order`: the pin's source-order scheduler
/// in place of the ILP list scheduler, and `indexed`: `(An)+` and `-(An)`
/// accesses, `short`: `addq` and `subq`, and `absolute_data`: a global's
/// address is an absolute one, not PC-relative ([`crate::compile::CodeModel`]).
pub fn select_function_with(
    module: &Module,
    name: &str,
    cpu: Cpu,
    source_order: bool,
    indexed: bool,
    short: bool,
    absolute_data: bool,
    size: bool,
    carry_chain: bool,
    price: crate::timing::Price,
    mul: &super::mulprice::Chain,
    libcalls: &[crate::libcalls::Kind],
) -> Result<Vec<Selected>, String> {
    let id = module.named(name).ok_or_else(|| format!("no function @{name}"))?;
    let function = module
        .global(id)
        .function()
        .filter(|one| !one.is_declaration())
        .ok_or_else(|| format!("@{name} has no body"))?;
    let text = module.datalayout.as_deref().ok_or("a module with no datalayout")?;
    let layout = DataLayout::parse(text)?;
    let arch = M68k;
    let convention = isel::convention(module, &layout, id, &arch).map_err(|why| why.0)?;
    // DEVIATE M68K-DIVSIZE: from the 68020 a divide by a constant stays one
    // `divu.l` in a size build (4-6 B) where the pin's default (`isIntDivCheap`
    // false) makes the multiply-high sequence (10-14 B, `mulu.l` and shifts);
    // X86 and AArch64 return the size flag here too. Owner m68k. Exit: none.
    // DEVIATE M68K-DIVSIZE-NARROW: below the 68020 the byte and word divides
    // are still one `divs.w`/`divu.w` (4 B) in a size build, where the wide
    // one is `__divsi3`. Owner m68k. Exit: none.
    let fp_results = super::fpret::has_fpu(&function.attrs);
    let mut target = builder_target(fp_results)
        .with_int_div_cheap(size && cpu.at_least(Cpu::M68020))
        .with_int_div_cheap_narrow(if size { 16 } else { 0 });
    // The pin's O1 has no correlated-propagation to narrow a divide of values
    // that fit 16 bits (`narrowSDivOrSRem`, `narrowUDivOrURem`): below the
    // 68020 that is `__divsi3`, where one `divs.w` is 158 clk. DEVIATE
    // M68K-NARROW-DIV (same as the 6502's): owner m68k. Exit: none.
    if !cpu.at_least(Cpu::M68020) {
        target = target.with_narrow_divrem(EVT::I16, false);
    }
    target.ordered_copies = indexed;
    // DEVIATE M68K-JT-PRICE (`super::switchprice`): the table's limits are the
    // level's price of a table against the compare chain, not the pin's 4
    // entries and 10% (40% at -Os)
    let limits = super::switchprice::limits(cpu, price);
    target.min_jump_table_entries = limits.min_entries;
    target.min_jump_table_density = Some(limits.min_density);
    let mut info = FunctionLoweringInfo::new(function);
    llrm_codegen::backend::selectiondag::builder::raise_copy_destinations(
        module,
        function,
        &layout,
        &target,
        &arch,
        &convention,
        &mut info,
    );
    // `FunctionLoweringInfo`: a static alloca is a frame object of the type's
    // size (times a constant count) on the larger of the alignment asked for
    // and the type's preferred one
    let types = &module.context.types;
    let mut sizes = Vec::new();
    for (value, _) in info.static_allocas.iter() {
        let ValueDef::Instruction(def) = function.value(value).def else {
            return Err("an alloca that is no instruction".to_owned());
        };
        let instruction = function.instruction(def);
        let llrm_mir::opcode::Opcode::Alloca { allocated, align: wanted, .. } = instruction.opcode else {
            return Err("an alloca that is not an alloca".to_owned());
        };
        let count = match instruction.operands.first() {
            None => 1,
            Some(llrm_mir::module::Operand::Constant(id)) => match module.context.get(*id).kind {
                llrm_mir::context::ConstantKind::Int(count) => i64::try_from(count).map_err(|_| "an alloca count")?,
                _ => return Err("an alloca whose count is not a number".to_owned()),
            },
            Some(_) => return Err("an alloca with a count that is not a constant".to_owned()),
        };
        let size = i64::try_from(layout.alloc_size(types, allocated)).map_err(|_| "an alloca too large")? * count;
        let align = layout.pref_align(types, allocated).max(wanted.map_or(1, u64::from));
        let align = i64::try_from(info.alloca_align(value, align)).unwrap_or(1);
        sizes.push((value, size, align));
    }
    sizes.sort_by_key(|(value, _, _)| info.static_allocas[value]);
    // DEVIATE SC1: StackColoring over the IR's lifetime markers
    // (`llrm_codegen::backend::stackcoloring`), the surviving objects in
    // the pin's order: a group sits where its largest member did
    let coloring = llrm_codegen::backend::stackcoloring::color_frame(module, function, &sizes);
    let count = coloring.objects.len() as i32;
    info.share_allocas(
        sizes.iter().zip(&coloring.colors).map(|((value, _, _), &group)| (*value, group)),
        count,
        coloring.first_uses,
    );
    let objects = coloring.objects;
    let mut temporaries = Temporaries::new(info.static_allocas.iter().map(|(_, &index)| index + 1).max().unwrap_or(0));
    let mut selected = Vec::new();
    let mut updates = Vec::new();
    // DEVIATE M68K-MUL-COLD reads a block's frequency, only a speed build
    // prices clocks
    let frequencies = (price == crate::timing::Price::Rate).then(|| {
        let bpi = info
            .bpi
            .get_or_insert_with(
                || llrm_analysis::bpi::BranchProbabilityInfo::of(
                    llrm_analysis::bpi::Module {
                        context: &module.context,
                        declarations: &module.globals,
                        metadata: &module.metadata,
                        layout: &layout,
                    },
                    function,
                ),
            );
        llrm_analysis::blockfreq::BlockFrequencies::of_bpi(function, bpi)
    });
    let mut visited = llrm_support::hash::HashSet::default();
    for &block in function.layout() {
        // `SelectAllBasicBlocks`: a phi knows what its incoming values do once
        // all its predecessors are selected.
        let ready = function.predecessors(block).iter().all(|pred| visited.contains(pred));
        let phis: Vec<_> = function
            .iter_block(block)
            .take_while(|&inst| function.instruction(inst).opcode == llrm_mir::opcode::Opcode::Phi)
            .collect();
        for phi in phis {
            if ready {
                let bits = |bits: u32| {
                    (bits != 0 && bits <= 32).then(|| {
                        if bits <= 8 {
                            8
                        } else if bits <= 16 {
                            16
                        } else {
                            32
                        }
                    })
                };
                live_out::compute_phi_live_out_reg_info(module, function, phi, &bits, &mut info);
            } else if let Some(reg) = function.instruction(phi).result.and_then(|r| info.value_regs.get(&r)) {
                info.live_out.remove(reg);
            }
        }
        visited.insert(block);
        let mut built = build_block(module, function, &layout, &target, &arch, &convention, &mut info, block)
            .map_err(|why| why.0.to_owned())?;
        if let Some(frequencies) = &frequencies {
            built.dag.set_divide_frequency(frequencies.relative_to_entry(block));
        }
        // the blocks a `switch` lowering made (`CreateMachineBasicBlock`)
        // follow the block that made them, as x86's driver lays them
        // out
        let extras = std::mem::take(&mut built.extra);
        temporaries.resume_at(info.next_stack_object());
        let units = select_block_with(
            &mut built.dag,
            cpu,
            source_order,
            indexed,
            short,
            absolute_data,
            carry_chain,
            price,
            mul.clone(),
            libcalls,
            fp_results,
            &mut temporaries,
            Some(&mut info),
        )
        .map_err(|why| format!("{why:?}"))?;
        adopt_temporaries(&mut temporaries, &mut info);
        updates.push(built.phi_updates);
        let ends_unreachable = function
            .terminator(block)
            .is_some_and(|last| function.instruction(last).opcode == llrm_mir::opcode::Opcode::Unreachable);
        selected.push(Selected {
            block,
            parent: block,
            dag: built.dag,
            units,
            phis: Vec::new(),
            live_ins: std::mem::take(&mut built.live_ins),
            locals: Vec::new(),
            ends_unreachable,
            tables: Vec::new(),
            indirect: info
                .indirect_targets
                .iter()
                .filter(|(from, _)| *from == block)
                .flat_map(|(_, targets)| targets.iter().map(|target| target.0))
                .collect(),
            address_symbols: Vec::new(),
        });
        for (id, mut extra) in extras {
            temporaries.resume_at(info.next_stack_object());
            let units = select_block_with(
                &mut extra.dag,
                cpu,
                source_order,
                indexed,
                short,
                absolute_data,
                carry_chain,
                price,
                mul.clone(),
                libcalls,
                fp_results,
                &mut temporaries,
                Some(&mut info),
            )
            .map_err(|why| format!("{why:?}"))?;
            adopt_temporaries(&mut temporaries, &mut info);
            updates.push(extra.phi_updates);
            selected.push(Selected {
                block: id,
                parent: block,
                dag: extra.dag,
                units,
                phis: Vec::new(),
                live_ins: Vec::new(),
                locals: Vec::new(),
                ends_unreachable: false,
                tables: Vec::new(),
                indirect: Vec::new(),
                address_symbols: Vec::new(),
            });
        }
    }
    let mut locals: Vec<(i32, i64, i64)> =
        objects.into_iter().enumerate().map(|(at, (size, align))| (at as i32, size, align)).collect();
    // the builder's objects (a demoted call result's slot) and the legalizer's
    // temporaries, numbered after the allocas in the order they were made
    let first = locals.len() as i32;
    locals.extend(
        info.objects
            .iter()
            .enumerate()
            .map(|(at, &(size, align))| (first + at as i32, i64::from(size), i64::from(align))),
    );
    locals.sort();
    if let Some(entry) = selected.first_mut() {
        entry.locals = locals;
    }
    let mut address_symbols: Vec<(u32, String)> = function
        .address_taken_blocks()
        .map(|block| (block.0, llrm_codegen::backend::blockaddress::symbol(id, block)))
        .collect();
    address_symbols.sort();
    address_symbols.dedup();
    for one in &mut selected {
        one.tables.clone_from(&info.jump_tables);
        one.address_symbols.clone_from(&address_symbols);
    }
    for (one, pending) in selected.iter_mut().zip(updates) {
        for (at, &(phi, incoming)) in pending.iter().enumerate() {
            let ValueDef::Instruction(def) = function.value(phi).def else {
                return Err("a phi that is not an instruction".to_owned());
            };
            let phi_block = function.parent(def).ok_or("a phi outside a block")?;
            let result = *info.value_regs.get(&phi).ok_or("a phi with no register")?;
            // a phi of two registers (an `i64`) has an entry for each part, in
            // order: the k-th is the phi's k-th register
            let part = pending[..at].iter().filter(|(one, _)| *one == phi).count();
            let result = if part == 0 { result } else { info.part_regs(result, part + 1)[part] };
            let bits = module.context.types.int_bits(function.value(phi).ty).unwrap_or(32);
            one.phis.push(PhiUpdate { phi_block, result, incoming, bits });
        }
    }
    Ok(selected)
}

/// The temporaries a block's selection made, recorded as the function's frame
/// objects after the ones the builder made: one numbering, so a later block's
/// builder never takes an index an earlier block's temporary has.
fn adopt_temporaries(
    temporaries: &mut Temporaries,
    info: &mut FunctionLoweringInfo,
) {
    for (index, size, align) in std::mem::take(&mut temporaries.made) {
        let made = info.new_stack_object(size as u32, align as u32);
        debug_assert_eq!(made, index, "a temporary numbered where the function's objects are");
    }
}
