//! A selected function to ca65: each scheduled node becomes `MInst`s for
//! [`emit::expand`].
//!
//! # How it works
//! Every value gets a memory cell: `v_<fn>_<n>` for a byte, `w_<fn>_<n>` for a
//! word, defined in the BSS. A `CopyFromReg` copies a register into its cell, a
//! `CopyToReg` copies a cell into the register, a machine node reads and writes
//! cells, `EXTRACT_SUBREG` names a half of a word cell and `REG_SEQUENCE`
//! copies two bytes into one. The carry and the flags stay in the hardware
//! (`c`, `p`): the scheduler keeps them adjacent to their user.
//!
//! DEVIATE: no register allocator; every value is spilled. Reason: the spike
//! checks selection and emission, not allocation. Exit: the shared allocator
//! takes the 6502 (post-parity).

use std::fmt::Write;

use llrm_codegen::backend::frameobjects::Object;
use llrm_codegen::backend::selectiondag::dagisel_adapter::PinRegisters;
use llrm_codegen::backend::selectiondag::function_lowering::FIRST_VIRTUAL;
use llrm_codegen::backend::selectiondag::isd::ISD;
use llrm_codegen::backend::selectiondag::mvt::EVT;
use llrm_codegen::backend::selectiondag::{NodeData, SDValue};
use llrm_mir::context::GlobalId;
use llrm_mir::module::{BlockId, Module};
use llrm_support::hash::HashMap;

use crate::REGISTER_INFO;
use crate::alloc;
use crate::dagisel::function::{Local, Selected, Selection};
use crate::dagisel::generated::ids::{opcode as op, reg as ids};
use crate::dagisel::generated::instrinfo;
use crate::dagisel::hooks::Cpu;
use crate::dagisel::pipeline::MosPins;
use crate::emit::{MInst, Operand, spill};
use crate::frame::{Function, Layout, layout};

const EXTRACT_SUBREG: u16 = 8;
/// `TargetOpcode::MEMBARRIER`: an empty inline-asm block.
pub const MEMBARRIER: u16 = llrm_dagisel::generated::ids::target_opcode::MEMBARRIER;
const REG_SEQUENCE: u16 = 19;
const COPY: u16 = 20;
/// `RegisterClass` ids of the generated descriptions.
const CARRY: i16 = ids::CarryRegClassID as i16;
const FLAGS: i16 = ids::FlagsRegClassID as i16;
const IMAG16: i16 = ids::Imag16RegClassID as i16;

/// A line of a function before it is text: a label, a machine instruction, or
/// raw ca65.
#[derive(Clone, Debug)]
pub enum Item {
    Label(String),
    Inst(MInst),
    Text(String),
}

struct Cells<'a> {
    name: &'a str,
    next: usize,
    bytes: Vec<String>,
    words: Vec<String>,
    /// Virtual registers live across blocks, by number.
    virtual_regs: HashMap<u32, Operand>,
    /// The width in bits of every value's register: a phi input can be read on
    /// an edge laid out before the block that defines it (a loop's back
    /// edge).
    widths: HashMap<u32, u32>,
    /// The laid-out frame (`frame.rs`), and how many of its objects are the
    /// fixed ones.
    frame: Layout,
    fixed: usize,
    /// The byte cells that hold a spilled carry (`true`) or flags (`false`).
    saved: HashMap<String, bool>,
    /// Copies into `a`, `x` and `y`, held back to the `RET`: every other copy
    /// goes through `a`.
    deferred: Vec<MInst>,
    /// The unit being lowered ends in a call: its copies into `a`, `x` and `y`
    /// are arguments (`lower_call` puts them last) and stay in place.
    in_call: bool,
    /// The successors the current block branches to by label, for the edge
    /// blocks.
    branched_to: llrm_support::hash::HashSet<u32>,
}

impl Cells<'_> {
    fn byte(&mut self) -> Operand {
        self.next += 1;
        let cell = format!("v_{}_{}", self.name, self.next);
        self.bytes.push(cell.clone());
        Operand::Reg(cell)
    }

    fn word(&mut self) -> Operand {
        self.next += 1;
        let cell = format!("w_{}_{}", self.name, self.next);
        self.words.push(cell.clone());
        Operand::Reg(cell)
    }
}

pub(crate) fn block_label(
    name: &str,
    block: u32,
) -> String {
    format!("{name}_b{block}")
}

/// Whether a global of this linkage is visible to other objects: an internal
/// or private one is not, and a same-named helper in another object must not
/// collide with it at link time.
pub fn exported(linkage: llrm_mir::module::Linkage) -> bool {
    !matches!(
        linkage,
        llrm_mir::module::Linkage::Internal | llrm_mir::module::Linkage::Private
    )
}

/// The function `name` of `module` as ca65 text: its blocks, selected, on
/// virtual registers and allocated (`alloc.rs`), in layout order.
///
/// DEVIATE: a function in a cycle of calls keeps its spills on the soft stack;
/// its other values stay in registers or spill slots. Exit: none needed.
pub fn function_text(
    module: &Module,
    name: &str,
    selection: &Selection,
) -> Result<String, String> {
    let key = TextKey::of(module, name, selection);
    if let Some(text) = TEXTS.with(|texts| texts.borrow().as_ref().and_then(|map| map.get(&key).cloned())) {
        TEXT_HITS.with(|hits| hits.set(hits.get() + 1));
        // the test profile: write the text again and compare, to catch a
        // choice the key leaves out
        if llrm_support::env_flag!("LLRM_6502_VERIFY_TEXT_CACHE") {
            assert_eq!(text, function_text_uncached(module, name, selection)?, "{name}: a cached text differs");
        }
        return Ok(text);
    }
    let text = function_text_uncached(module, name, selection)?;
    TEXTS.with(|texts| {
        if let Some(map) = texts.borrow_mut().as_mut() {
            map.insert(key, text.clone());
        }
    });
    Ok(text)
}

/// What the text of a function is a function of: the module and the function,
/// the selection (its id, and the three fields the driver sets after it is
/// made) and the choices [`alloc::text_flags`] names.
#[derive(Clone, PartialEq, Eq, Hash)]
struct TextKey {
    module: usize,
    name: String,
    selection: u64,
    zero_page: u8,
    tuning: (u32, bool),
    source: Option<(String, Option<u32>)>,
    flags: (bool, bool, bool, bool, bool, bool, bool, bool, bool, bool, bool),
}

impl TextKey {
    fn of(
        module: &Module,
        name: &str,
        selection: &Selection,
    ) -> TextKey {
        TextKey {
            module: module as *const Module as usize,
            name: name.to_owned(),
            selection: selection.id,
            zero_page: selection.zero_page,
            tuning: (selection.tuning.clocks_per_byte, selection.tuning.fast_routines),
            source: selection.source.clone(),
            flags: alloc::text_flags(name),
        }
    }
}

thread_local! {
    static TEXTS: std::cell::RefCell<Option<HashMap<TextKey, String>>> = const { std::cell::RefCell::new(None) };
    /// The text of a function, and what it was before the transfer of known
    /// constants; where those differ.
    static PLAINS: std::cell::RefCell<HashMap<String, String>> = std::cell::RefCell::new(HashMap::default());
    /// The texts of each module [`module_text`] wrote, by its parts, with the
    /// functions it left saving inline.
    static MODULE_TEXTS: std::cell::RefCell<Option<HashMap<Vec<TextKey>, ModuleText>>> =
        const { std::cell::RefCell::new(None) };
    static MODULE_WRITES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static TEXT_HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static TEXT_COMPILES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// While it lives, [`function_text`] remembers the text of each selection it
/// writes: the pricing of a layout, of a multiply or a callee-save choice asks
/// for the same text again, and the allocator and the peephole passes are the
/// bulk of a compile. The modules the texts are keyed by must outlive it.
pub struct TextCache(alloc::AllocationCache);

impl TextCache {
    pub fn new() -> TextCache {
        TEXTS.with(|texts| *texts.borrow_mut() = Some(HashMap::default()));
        MODULE_TEXTS.with(|texts| *texts.borrow_mut() = Some(HashMap::default()));
        PLAINS.with(|plains| plains.borrow_mut().clear());
        TextCache(alloc::AllocationCache::new())
    }
}

impl Default for TextCache {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for TextCache {
    fn drop(&mut self) {
        if llrm_support::env_set("LLRM_DEBUG_TRIAL") {
            eprintln!("trial texts: {} written, {} found", text_compiles(), text_hits());
        }
        TEXTS.with(|texts| *texts.borrow_mut() = None);
        MODULE_TEXTS.with(|texts| *texts.borrow_mut() = None);
        PLAINS.with(|plains| plains.borrow_mut().clear());
    }
}

/// How many times this thread's [`function_text`] wrote a function (not found
/// in the cache): what a test counts instead of seconds.
pub fn text_compiles() -> usize {
    TEXT_COMPILES.with(std::cell::Cell::get)
}

/// How many times this thread's [`module_text`] wrote a module (not found in
/// the cache).
pub fn module_writes() -> usize {
    MODULE_WRITES.with(std::cell::Cell::get)
}

/// How many times this thread's [`function_text`] found its text in the cache.
pub fn text_hits() -> usize {
    TEXT_HITS.with(std::cell::Cell::get)
}

fn function_text_uncached(
    module: &Module,
    name: &str,
    selection: &Selection,
) -> Result<String, String> {
    TEXT_COMPILES.with(|count| count.set(count.get() + 1));
    alloc::forget_wide_commuted();
    let text = function_text_once(module, name, selection)?;
    // the allocator's wider commute guesses it spares a copy; where it took
    // a choice the narrow rule would not, the function is also allocated
    // without it and the smaller kept
    if !alloc::wide_commuted() {
        return Ok(text);
    }
    // its layout, sink and shared compares were chosen with the wide choice;
    // the narrow one is priced at the same
    let kept = alloc::kept_variant();
    let apart =
        alloc::with_wide_commute(false, || alloc::with_variant(kept, || function_text_once(module, name, selection)))?;
    let cpu = selection.cpu;
    let size = |text: &str| crate::timing::estimate(cpu, text).map(|e| (e.bytes, e.cycles));
    Ok(match (size(&text), size(&apart)) {
        (Ok(with), Ok(without)) if without < with => apart,
        _ => text,
    })
}

fn function_text_once(
    module: &Module,
    name: &str,
    selection: &Selection,
) -> Result<String, String> {
    // a call through a pointer no `!callees` bounds may come back into this
    // function
    let recursive = module
        .named(name)
        .is_some_and(
            |id| {
                let graph = llrm_mir::callgraph::CallGraph::new(module);
                graph.recursive(id) || graph.calls_unknown(id)
            },
        );
    let (items, _, places) = function_items_with_places(module, name, selection)?;
    let (mut function, labels) =
        alloc::build_with_places(name, &items, places).map_err(|why| format!("{name}: {}", why.0))?;
    let defined = module.named(name).and_then(|id| module.global(id).function());
    function.returns_twice = defined.is_some_and(|one| llrm_mir::memory::calls_returns_twice(module, one));
    function.optimize_for_size =
        defined.is_some_and(|one| llrm_spike_mf::mfunc::built_for_size(selection.tuning == alloc::Tuning::SIZE, one));
    let own = alloc::own_routines(&function, |called| {
        let body = module.named(called).and_then(|id| module.global(id).function());
        body.is_some_and(|one| !one.is_declaration())
    });
    let (code, slots) = alloc::with_own_routines(own, || {
        alloc::emit(
            function,
            &labels,
            recursive,
            selection.cpu == Cpu::W65c02,
            selection.zero_page,
            selection.tuning,
            selection.source.as_ref().map(|(file, line)| (file.as_str(), *line)),
        )
    })?;
    let plain = alloc::take_plain();
    let export = module.named(name).is_none_or(|id| exported(module.global(id).linkage));
    let wrap = |code: &str| {
        let mut body = format!("{}{code}", if export { format!(".export {name}\n") } else { String::new() });
        body.push_str(".segment \"BSS\"\n");
        for (slot, size) in &slots {
            writeln!(body, "{slot}: .res {size}").unwrap();
        }
        body.push_str(".segment \"CODE\"\n");
        body
    };
    let body = wrap(&code);
    if let Some(plain) = plain {
        PLAINS.with(|plains| plains.borrow_mut().insert(body.clone(), wrap(&plain)));
    }
    Ok(body)
}

/// Each of `pieces` as the allocator wrote it without the transfer of known
/// constants (`drop_known_loads`), or itself where that pass changed nothing:
/// the text the module's outliner is also tried on.
pub fn plain_pieces(pieces: &[String]) -> Vec<String> {
    PLAINS.with(|plains| {
        let plains = plains.borrow();
        pieces.iter().map(|piece| plains.get(piece).cloned().unwrap_or_else(|| piece.clone())).collect()
    })
}

/// The functions `parts` of `module` as ca65 text, in order. The callee-save
/// helpers are linked once and cost [`alloc::save_helpers_bytes`], so the
/// functions that would use them keep them only where together they save more
/// than that; otherwise each saves its cells inline. Break-even: `k` users of
/// `n = 3` cells (9 bytes each) pay from 4 users; one user of 8 cells (39
/// bytes) pays alone.
type ModuleText = (Vec<String>, llrm_support::hash::HashSet<String>);

pub fn module_text(
    module: &Module,
    parts: &[(&str, &Selection)],
) -> Result<Vec<String>, String> {
    alloc::forget_inline_saves();
    // a trial prices the module it may keep, and the driver then writes the
    // kept one again: the same parts under the same choices write the same
    // texts and leave the same functions saving inline
    let key: Vec<TextKey> = parts.iter().map(|(name, selection)| TextKey::of(module, name, selection)).collect();
    if let Some((texts, saves)) =
        MODULE_TEXTS.with(|memo| memo.borrow().as_ref().and_then(|map| map.get(&key).cloned()))
    {
        if llrm_support::env_flag!("LLRM_6502_VERIFY_TEXT_CACHE") {
            assert_eq!(texts, module_text_uncached(module, parts)?, "a cached module text differs");
        }
        alloc::set_inline_saves(saves);
        return Ok(texts);
    }
    MODULE_WRITES.with(|count| count.set(count.get() + 1));
    let texts = module_text_uncached(module, parts)?;
    let saves = alloc::inline_saves();
    MODULE_TEXTS.with(|memo| {
        if let Some(map) = memo.borrow_mut().as_mut() {
            map.insert(key, (texts.clone(), saves));
        }
    });
    Ok(texts)
}

fn module_text_uncached(
    module: &Module,
    parts: &[(&str, &Selection)],
) -> Result<Vec<String>, String> {
    alloc::forget_inline_saves();
    let mut texts =
        parts.iter().map(|(name, selection)| function_text(module, name, selection)).collect::<Result<Vec<_>, _>>()?;
    // the choices of each function so far: a text written again for another
    // choice keeps them (a call of `__mulsi3` made the speed multiply and lost
    // the module's cold-division choice, +230 B in compound_assignment_types)
    let mut variants = vec![Variants::default(); texts.len()];
    // the byte multiply entries are bodies of their own (60-70 B each): a
    // module that also calls the general multiply links that body, and sets
    // the multiplier's upper bytes at its byte sites too. Before the save
    // helpers are priced: the cells a function keeps depend on it
    let general = |text: &str| text.contains(" __mulsi3\n");
    let byte = |text: &str| text.contains(" __mulsi3_byte\n");
    if texts.iter().any(|text| general(text)) && texts.iter().any(|text| byte(text)) {
        for at in 0..texts.len() {
            if byte(&texts[at]) {
                variants[at].byte_multiply = false;
                texts[at] = variants[at].text(module, parts[at])?;
            }
        }
    }
    let cells = |text: &str| -> Option<u32> {
        let (before, _) = text.split_once("\n  jsr __csave")?;
        before.rsplit_once("ldy #")?.1.trim().parse().ok()
    };
    // each user is also written with its cells saved inline: the helpers are
    // kept where the bytes the users save, as written, are more than the
    // helpers take
    let users: Vec<usize> = (0..texts.len()).filter(|&at| cells(&texts[at]).is_some()).collect();
    if !users.is_empty() {
        let cpu = parts.first().map_or(Cpu::Mos6502, |(_, selection)| selection.cpu);
        let bytes = |text: &str| crate::timing::estimate(cpu, text).map(|priced| i64::from(priced.bytes));
        let mut inline = Vec::new();
        let mut gain = 0;
        for &at in &users {
            let text = alloc::with_shared_saves(false, || {
                alloc::with_byte_multiply(variants[at].byte_multiply, || {
                    function_text(module, parts[at].0, parts[at].1)
                })
            })?;
            gain += bytes(&text)? - bytes(&texts[at])?;
            inline.push(text);
        }
        if gain <= alloc::save_helpers_bytes(users.iter().map(|&at| texts[at].as_str())) {
            for (at, text) in users.into_iter().zip(inline) {
                alloc::keep_saves_inline(parts[at].0);
                texts[at] = text;
            }
        }
    }
    // the wide speed division is linked once and costs 141 bytes:
    // a module whose divisions are cold calls the speed routines with the
    // small wide path
    let wide = |text: &str| {
        ["__udivsi3", "__divsi3", "__umodsi3", "__modsi3", "__divmodsi4", "__udivmodsi4"]
            .iter()
            .any(|name| text.contains(&format!(" {name}_fast\n")))
    };
    if texts.iter().any(|text| wide(text)) && !crate::hotdivision::hot(module) {
        for at in 0..texts.len() {
            if wide(&texts[at]) {
                variants[at].wide_division = false;
                texts[at] = variants[at].text(module, parts[at])?;
            }
        }
    }
    let size = parts.first().is_some_and(|(_, selection)| selection.tuning == alloc::Tuning::SIZE);
    // at size each runtime family of the target description is the module's
    // choice in turn, on the texts the earlier ones left
    if size {
        for family in crate::routines::size_variants() {
            variant_family(module, parts, &mut texts, &mut variants, family)?;
        }
        return Ok(texts);
    }
    // at speed the 16-bit divisions are the speed routine (39 bytes over the
    // compact one, linked once): a module takes the compact one, bytes first,
    // unless the clocks the speed one saves are worth them
    let speed_division16 = |text: &str| {
        ["__udivhi3", "__divhi3", "__umodhi3", "__modhi3", "__divmodhi4"]
            .iter()
            .any(|name| text.contains(&format!(" {name}\n")))
    };
    if texts.iter().any(|text| speed_division16(text)) {
        let mut compact = texts.clone();
        let mut chosen = variants.clone();
        for at in 0..compact.len() {
            if speed_division16(&compact[at]) {
                chosen[at].compact_division16 = true;
                compact[at] = chosen[at].text(module, parts[at])?;
            }
        }
        if !speed_division16_pays(module, parts, &texts, &compact)? {
            texts = compact;
            variants = chosen;
        }
    }
    // -O1 is judged on bytes counted like the size levels: the families that
    // say so (`at_o1`) are the module's choice there too, clocks breaking a tie
    if parts.first().is_some_and(|(_, selection)| selection.tuning == alloc::Tuning::O1) {
        for family in crate::routines::size_variants().iter().filter(|family| family.at_o1) {
            variant_family(module, parts, &mut texts, &mut variants, family)?;
        }
    }
    // the speed multiply is 19 bytes linked once: a module whose multiplies
    // are cold keeps the compact routine
    let calls_multiply = |text: &str| text.contains(" __mulsi3\n") || text.contains(" __mulsi3_byte\n");
    if texts.iter().any(|text| calls_multiply(text)) && crate::hotmultiply::hot_at_speed(module) {
        for at in 0..texts.len() {
            if calls_multiply(&texts[at]) {
                variants[at].fast_multiply = true;
                texts[at] = variants[at].text(module, parts[at])?;
            }
        }
    }
    Ok(texts)
}

/// `family` (`routines.toml` `[[size_variant]]`) as the module's choice: the
/// texts calling one of its entries written again with its choices made, kept
/// when the module is smaller with them (`variant_chosen_at_size`).
fn variant_family(
    module: &Module,
    parts: &[(&str, &Selection)],
    texts: &mut Vec<String>,
    variants: &mut Vec<Variants>,
    family: &crate::routines::SizeVariant,
) -> Result<(), String> {
    let calls = |text: &str| family.calls.iter().any(|name| text.contains(&format!(" {name}\n")));
    if !texts.iter().any(|text| calls(text)) {
        return Ok(());
    }
    let mut tried = texts.clone();
    let mut chosen = variants.clone();
    for at in 0..tried.len() {
        if calls(&tried[at]) {
            chosen[at].choose(family)?;
            tried[at] = chosen[at].text(module, parts[at])?;
        }
    }
    if variant_chosen_at_size(module, parts, texts, &tried)? {
        *texts = tried;
        *variants = chosen;
    }
    Ok(())
}

/// The runtime routines a function's text calls that [`module_text`] chooses
/// among by the module: each choice made for it.
#[derive(Clone, Copy)]
struct Variants {
    /// The wide speed division (`__divsi3_fast`, not the small one).
    wide_division: bool,
    /// The long divisions call the speed routines at size.
    size_fast_division: bool,
    /// The speed long divisions call the entries that share their glue.
    glued_division: bool,
    /// The 16-bit divisions call their compact routines at speed.
    compact_division16: bool,
    /// The 16-bit divisions call the speed routines at size.
    size_fast_division16: bool,
    /// The long multiply calls `__mulsi3_fast`.
    fast_multiply: bool,
    /// A multiply by a byte calls the byte entry, a routine body of its own.
    byte_multiply: bool,
}

impl Default for Variants {
    fn default() -> Self {
        Variants {
            wide_division: true,
            size_fast_division: false,
            glued_division: false,
            compact_division16: false,
            size_fast_division16: false,
            fast_multiply: false,
            byte_multiply: true,
        }
    }
}

impl Variants {
    /// The choices `family` (`routines.toml` `[[size_variant]]`) names made.
    fn choose(
        &mut self,
        family: &crate::routines::SizeVariant,
    ) -> Result<(), String> {
        for (flag, on) in
            family.set.iter().map(|flag| (flag, true)).chain(family.clear.iter().map(|flag| (flag, false)))
        {
            let field = match flag.as_str() {
                "wide_division" => &mut self.wide_division,
                "size_fast_division" => &mut self.size_fast_division,
                "glued_division" => &mut self.glued_division,
                "size_fast_division16" => &mut self.size_fast_division16,
                "fast_multiply" => &mut self.fast_multiply,
                other => return Err(format!("size_variant {}: no choice `{other}`", family.name)),
            };
            *field = on;
        }
        Ok(())
    }

    /// The text of the function with every choice made.
    fn text(
        &self,
        module: &Module,
        (name, selection): (&str, &Selection),
    ) -> Result<String, String> {
        alloc::with_fast_division(self.wide_division, || {
            alloc::with_size_fast_division(self.size_fast_division, || {
                alloc::with_glued_division(self.glued_division, || {
                    alloc::with_compact_division16(self.compact_division16, || {
                        alloc::with_size_fast_division16(self.size_fast_division16, || {
                            alloc::with_fast_multiply(self.fast_multiply, || {
                                alloc::with_byte_multiply(self.byte_multiply, || function_text(module, name, selection))
                            })
                        })
                    })
                })
            })
        })
    }
}

/// The function's lines in order, with the byte and word cells it made.
pub fn function_items(
    module: &Module,
    name: &str,
    selection: &Selection,
) -> Result<(Vec<Item>, (Vec<String>, Vec<String>)), String> {
    function_items_with_places(module, name, selection).map(|(items, cells, _)| (items, cells))
}

/// [`function_items`], with the source places the instructions'
/// [`MInst::origin`]s number from 1 (`SDLoc` to `DebugLoc`).
pub fn function_items_with_places(
    module: &Module,
    name: &str,
    selection: &Selection,
) -> Result<PlacedItems, String> {
    let (items, cells, places) = items_before_selects(module, name, selection)?;
    Ok((expand_selects(name, items, selection.tuning == alloc::Tuning::SIZE), cells, places))
}

/// The items of a function, the byte and word cells it made, and its places.
type PlacedItems = (Vec<Item>, (Vec<String>, Vec<String>), Vec<llrm_codegen::model::lir::SrcLoc>);

/// [`function_items_with_places`] with every select still one instruction.
fn items_before_selects(
    module: &Module,
    name: &str,
    selection: &Selection,
) -> Result<PlacedItems, String> {
    let mut places: Vec<llrm_codegen::model::lir::SrcLoc> = Vec::new();
    let mut number_of: HashMap<llrm_codegen::model::lir::SrcLoc, u32> = HashMap::default();
    let blocks = &selection.blocks;
    let (laid_out, fixed) = lay_out_frame(blocks, &selection.locals);
    let mut cells = Cells {
        name,
        next: 0,
        bytes: Vec::new(),
        words: Vec::new(),
        virtual_regs: HashMap::default(),
        widths: selection.widths.clone(),
        frame: laid_out,
        fixed,
        saved: HashMap::default(),
        deferred: Vec::new(),
        in_call: false,
        branched_to: Default::default(),
    };
    let mut body: Vec<Item> = vec![Item::Label(name.to_owned())];
    let mut edges: Vec<Item> = Vec::new();
    let mut prologue = Some(cells.frame.prologue());
    for one in blocks {
        let mut values: HashMap<(u32, u8), Operand> = HashMap::default();
        // the frame's stack adjust goes through `a`: an argument that arrives
        // in `a` or `x` is copied out before it, and the prologue is
        // then outside the first block
        for &(register, vreg) in &one.live_ins {
            let from = REGISTER_INFO.name(register).ok_or("a live-in with no name")?;
            if prologue.is_some() && ["a", "x"].contains(&from) {
                let cell = cell_for(&mut cells, 8);
                cells.virtual_regs.insert(vreg, cell.clone());
                body.push(Item::Inst(copy(8, cell, Operand::reg(from))));
            }
        }
        for inst in prologue.take().into_iter().flatten() {
            body.push(Item::Inst(inst));
        }
        body.push(Item::Label(block_label(name, one.block.0)));
        for &(register, vreg) in &one.live_ins {
            let from = REGISTER_INFO.name(register).ok_or("a live-in with no name")?;
            if cells.virtual_regs.contains_key(&vreg) {
                continue;
            }
            let bits = if from.starts_with("rs") { 16 } else { 8 };
            let cell = cell_for(&mut cells, bits);
            cells.virtual_regs.insert(vreg, cell.clone());
            body.push(Item::Inst(copy(bits, cell, Operand::reg(from))));
        }
        let mut phis_done = false;
        // A block that branches to several blocks puts each edge's copies on
        // the edge.
        let split = one.edges.iter().any(|edge| edge.to.is_some());
        cells.branched_to.clear();
        for unit in &one.units {
            cells.in_call = unit
                .nodes
                .iter()
                .any(
                    |&node| matches!(
                        one.dag.nodes()[node as usize].opcode,
                        ISD::Machine(code) if [op::JSR, op::JSRI].contains(&(code as u16))
                    ),
                );
            for &node in unit.nodes.iter().rev() {
                if matches!(
                    one.dag.nodes()[node as usize].opcode,
                    ISD::Machine(code) if code as u16 == op::RET
                ) {
                    for inst in cells.frame.epilogue(std::mem::take(&mut cells.deferred)) {
                        body.push(Item::Inst(inst));
                    }
                }
                if !phis_done && is_terminator(&one.dag.nodes()[node as usize].opcode) {
                    phis_done = true;
                    let ISD::Machine(code) = one.dag.nodes()[node as usize].opcode else { unreachable!() };
                    let conditional = ![op::JMP, op::BRA, op::RET].contains(&(code as u16));
                    if !split {
                        body.extend(
                            phi_copies(one, conditional, &mut cells)
                                .map_err(|why| format!("{why} (block {})", one.block.0))?,
                        );
                    }
                }
                let place = one.dag.lines.get(one.dag.nodes()[node as usize].order as usize).copied().flatten();
                let number = place.map(|place| {
                    *number_of
                        .entry(place)
                        .or_insert_with(
                            || {
                                places.push(place);
                                places.len() as u32
                            },
                        )
                });
                for mut inst in lower(module, name, one, node, &mut values, &mut cells)? {
                    if let (0, Some(number)) = (inst.origin, number) {
                        inst.origin = number;
                    }
                    body.push(Item::Inst(inst));
                }
            }
        }
        // An IR `unreachable` emits nothing in the pin (the machine block has
        // no successors); here a block with no terminator falls into the next
        // one, so the end is stated.
        let ends_unreachable = module.named(name).and_then(|id| module.global(id).function()).is_some_and(|function| {
            // a block a lowering made out of an IR block has no number there
            (one.block.0 as usize) < function.block_capacity()
                && function
                    .terminator(one.block)
                    .is_some_and(|last| function.instruction(last).opcode == llrm_mir::opcode::Opcode::Unreachable)
        });
        if ends_unreachable {
            body.push(Item::Inst(MInst::new(crate::emit::spill::UNREACHABLE, Vec::new())));
        }
        if split {
            // The edge taken by falling into the next block copies in line; the
            // others are blocks after the function.
            for edge in &one.edges {
                let Some(to) = edge.to else { continue };
                let copies = parallel_copy(&edge.copies, &mut cells)
                    .map_err(|why| format!("{why} (block {} to {})", one.block.0, to.0))?;
                if cells.branched_to.contains(&to.0) {
                    edges.push(Item::Label(edge_label(name, one.block.0, to.0)));
                    edges.extend(copies);
                    edges.push(Item::Inst(MInst::new(op::JMP, vec![Operand::Label(block_label(name, to.0))])));
                } else {
                    body.extend(copies);
                }
            }
        } else if !phis_done {
            // A `br` to the next block is dropped by layout: the block ends
            // with no terminator.
            body.extend(phi_copies(one, false, &mut cells).map_err(|why| format!("{why} (block {})", one.block.0))?);
        }
    }
    body.extend(edges);
    Ok((body, (cells.bytes, cells.words), places))
}

/// `EmitInstrWithCustomInserter` for `SELECT_CC`: every run of `SETCC8`,
/// `CMOV8` and `CMOV16` on one condition (`Diamond`) becomes a head that
/// branches over a block holding the true arms' moves, so the blocks are real
/// ones for everything after selection (the pin splits the machine block at the
/// pseudo into head, true and join blocks and makes a phi of the two values,
/// <https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/Target/X86/X86ISelLowering.cpp#L38957>).
///
/// The result is a cell of its own written on both edges, as the phi's copies
/// write it (the false arm before the branch, the true arm in the new block),
/// and copied to the select's result after the join: the pin's phi result is a
/// fresh register, and where the result goes (a memory cell, a loop-carried
/// register) is the coalescer's to join or not. With the result written in its
/// destination on both edges, a memory destination was stored twice
/// (`fletcher`: +4 B, +80 cy).
///
/// A constant an arm takes is loaded into the result in that arm: the pin's
/// phi copy of a constant is a `MOV32ri` made in the predecessor, and
/// `MachineSink` moves one into the block of the edge that reads it
/// (`machine_sink_in_place` keeps a rematerializable instruction where it is:
/// DEVIATE there). The load stays in its block where something else reads it.
///
/// DEVIATE 6502-SELECT-1: the expansion is on the item list, before the
/// builder makes the machine function, not on machine blocks. Reason: this
/// target has no shared machine function to split. Exit: the day the 6502
/// reaches the shared flow (`crate::dagisel` into `llrm_codegen`).
///
/// DEVIATE 6502-SELECT-2 (owner 6502, exit 2027-03-31): for `BCC` and `BCS` the
/// compare is made before the head's move (`spill::COMPARE`), where the pin
/// copies at the end of the block, after the compare (`findPHICopyInsertPoint`,
/// <https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/CodeGen/PHIElimination.cpp>).
/// For the other conditions the compare is redone at the branch, after the
/// move: a load or a transfer sets N and Z. Reason: the flags are not
/// allocated, so the carry alone survives a move. Measured 2026-12-28 without
/// it, 170 programs: -Os +128 B and -2,410 clk, -O2 +116 B and +9,320 clk.
/// Exit: a generated flags description (see `compare_before_step`).
///
/// DEVIATE 6502-SELECT-3: the new blocks' labels are `<fn>_cm<n>`, not
/// `_b<n>`: the loop depth of a block is read from the last `_b<n>` label
/// (`timing`), and a block made here is as deep as the block it was cut from.
/// Reason: the depth table is the IR's. Exit: a depth table of the machine
/// blocks.
///
/// DEVIATE 6502-SELECT-4 (owner 6502, exit 2027-03-13): the pin joins every
/// select it can, as the other levels do here; at `size` one that keeps both
/// its arms ([`Lives::keeps_both_arms`]) has its own branch. Joined, neither
/// arm can take the result's cell, so each is copied there through memory; on
/// a branch of its own the value picked is in A and X and stored once.
/// Measured 2026-12-28 without the rule: `__adddf3` -Os +27 B and the 47 B of
/// `__csave_ax` it then links. Exit: the joined form no larger there.
fn expand_selects(
    name: &str,
    items: Vec<Item>,
    size: bool,
) -> Vec<Item> {
    let sunk = sole_use_constants(&items);
    let lives = size.then(|| Lives::of(&items));
    let mut out = Vec::with_capacity(items.len());
    let mut diamonds = 0;
    // the flags the next select reads, where they were saved, and the diamond
    // under construction with what follows its last select
    let mut flags: Option<Operand> = None;
    let mut open: Option<Diamond> = None;
    let mut held: Vec<Item> = Vec::new();
    for (at, item) in items.into_iter().enumerate() {
        if sunk.defs.contains(&at) {
            continue;
        }
        let loaded = match &item {
            Item::Inst(inst) if inst.opcode == spill::LOAD_FLAGS => inst.operands.first().cloned(),
            _ => None,
        };
        let code = match &item {
            Item::Inst(inst) => branch_over_arm(inst),
            _ => None,
        };
        let alone = match (&lives, &item) {
            (Some(lives), Item::Inst(select)) if code.is_some() => lives.keeps_both_arms(select, at, &sunk),
            _ => false,
        };
        let stays = open
            .as_ref()
            .is_some_and(
                |diamond| match code {
                    Some(code) => !alone && !diamond.alone && flags == diamond.flags && diamond.decides(code),
                    None => loaded.is_some() && loaded == diamond.flags,
                },
            );
        if !stays && let Some(diamond) = open.take() {
            diamond.close(&mut out);
            out.append(&mut held);
        }
        if loaded.is_some() {
            flags = loaded;
        }
        let (Some(code), Item::Inst(select)) = (code, &item) else {
            if open.is_some() {
                held.push(item)
            } else {
                out.push(item)
            }
            continue;
        };
        // the diamond's compare is this select's
        held.clear();
        let diamond = open.get_or_insert_with(|| {
            diamonds += 1;
            Diamond { label: format!("{name}_cm{diamonds}"), code, flags: flags.clone(), alone, selects: Vec::new() }
        });
        diamond.add(select, code, &sunk, at);
    }
    if let Some(diamond) = open {
        diamond.close(&mut out);
        out.append(&mut held);
    }
    out
}

/// The condition code of the branch over a select's true arm; `None` for any
/// other instruction. A `SETCC8` is the select of 0 over 1 on its opposite.
fn branch_over_arm(inst: &MInst) -> Option<i64> {
    match (inst.opcode, inst.operands.as_slice()) {
        (op::SETCC8, [_, Operand::Imm(code), ..]) => Some(*code),
        (op::CMOV8 | op::CMOV16, [_, _, _, Operand::Imm(code), ..]) => Some(opposite(*code)),
        _ => None,
    }
}

/// `X86::GetOppositeBranchCondition` on the codes of the selects: they are
/// numbered in pairs.
fn opposite(code: i64) -> i64 {
    code ^ 1
}

/// The selects in a row that one branch decides: all on one condition or its
/// opposite (`X86TargetLowering::EmitLoweredSelect`, case 1,
/// <https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/Target/X86/X86ISelLowering.cpp#L37588>).
struct Diamond {
    label: String,
    /// The condition code of the branch over the arm.
    code: i64,
    /// Where the flags it reads were saved: another select's load of them is a
    /// read of the same compare.
    flags: Option<Operand>,
    /// No other select shares its branch.
    alone: bool,
    selects: Vec<Choice>,
}

/// One select of a diamond.
struct Choice {
    /// The moves into `cell`: before the branch, and in the block it skips.
    head: MInst,
    arm: MInst,
    /// The copy of `cell` to `result`, after the join.
    joined: MInst,
    cell: String,
    result: Operand,
}

impl Diamond {
    fn decides(
        &self,
        code: i64,
    ) -> bool {
        code == self.code || code == opposite(self.code)
    }

    /// Adds `select`, item `at`, whose branch has condition `code`.
    fn add(
        &mut self,
        select: &MInst,
        code: i64,
        sunk: &SoleUse,
        at: usize,
    ) {
        let (prefix, load, bits) = if select.opcode == op::CMOV16 { ("w", op::LDI16, 16) } else { ("v", op::LDI8, 8) };
        // the cell is named for its diamond and its place there
        let cell = format!("{prefix}_sel{}_{}", self.selects.len() + 1, self.label);
        let (result, made) = (select.operands[0].clone(), Operand::Reg(cell.clone()));
        let (mut head, mut arm) = if select.opcode == op::SETCC8 {
            let constant = |value| MInst::new(load, vec![made.clone(), Operand::Imm(value)]);
            (constant(1), constant(0))
        } else {
            let from = |value: &Operand| sunk.value(at, value, &made, load, bits, |value| self.on_an_edge(value));
            (from(&select.operands[1]), from(&select.operands[2]))
        };
        if code != self.code {
            std::mem::swap(&mut head, &mut arm);
        }
        let mut joined = copy(bits, result.clone(), made);
        for inst in [&mut head, &mut arm, &mut joined] {
            inst.origin = select.origin;
        }
        self.selects.push(Choice { head, arm, joined, cell, result });
    }

    /// `value` as an arm reads it: the result of an earlier select of the
    /// diamond is not made before the join, its cell is
    /// (`createPHIsForCMOVsInSinkBB`'s `RegRewriteTable`).
    fn on_an_edge(
        &self,
        value: &Operand,
    ) -> Operand {
        let Operand::Reg(name) = value else { return value.clone() };
        let (whole, half) = name.strip_suffix("+1").map_or((name.as_str(), ""), |whole| (whole, "+1"));
        self.selects
            .iter()
            .rev()
            .find(|earlier| matches!(&earlier.result, Operand::Reg(result) if result == whole))
            .map_or_else(|| value.clone(), |earlier| Operand::Reg(format!("{}{half}", earlier.cell)))
    }

    fn close(
        self,
        out: &mut Vec<Item>,
    ) {
        const BRANCHES: [u16; 6] = [op::BEQ, op::BNE, op::BCC, op::BCS, op::BMI, op::BPL];
        let (branch, join, arm) = (BRANCHES[self.code as usize], self.label.clone(), format!("{}t", self.label));
        let origin = self.selects[0].head.origin;
        let place = |mut inst: MInst| {
            inst.origin = origin;
            Item::Inst(inst)
        };
        // the head's moves run after the compare where the branch reads only C
        // (`BCC`, `BCS`): a load or a transfer sets N and Z, not C
        if matches!(branch, op::BCC | op::BCS) {
            out.push(place(MInst::new(spill::COMPARE, vec![Operand::Imm(self.code)])));
        }
        let (mut arms, mut joins) = (Vec::new(), Vec::new());
        for select in self.selects {
            out.push(Item::Inst(select.head));
            arms.push(Item::Inst(select.arm));
            joins.push(Item::Inst(select.joined));
        }
        out.push(place(MInst::new(branch, vec![Operand::Label(join.clone())])));
        out.push(Item::Label(arm));
        out.extend(arms);
        out.push(Item::Label(join));
        out.extend(joins);
    }
}

/// The cell `name` is of: a word and its high half are one.
fn whole(name: &str) -> &str {
    name.strip_suffix("+1").unwrap_or(name)
}

/// Where each cell of the item list is read last.
struct Lives(HashMap<String, usize>);

impl Lives {
    /// The last item that reads each cell; the end of the loop where a cell
    /// written once, before the loop, is read inside it.
    fn of(items: &[Item]) -> Self {
        let mut labels: HashMap<&str, usize> = HashMap::default();
        let mut ends: HashMap<usize, usize> = HashMap::default();
        let mut written: HashMap<&str, (usize, usize)> = HashMap::default();
        for (at, item) in items.iter().enumerate() {
            match item {
                Item::Label(name) => {
                    labels.insert(name, at);
                }
                Item::Inst(inst) => {
                    if let Some(Operand::Reg(name)) = inst.operands.first() {
                        written.entry(whole(name)).or_insert((0, at)).0 += 1;
                    }
                    for operand in &inst.operands {
                        if let Operand::Label(name) = operand
                            && let Some(&head) = labels.get(name.as_str())
                        {
                            ends.insert(head, at);
                        }
                    }
                }
                Item::Text(_) => {}
            }
        }
        // the loops around the item, each its first item and its last
        let mut around: Vec<(usize, usize)> = Vec::new();
        let mut last = HashMap::default();
        for (at, item) in items.iter().enumerate() {
            around.retain(|&(_, end)| end >= at);
            around.extend(ends.get(&at).map(|&end| (at, end)));
            let Item::Inst(inst) = item else { continue };
            for (place, operand) in inst.operands.iter().enumerate() {
                let Operand::Reg(name) = operand else { continue };
                let (writes, first) = written.get(whole(name)).copied().unwrap_or_default();
                if place == 0 && (writes > 1 || first == at) {
                    continue;
                }
                let through = around.iter().filter(|&&(head, _)| writes <= 1 && first < head).map(|&(_, end)| end);
                let read = through.max().unwrap_or(at);
                let known = last.entry(whole(name).to_owned()).or_insert(read);
                *known = read.max(*known);
            }
        }
        Self(last)
    }

    /// Whether both values `select`, item `at`, picks from are read after it.
    fn keeps_both_arms(
        &self,
        select: &MInst,
        at: usize,
        sunk: &SoleUse,
    ) -> bool {
        matches!(select.opcode, op::CMOV8 | op::CMOV16)
            && select.operands[1..3].iter().all(|arm| match arm {
                Operand::Reg(name) => {
                    !sunk.uses.contains_key(&(at, name.clone()))
                        && self.0.get(whole(name)).is_some_and(|&last| last > at)
                }
                _ => false,
            })
    }
}

/// The constants (`LDI8`, `LDI16`) written once that a select reads.
struct SoleUse {
    /// The item positions of the constant definitions that move into an arm.
    defs: llrm_support::hash::HashSet<usize>,
    /// (select position, cell) -> the constant's value.
    uses: HashMap<(usize, String), i64>,
}

impl SoleUse {
    /// The arm's move into `d`: a load when `v` is such a constant, else a
    /// copy of `v` as `read` names it there.
    fn value(
        &self,
        at: usize,
        v: &Operand,
        d: &Operand,
        load: u16,
        bits: u32,
        read: impl Fn(&Operand) -> Operand,
    ) -> MInst {
        match v {
            Operand::Reg(name) if let Some(value) = self.uses.get(&(at, name.clone())) => {
                MInst::new(load, vec![d.clone(), Operand::Imm(*value)])
            }
            _ => copy(bits, d.clone(), read(v)),
        }
    }
}

fn sole_use_constants(items: &[Item]) -> SoleUse {
    // occurrences of each cell, and how many instructions write it
    let mut seen: HashMap<String, usize> = HashMap::default();
    let mut written: HashMap<String, usize> = HashMap::default();
    for item in items {
        let Item::Inst(inst) = item else { continue };
        for (at, o) in inst.operands.iter().enumerate() {
            if let Operand::Reg(name) = o {
                *seen.entry(whole(name).to_owned()).or_default() += 1;
                if at == 0 {
                    *written.entry(whole(name).to_owned()).or_default() += 1;
                }
            }
        }
    }
    let mut loads: HashMap<String, (usize, i64)> = HashMap::default();
    for (at, item) in items.iter().enumerate() {
        let Item::Inst(inst) = item else { continue };
        if let (op::LDI8 | op::LDI16, [Operand::Reg(d), Operand::Imm(value)]) = (inst.opcode, inst.operands.as_slice())
            && (d.starts_with("v_") || d.starts_with("w_"))
            && written[whole(d)] == 1
        {
            loads.insert(d.clone(), (at, *value));
        }
    }
    let mut sunk = SoleUse { defs: Default::default(), uses: HashMap::default() };
    for (at, item) in items.iter().enumerate() {
        let Item::Inst(inst) = item else { continue };
        if let (op::CMOV8 | op::CMOV16, [_, f, t, ..]) = (inst.opcode, inst.operands.as_slice()) {
            for v in [f, t] {
                if let Operand::Reg(name) = v
                    && let Some(&(def, value)) = loads.get(name)
                    && def < at
                {
                    // the load moves when the select is its only reader
                    if seen[whole(name)] == 2 {
                        sunk.defs.insert(def);
                    }
                    sunk.uses.insert((at, name.clone()), value);
                }
            }
        }
    }
    sunk
}

/// The frame: the fixed objects (the stack arguments, at the offsets the
/// calling hook gave them) then the locals, and the largest call sequence of
/// the function reserved at the bottom.
///
/// DEVIATE: the call area is reserved for the whole function
/// (`hasReservedCallFrame`), so the sequence pseudos emit nothing. Reason: the
/// spike has no dynamic allocas. Exit: with them.
fn lay_out_frame(
    blocks: &[Selected],
    locals: &[Local],
) -> (Layout, usize) {
    let mut offsets = std::collections::BTreeMap::new();
    for one in blocks {
        offsets.extend(one.dag.fixed_offsets.iter().map(|(index, offset)| ((-index - 1) as usize, *offset)));
    }
    let fixed = offsets.keys().max().map_or(0, |last| last + 1);
    let object = |size, align, offset| Object { size, align, offset, callee_saved: false, dead: false };
    let mut objects: Vec<Object> = (0..fixed).map(|at| object(1, 1, offsets.get(&at).copied().unwrap_or(0))).collect();
    objects.extend(locals.iter().map(|local| object(local.size, local.align, 0)));
    let max_call_frame = blocks
        .iter()
        .flat_map(|one| one.dag.nodes().iter().map(move |node| (one, node)))
        .filter(|(_, node)| {
            matches!(
                node.opcode,
                ISD::Machine(code) if code as u16 == op::ADJCALLSTACKDOWN
            )
        })
        // the machine node's operands are the bytes pushed, the bytes popped,
        // then the chain
        .filter_map(|(one, node)| match one.dag.nodes()[node.ops[0].node as usize].data {
            NodeData::Const { bits, .. } => Some(bits as i64),
            _ => None,
        })
        .max()
        .unwrap_or(0);
    let function =
        Function { objects, fixed, max_call_frame, adjusts_stack: max_call_frame > 0, ..Function::default() };
    (layout(&function), fixed)
}

fn is_terminator(opcode: &ISD) -> bool {
    matches!(
        opcode,
        ISD::Machine(code) if [op::BEQ, op::BNE, op::BCC, op::BCS, op::BMI, op::BPL, op::JMP, op::BRA, op::RET].contains(&(*code as u16))
    )
}

/// The copies into the phis of the successors, placed before the block's first
/// terminator. A conditional branch reads the flags, which the copies' loads
/// change: they are saved around.
///
/// DEVIATE: see `dagisel::function`.
fn phi_copies(
    one: &Selected,
    conditional: bool,
    cells: &mut Cells,
) -> Result<Vec<Item>, String> {
    let copies: Vec<(u32, u32)> = one.edges.iter().flat_map(|edge| edge.copies.iter().copied()).collect();
    if copies.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    if conditional {
        out.push(Item::Text("  php\n".into()));
    }
    out.extend(parallel_copy(&copies, cells)?);
    if conditional {
        out.push(Item::Text("  plp\n".into()));
    }
    Ok(out)
}

/// `copies` (input register, phi's register) done at once: a copy whose
/// destination another still reads waits, and a cycle (a swap) is broken by
/// saving one old value in a cell.
fn parallel_copy(
    copies: &[(u32, u32)],
    cells: &mut Cells,
) -> Result<Vec<Item>, String> {
    let mut pending: Vec<(Operand, Operand, u32)> = Vec::new();
    for &(input, own) in copies {
        let from = match cells.virtual_regs.get(&input) {
            Some(cell) => cell.clone(),
            None => {
                let bits = *cells.widths.get(&input).ok_or_else(|| format!("phi input {input} is never named"))?;
                let cell = cell_for(cells, bits);
                cells.virtual_regs.insert(input, cell.clone());
                cell
            }
        };
        let Operand::Reg(name) = &from else { unreachable!() };
        let bits = if name.starts_with("w_") { 16 } else { 8 };
        let to = match cells.virtual_regs.get(&own) {
            Some(cell) => cell.clone(),
            None => {
                let cell = cell_for(cells, bits);
                cells.virtual_regs.insert(own, cell.clone());
                cell
            }
        };
        if from != to {
            pending.push((from, to, bits));
        }
    }
    let mut out = Vec::new();
    while !pending.is_empty() {
        let free = (0..pending.len())
            .find(|&at| !pending.iter().enumerate().any(|(other, p)| other != at && p.0 == pending[at].1));
        if let Some(at) = free {
            let (from, to, bits) = pending.remove(at);
            out.push(Item::Inst(copy(bits, to, from)));
        } else {
            let (_, to, bits) = pending[0].clone();
            let saved = cell_for(cells, bits);
            out.push(Item::Inst(copy(bits, saved.clone(), to.clone())));
            for p in pending.iter_mut().filter(|p| p.0 == to) {
                p.0 = saved.clone();
            }
        }
    }
    Ok(out)
}

fn edge_label(
    name: &str,
    from: u32,
    to: u32,
) -> String {
    format!("{name}_e{from}_{to}")
}

/// Where `value` is: a constant, a label, a register or a cell.
fn location(
    module: &Module,
    name: &str,
    one: &Selected,
    value: SDValue,
    values: &HashMap<(u32, u8), Operand>,
    cells: &mut Cells,
) -> Result<Operand, String> {
    let node = &one.dag.nodes()[value.node as usize];
    match node.data {
        NodeData::Const { bits, .. } => Ok(Operand::Imm(bits as i64)),
        NodeData::FrameIndex(index) => {
            let at = if index < 0 { (-index - 1) as usize } else { cells.fixed + index as usize };
            // a stack argument of a realigned frame is at the old `rs0`, not at
            // a distance from this one
            if index < 0 && cells.frame.realigned() {
                return Ok(Operand::FrameIndex(at));
            }
            Ok(Operand::Imm(cells.frame.address(at)))
        }
        NodeData::Block(block) => {
            // A branch to a successor with phi copies from this block goes
            // through its edge block.
            let edge = one.edges.iter().find(|edge| edge.to == Some(BlockId(block)) && !edge.copies.is_empty());
            cells.branched_to.insert(block);
            Ok(Operand::Label(if edge.is_some() {
                edge_label(name, one.block.0, block)
            } else {
                block_label(name, block)
            }))
        }
        NodeData::Global { symbol, offset } => {
            let global = module.global(GlobalId(symbol));
            let text = global.name.as_deref().ok_or("an unnamed global")?;
            Ok(Operand::Label(if offset == 0 { text.to_owned() } else { format!("{text}{offset:+}") }))
        }
        NodeData::Symbol(id) => Ok(Operand::Label(one.dag.symbol_names[id as usize].clone())),
        NodeData::PhysReg(id) => Ok(Operand::Reg(REGISTER_INFO.name(id).ok_or("a register with no name")?.to_owned())),
        NodeData::Register(number) if number < FIRST_VIRTUAL => {
            let id = MosPins.phys_reg(number as u16).ok_or_else(|| format!("pin register {number} is not ours"))?;
            Ok(Operand::Reg(REGISTER_INFO.name(id).ok_or("a register with no name")?.to_owned()))
        }
        NodeData::Register(number) => {
            if let Some(found) = cells.virtual_regs.get(&number) {
                return Ok(found.clone());
            }
            let cell = if one.dag.value_type(SDValue { node: value.node, res: 0 }).size_in_bits() > 8 {
                cells.word()
            } else {
                cells.byte()
            };
            cells.virtual_regs.insert(number, cell.clone());
            Ok(cell)
        }
        _ => {
            values.get(&(value.node, value.res)).cloned().ok_or_else(|| format!("node {} has no value yet", value.node))
        }
    }
}

/// A byte or a word cell for a value of that type.
fn cell_for(
    cells: &mut Cells,
    bits: u32,
) -> Operand {
    if bits > 8 { cells.word() } else { cells.byte() }
}

fn copy(
    bits: u32,
    to: Operand,
    from: Operand,
) -> MInst {
    MInst::new(if bits > 8 { op::COPY16 } else { op::COPY8 }, vec![to, from])
}

fn lower(
    module: &Module,
    name: &str,
    one: &Selected,
    node: u32,
    values: &mut HashMap<(u32, u8), Operand>,
    cells: &mut Cells,
) -> Result<Vec<MInst>, String> {
    let n = &one.dag.nodes()[node as usize];
    let data_bits = |res: usize| n.values[res].size_in_bits();
    let at = |index: usize| n.ops[index];
    match n.opcode {
        // the frame objects share nothing here (no stack coloring), so a
        // lifetime marker says nothing
        ISD::TokenFactor | ISD::EntryToken | ISD::LifetimeStart | ISD::LifetimeEnd => Ok(Vec::new()),
        ISD::CopyFromReg => {
            let from = location(module, name, one, at(1), values, cells)?;
            let bits = data_bits(0);
            let cell = cell_for(cells, bits);
            values.insert((node, 0), cell.clone());
            Ok(vec![copy(bits, cell, from)])
        }
        ISD::CopyToReg => {
            let to = location(module, name, one, at(1), values, cells)?;
            let from = location(module, name, one, at(2), values, cells)?;
            let bits = one.dag.value_type(at(2)).size_in_bits();
            let copy = copy(bits, to.clone(), from);
            if !cells.in_call
                && matches!(
                    &to,
                    Operand::Reg(text) if ["a", "x", "y"].contains(&text.as_str())
                )
            {
                cells.deferred.push(copy);
                return Ok(Vec::new());
            }
            Ok(vec![copy])
        }
        ISD::Machine(code) => {
            let code = code as u16;
            match code {
                // `FREEZE` selects to a `COPY` of its operand
                COPY => {
                    let from = location(module, name, one, at(0), values, cells)?;
                    let bits = data_bits(0);
                    let cell = cell_for(cells, bits);
                    values.insert((node, 0), cell.clone());
                    Ok(vec![copy(bits, cell, from)])
                }
                EXTRACT_SUBREG => {
                    let word = location(module, name, one, at(0), values, cells)?;
                    let Operand::Reg(word) = word else { return Err("EXTRACT_SUBREG of a non-register".into()) };
                    let index = location(module, name, one, at(1), values, cells)?;
                    let Operand::Imm(index) = index else { return Err("EXTRACT_SUBREG without an index".into()) };
                    let (low, high) = match word.strip_prefix("rs") {
                        Some(pair) => {
                            let pair: usize = pair.parse().map_err(|_| "a bad pair register")?;
                            (format!("rc{}", 2 * pair), format!("rc{}", 2 * pair + 1))
                        }
                        None => (word.clone(), format!("{word}+1")),
                    };
                    let low = if index == i64::from(ids::sub_lo) { low } else { high };
                    values.insert((node, 0), Operand::Reg(low));
                    Ok(Vec::new())
                }
                REG_SEQUENCE => {
                    let (low, high) = (at(1), at(3));
                    let (low, high) = (
                        location(module, name, one, low, values, cells)?,
                        location(module, name, one, high, values, cells)?,
                    );
                    let cell = cells.word();
                    let Operand::Reg(word) = &cell else { unreachable!() };
                    values.insert((node, 0), cell.clone());
                    Ok(vec![
                        MInst::new(op::COPY8, vec![Operand::Reg(word.clone()), low]),
                        MInst::new(op::COPY8, vec![Operand::Reg(format!("{word}+1")), high]),
                    ])
                }
                // an empty inline-asm block: no bytes, its place kept
                MEMBARRIER => Ok(vec![MInst::new(MEMBARRIER, Vec::new())]),
                op::ADJCALLSTACKDOWN | op::ADJCALLSTACKUP => match location(module, name, one, at(1), values, cells)? {
                    Operand::Imm(0) => Ok(Vec::new()),
                    _ => Err("a call with stack arguments needs frame.rs".into()),
                },
                _ => {
                    let desc = instrinfo::desc(code).ok_or_else(|| format!("no description of opcode {code}"))?;
                    let mut operands = Vec::new();
                    let (mut before, mut after) = (Vec::new(), Vec::new());
                    for (index, out) in desc.operands[..usize::from(desc.num_defs)].iter().enumerate() {
                        let cell = match out.reg_class {
                            CARRY | FLAGS => {
                                let cell = cells.byte();
                                let Operand::Reg(text) = &cell else { unreachable!() };
                                cells.saved.insert(text.clone(), out.reg_class == CARRY);
                                after.push(MInst::new(
                                    if out.reg_class == CARRY { spill::SAVE_CARRY } else { spill::SAVE_FLAGS },
                                    vec![cell.clone()],
                                ));
                                values.insert((node, index as u8), cell.clone());
                                operands.push(Operand::reg(if out.reg_class == CARRY { "c" } else { "p" }));
                                continue;
                            }
                            IMAG16 => cells.word(),
                            _ => cells.byte(),
                        };
                        values.insert((node, index as u8), cell.clone());
                        operands.push(cell);
                    }
                    let wanted = usize::from(desc.num_operands) - usize::from(desc.num_defs);
                    for &input in n.ops.iter() {
                        let ty = one.dag.value_type(input);
                        let plumbing = (ty == EVT::OTHER || ty == EVT::GLUE)
                            && matches!(one.dag.nodes()[input.node as usize].data, NodeData::None);
                        if plumbing || operands.len() == usize::from(desc.num_operands) {
                            continue;
                        }
                        let at = location(module, name, one, input, values, cells)?;
                        match &at {
                            // a carry read as a value (a compare of two bits)
                            // is the saved byte, 0 or 1; only a carry operand
                            // is loaded back into C
                            Operand::Reg(text)
                                if cells.saved.contains_key(text)
                                    && !(cells.saved[text]
                                        && desc.operands.get(operands.len()).is_some_and(|o| o.reg_class != CARRY)) =>
                            {
                                let carry = cells.saved[text];
                                before.push(MInst::new(
                                    if carry { spill::LOAD_CARRY } else { spill::LOAD_FLAGS },
                                    vec![at.clone()],
                                ));
                                operands.push(Operand::reg(if carry { "c" } else { "p" }));
                            }
                            _ => operands.push(at),
                        }
                    }
                    if operands.len() - usize::from(desc.num_defs) != wanted {
                        return Err(format!(
                            "opcode {code}: {} operands, {} wanted",
                            operands.len(),
                            desc.num_operands
                        ));
                    }
                    let mut all = before;
                    // A frame object in the pointer of a memory access is `rs0`
                    // plus its distance, where one `(zp),Y` offset reaches;
                    // past 255 the address is built (`eliminateFrameIndex`).
                    let at = if code == op::STZP { 0 } else { operands.len().wrapping_sub(2) };
                    let framed = (matches!(code, op::LDP8 | op::LDP16 | op::STP8 | op::STP16 | op::STZP)
                        || crate::pointer_alu::pointer_alu(code).is_some_and(|fold| !fold.indexed))
                        && n.ops
                            .iter()
                            .any(|input| one.dag.nodes()[input.node as usize].opcode == ISD::TargetFrameIndex);
                    if framed {
                        if let (Some(&Operand::FrameIndex(index)), Some(&Operand::Imm(extra))) =
                            (operands.get(at), operands.get(at + 1))
                        {
                            let distance = cells.frame.entry_offset(index) + extra;
                            let pointer = cells.word();
                            let (add, offset) =
                                if (0..=255).contains(&distance) { (0, distance) } else { (distance, 0) };
                            all.push(old_stack_pointer(cells, &pointer, add));
                            operands[at] = pointer;
                            operands[at + 1] = Operand::Imm(offset);
                        } else if let (Some(Operand::Imm(base)), Some(Operand::Imm(extra))) =
                            (operands.get(at).cloned(), operands.get(at + 1).cloned())
                        {
                            let distance = base + extra;
                            if (0..=255).contains(&distance) {
                                operands[at] = Operand::reg("rs0");
                                operands[at + 1] = Operand::Imm(distance);
                            } else {
                                let pointer = cells.word();
                                all.push(MInst::new(op::LEASP16, vec![pointer.clone(), Operand::Imm(distance)]));
                                operands[at] = pointer;
                                operands[at + 1] = Operand::Imm(0);
                            }
                        }
                    }
                    if code == op::LEASP16
                        && let Some(&Operand::FrameIndex(index)) = operands.get(1)
                    {
                        let add = cells.frame.entry_offset(index);
                        all.push(old_stack_pointer(cells, &operands[0], add));
                    } else if operands.iter().any(|operand| matches!(operand, Operand::FrameIndex(_))) {
                        return Err("a stack argument's address is used where a realigned frame cannot give it".into());
                    } else {
                        all.push(MInst::new(code, operands));
                    }
                    all.extend(after);
                    Ok(all)
                }
            }
        }
        other => Err(format!("{other:?} is not a machine node")),
    }
}

/// `to := old rs0 + add` in a realigned frame.
fn old_stack_pointer(
    cells: &Cells<'_>,
    to: &Operand,
    add: i64,
) -> MInst {
    MInst::new(spill::LEAOLD, vec![to.clone(), Operand::Imm(add), Operand::Imm(cells.frame.old_stack_pointer())])
}

/// At size the module links the runtime variant (`variant`: the texts calling
/// another entry of a routine family) with the fewest bytes, the routines it
/// links counted; the clocks break a tie (`trial::chooses_at_size`, the -Os
/// rule of every trial). A family's entries differ in their own bytes and in
/// the tails they share with other routines (`__mulsi3` jumps to `out32_st`,
/// `__mulsi3_fast` returns itself).
///
/// DEVIATE 6502-RT-VARIANT-OS (owner x87, exit 2027-03-24): the
/// pin's runtime has one entry a routine.
fn variant_chosen_at_size(
    module: &Module,
    parts: &[(&str, &Selection)],
    now: &[String],
    variant: &[String],
) -> Result<bool, String> {
    let Some((_, first)) = parts.first() else { return Ok(false) };
    let names: Vec<String> = parts.iter().map(|(name, _)| (*name).to_owned()).collect();
    let bytes = |texts: &[String]| -> Result<i64, String> {
        let mut bytes = crate::mulimage::image_bytes(&crate::mulimage::image_of_texts(&names, texts));
        for text in texts {
            bytes += i64::from(crate::timing::estimate(first.cpu, text)?.bytes);
        }
        Ok(bytes)
    };
    llrm_transforms::trial::chooses_at_size_priced(bytes(variant)? - bytes(now)?, || {
        Ok(priced(module, parts, now)?.0 as f64 - priced(module, parts, variant)?.0 as f64)
    })
}

/// The module as it stands, in estimated clocks and bytes
/// (`weights::run_cost`).
pub(crate) fn priced(
    module: &Module,
    parts: &[(&str, &Selection)],
    texts: &[String],
) -> Result<(u64, u64), String> {
    let Some((_, first)) = parts.first() else { return Ok((0, 0)) };
    let layout =
        llrm_mir::datalayout::DataLayout::parse(module.datalayout.as_deref().ok_or("a module with no datalayout")?)?;
    let names: Vec<String> = parts.iter().map(|(name, _)| (*name).to_owned()).collect();
    let weights: Vec<Vec<u64>> = names
        .iter()
        .map(|name| {
            let function = module.named(name).and_then(|id| module.global(id).function());
            function.map_or_else(Vec::new, |function| crate::weights::block_weights(module, function, &layout))
        })
        .collect();
    crate::weights::run_cost(first.cpu, &names, texts, &weights)
}

/// Whether a module at speed keeps the speed 16-bit divisions: the clocks they
/// save reach `clocks_per_byte` for each byte they add, and the share of the
/// module's clocks they save is at least `[share.speed] division16` times the
/// share of its bytes they add (the image they link).
///
/// DEVIATE 6502-DIV-16 (owner 6502, exit 2027-03-13, measured 2026-12-24 in
/// deviation-card-6502-2026-12-24): the pin's `__udivhi3` is one routine.
/// Reason: -O1 counts bytes; the compact routine is 39 bytes smaller and slower
/// a call on average (`hotdivision::saved_at_speed_16`). Measured 2026-12-01
/// against the pin's value by a switch (81 programs, 6502 product link, llc
/// 0d2de4a353): -290 B at -O1 (compound_assignment_types -152, idioms -138),
/// +4,813 clk. At -O2/-O3 the rate of 12 kept the compact routine where the
/// judge prefers the pin's, so those levels price at the judge's rate:
/// compound_assignment_types now takes the pin's routine, idioms
/// keeps the compact one (the estimate undercounts its divisions; the pin is
/// better there by 1,360 clocks + 3 B). Exit: the pin's value is no larger on
/// compound_assignment_types and idioms at -O1, and ties idioms at -O2.
fn speed_division16_pays(
    module: &Module,
    parts: &[(&str, &Selection)],
    speed: &[String],
    compact: &[String],
) -> Result<bool, String> {
    let (saved, growth, clocks, bytes) = division16_terms(module, parts, speed, compact)?;
    // a cold division repays nothing: the clocks saved over the run must reach
    // the rate every size-reducing choice of the target is made at, and
    // then the share rule holds the growth to the module
    // -O1 counts bytes and prices them at the size rate; -O2 and -O3 are
    // judged at the judge's rate (`routines.toml [judge]`)
    let rate = match parts.first() {
        Some((_, selection)) if !selection.tuning.bytes_counted => crate::routines::judge_clocks_per_byte(),
        _ => crate::alloc::Tuning::SPEED.clocks_per_byte,
    };
    let repays = saved >= growth.max(0) as u64 * u64::from(rate);
    if llrm_support::env_set("LLRM_DEBUG_TRIAL") {
        eprintln!(
            "division16 at speed: saved {saved} clk, growth {growth} B, module {clocks} clk {bytes} B, repays {repays}, share {}",
            crate::routines::speed_share_percent("division16")
        );
    }
    if llrm_support::env_set("LLRM_6502_DIV16_NOSHARE") {
        return Ok(repays);
    }
    Ok(repays
        && crate::mulimage::pays_by_share_at(
            crate::routines::speed_share_percent("division16"),
            (saved, growth),
            clocks,
            bytes,
        ))
}

/// What taking the speed 16-bit divisions (`speed` texts) instead of the
/// compact ones (`compact` texts) costs and saves: the clocks saved over the
/// run, the bytes of image it links, and the module's clocks and bytes with the
/// compact ones.
fn division16_terms(
    module: &Module,
    parts: &[(&str, &Selection)],
    speed: &[String],
    compact: &[String],
) -> Result<(u64, i64, u64, u64), String> {
    let names: Vec<String> = parts.iter().map(|(name, _)| (*name).to_owned()).collect();
    let compact_image = crate::mulimage::image_bytes(&crate::mulimage::image_of_texts(&names, compact));
    let growth = crate::mulimage::image_bytes(&crate::mulimage::image_of_texts(&names, speed)) - compact_image;
    let (clocks, code) = priced(module, parts, compact)?;
    // the program is its code and the routines it links: the growth is a share
    // of both
    let bytes = code + compact_image.max(0) as u64;
    // the priced clocks leave out the routine's own run
    let layout =
        llrm_mir::datalayout::DataLayout::parse(module.datalayout.as_deref().ok_or("a module with no datalayout")?)?;
    let weights: llrm_support::hash::HashMap<usize, Vec<u64>> = module
        .globals
        .iter()
        .enumerate()
        .filter_map(|(index, global)| match &global.kind {
            llrm_mir::module::GlobalKind::Function(function) if function.entry().is_some() => {
                Some((index, crate::weights::block_weights(module, function, &layout)))
            }
            _ => None,
        })
        .collect();
    let runs = crate::hotdivision::runs16_priced(module, &weights);
    let cpu = parts.first().map_or(crate::dagisel::hooks::Cpu::Mos6502, |(_, selection)| selection.cpu);
    let clocks = clocks + (runs * crate::hotdivision::clocks_compact_16(cpu)) as u64;
    let saved = (runs * crate::hotdivision::saved_at_speed_16(cpu)) as u64;
    Ok((saved, growth, clocks, bytes))
}
