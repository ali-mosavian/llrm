//! What the selected target says about its registers, for the allocator and
//! the passes around it.
//!
//! # How it works
//! `RegisterClasses::of` reads the target's register file and its
//! instruction forms once. From the register file: the registers a value may
//! sit in (`available`, in allocation order), the word registers an address
//! is made of (`word_bases`, `word_indexes`, `addressing`,
//! `encodable_bases`), the frame register, and the words whose low byte has
//! a register of its own (`byte_words`). From the forms' `fixed` column:
//! which operand of which form lives in which register (`requirements`),
//! such as a divide's `ax` and `dx` or a shift's `cl`.
//!
//! A pin that only tells members of a family apart (`les`, `lds`, `lfs` and
//! `lgs` take the same operands and differ in the selector) is a choice the
//! allocator makes, so it is left out. A pinned immediate is no register, and
//! a segment register is pinned only while it is a held value.
//!
//! `with_frame_free` is the same classes for a function with no frame
//! register: the frame register becomes one more general register, last to
//! be given out, and an address may be made of its word.
//!
//! # Example
//! What `RegisterClasses::of` says of the real-mode target:
//!
//! ```text
//! addressing   BX BP SI DI
//! status_word  AX
//! ```
//!
//! From unit tests `m16_registers_are_its_description` and
//! `the_status_word_is_where_the_form_table_stores_it` in `classes.rs`.
//!
//! # Used by
//! `allocate.rs`, `coalesce.rs`, `constrain.rs`, `regclass.rs`, the spiller
//! (`ssaspill.rs`), `floatalloc.rs`, `sharedstores.rs`,
//! `postralicm.rs` and `peephole.rs`. `assemble.rs` builds them per module and
//! `flow.rs` hands them to each phase beside `Segments`; no pass reads
//! another target's.

use std::collections::BTreeSet;
use std::rc::Rc;

use llrm_lir::registers::RegId;
use llrm_target::Target;
use llrm_x86::parse::Side;

use crate::backend::target::{_on_the_stack, Occurrence};
use crate::model::ir::{Loc, Operation, Semantics};
use crate::support::hash::HashMap;
use crate::support::hash::IndexMap;

type Key = (String, &'static str, usize, usize);

#[derive(Clone)]
pub struct RegisterClasses {
    /// Each form's pins, by the mnemonic, the operation and the operand counts
    /// that pick it out.
    /// By mnemonic first: asked of every instruction of a body, over and over,
    /// so no key is made of it.
    pins: crate::support::hash::HashMap<String, Vec<(&'static str, usize, usize, Vec<(Side, usize, RegId)>)>>,
    /// The registers a value may be placed in, whole, in allocation order.
    pub available: Vec<RegId>,
    /// The word registers an address is made of (`[bx+si]`): the bases, the
    /// indexes and the frame.
    pub word_bases: BTreeSet<RegId>,
    pub word_indexes: BTreeSet<RegId>,
    pub frame: RegId,
    /// Every register an address may be made of, the frame's included:
    /// `[bx+si]`, `[bp+di]`.
    pub addressing: BTreeSet<RegId>,
    /// The bases the encoding permits, the frame's included.
    pub encodable_bases: BTreeSet<RegId>,
    /// The SSE registers a `float` or `double` may be placed in, in
    /// allocation order; none where the target keeps floats on the x87 stack.
    pub xmm: Vec<RegId>,
    pub xmm_set: BTreeSet<RegId>,
    /// The words whose low byte has a register of its own.
    pub byte_words: BTreeSet<RegId>,
    /// Where the x87 status word is stored (`fnstsw`'s register).
    status_word: Option<RegId>,
    /// The register file of the target these classes are of.
    pub registers: llrm_lir::registers::Regs,
    /// The register the frame register follows in the order once it is free
    /// (`frame_follows` in the register file).
    frame_after: Option<RegId>,
    /// The pressure sets and limits of the target, where it has them.
    pub pressure: Option<(&'static llrm_target::pressure::PressureSets, Vec<u32>)>,
    /// `Target::leaf_fold_at_size`.
    pub leaf_fold_at_size: bool,
    /// `Target::splits_params_for_shrink_wrap`.
    pub splits_params_for_shrink_wrap: bool,
    /// `Target::fixed_copies_at`.
    pub fixed_copies_at: llrm_target::FixedCopiesAt,
    /// `Target::copies_in_selection_order`.
    pub copies_in_selection_order: bool,
    /// `Target::cse_keeps_compare_with_live_minuend`.
    pub cse_keeps_compare_with_live_minuend: bool,
    /// `Target::cheap_move_immediate`.
    pub cheap_move_immediate: fn(u8, i64) -> bool,
    /// `Target::cheap_move_row`.
    pub cheap_move_row: fn(&str) -> bool,
    /// `Target::symbol_lea_follows_pin`.
    pub symbol_lea_follows_pin: bool,
    /// `Target::uncheap_move_immediate_at_size`.
    pub uncheap_move_immediate_at_size: fn(u8, i64) -> bool,
    /// `Target::hoist_by_pressure`.
    pub hoist_by_pressure: bool,
    /// `Target::hoists_register_free_ops`.
    pub hoists_register_free_ops: bool,
    /// `Target::licm_large_switch`.
    pub licm_large_switch: fn(bool) -> Option<usize>,
    /// `Target::rematerializable_opcode`.
    pub rematerializable_opcode: fn(&str) -> bool,
    /// `Target::def_register_class`.
    pub def_register_class: fn(&str) -> Option<&'static str>,
}

/// `RegisterClassInfo::compute`: the registers a function keeps for its caller
/// are given out after those it may destroy, each group in the class's order
/// (`X86RegisterInfo.td`'s for x86).
pub fn put_saved_last(
    order: &mut [RegId],
    saved: impl Fn(RegId) -> bool,
) {
    order.sort_by_key(|one| saved(*one));
}

impl RegisterClasses {
    /// The target's: from the `fixed` column of its instruction forms. A pin
    /// that tells the members of a family apart (`les`, `lds`, `lfs` and
    /// `lgs` take the same operands and differ in the selector register) is
    /// a choice the allocator makes, not a requirement, and is left out.
    pub fn of(arch: &dyn Target) -> Self {
        // A form that pins nothing has no requirement to give, and the
        // description is read at every compile.
        let all = llrm_target::instr::shared(&arch.forms_text(), arch.dialect()).expect("the target's forms parse");
        let forms: Vec<&llrm_target::instr::Form> = all.iter().filter(|form| !form.fixed.is_empty()).collect();
        let operations: HashMap<&str, &'static str> =
            Operation::ALL.iter().map(|op| (op.as_str(), op.as_str())).collect();
        let mut pins: HashMap<Key, Vec<(Side, usize, RegId)>> = HashMap::default();
        for form in &forms {
            let chosen = |side: Side, index: usize, root: &str| {
                forms
                    .iter()
                    .any(
                        |other| other.operation == form.operation
                            && other.dests == form.dests
                            && other.sources == form.sources
                            && other.fixed.iter().any(|(s, i, r)| *s == side && *i == index && r != root),
                    )
            };
            let required = form
                .fixed
                .iter()
                .filter(|(side, index, root)| !chosen(*side, *index, root))
                .map(|(side, index, root)| (*side, *index, root_register(arch.registers(), root)))
                .collect();
            pins.entry((form.name.clone(), operations[form.operation.as_str()], form.dests.len(), form.sources.len()))
                .or_insert(required);
        }
        let mut by_name: crate::support::hash::HashMap<
            String,
            Vec<(&'static str, usize, usize, Vec<(Side, usize, RegId)>)>,
        > = crate::support::hash::HashMap::default();
        for ((name, operation, dests, sources), required) in pins {
            by_name.entry(name).or_default().push((operation, dests, sources, required));
        }
        let pins = by_name;
        let file = llrm_target::registers::file(&arch.registers_text()).expect("the target's registers parse");
        let named = |name: &str| {
            arch.registers().by_name(name).unwrap_or_else(|| panic!("the target names no register `{name}`"))
        };
        // The word view of each root, the first the file names: a scan of the
        // file for every root of every class was most of this function.
        let mut word_views: HashMap<&str, &str> = HashMap::default();
        for one in file.iter().filter(|one| one.bits == 16) {
            word_views.entry(one.root.as_str()).or_insert(one.name.as_str());
        }
        // The address key of a root: its 16-bit view where the file has one,
        // else the register itself (a target whose registers have no narrower
        // view addresses through the whole register).
        let word = |root: &str| word_views.get(root).map_or_else(|| named(root), |name| named(name));
        let held =
            |class: &str| llrm_target::registers::of_class(&file, class).into_iter().map(named).collect::<Vec<_>>();
        let words = |class: &str| {
            llrm_target::registers::of_class(&file, class)
                .into_iter()
                .filter(|root| !file.iter().any(|one| one.name == *root && one.is("reserved")))
                .map(word)
                .collect()
        };
        let every =
            |class: &str| llrm_target::registers::of_class(&file, class).into_iter().map(word).collect::<BTreeSet<_>>();
        let (encodable_bases, indexes) = (every("base"), every("index"));
        let addressing = encodable_bases.union(&indexes).copied().collect();
        // Scalar floats live in `xmm`, or in `fpr` where the file has no xmm.
        let xmm = Some(held("xmm")).filter(|set| !set.is_empty()).unwrap_or_else(|| held("fpr"));
        let mut classes = Self {
            pins,
            available: held("gpr"),
            word_bases: words("base"),
            word_indexes: words("index"),
            frame: arch.frame_register(),
            addressing,
            encodable_bases,
            xmm_set: xmm.iter().copied().collect(),
            xmm,
            byte_words: {
                let regs = llrm_lir::registers::Regs(arch.registers());
                regs.entries()
                    .filter(|(id, one)| one.classes & llrm_lir::registers::class::BYTE != 0 && one.root == *id)
                    .filter_map(|(id, _)| regs.view(id, 16))
                    .collect()
            },
            status_word: None,
            registers: llrm_lir::registers::Regs(arch.registers()),
            frame_after: file.iter().find(|one| one.is("frame_follows")).map(|one| named(&one.name)),
            pressure: arch.pressure(),
            leaf_fold_at_size: arch.leaf_fold_at_size(),
            splits_params_for_shrink_wrap: arch.splits_params_for_shrink_wrap(),
            fixed_copies_at: arch.fixed_copies_at(),
            copies_in_selection_order: arch.copies_in_selection_order(),
            cse_keeps_compare_with_live_minuend: arch.cse_keeps_compare_with_live_minuend(),
            cheap_move_immediate: arch.cheap_move_immediate(),
            cheap_move_row: arch.cheap_move_row(),
            symbol_lea_follows_pin: arch.symbol_lea_follows_pin(),
            uncheap_move_immediate_at_size: arch.uncheap_move_immediate_at_size(),
            hoist_by_pressure: arch.hoist_by_pressure(),
            hoists_register_free_ops: arch.hoists_register_free_ops(),
            licm_large_switch: arch.licm_large_switch(),
            rematerializable_opcode: arch.rematerializable_opcode(),
            def_register_class: arch.def_register_class(),
        };
        classes.status_word = classes.found_status_word();
        classes
    }

    /// These classes in a function that keeps `saved` (roots) for its caller:
    /// the same ones where the order has them last already.
    pub fn with_saved_last(
        self: &Rc<Self>,
        saved: &[RegId],
    ) -> Rc<Self> {
        let keeps = |one| saved.contains(&one);
        if self.available.iter().is_sorted_by_key(|one| keeps(*one)) {
            return Rc::clone(self);
        }
        let mut ordered = Self::clone(self);
        put_saved_last(&mut ordered.available, keeps);
        Rc::new(ordered)
    }

    /// These classes for a function with no frame register (LLVM's `hasFP`
    /// false): the frame register is one more general register, the last to
    /// be given out, and an address may be made of its word.
    pub fn with_frame_free(&self) -> Self {
        // The root the register file names a family by (`ebp`, whatever the
        // target calls its frame register: `rbp` in long mode).
        let whole = self.registers.root(self.frame);
        let mut free = self.clone();
        if !free.available.contains(&whole) {
            // The pin's order (`X86RegisterInfo.td`): the frame register
            // follows the register the file names, ahead of the rest.
            let at = free
                .available
                .iter()
                .position(|one| Some(*one) == self.frame_after)
                .map_or(free.available.len(), |kept| kept + 1);
            free.available.insert(at, whole);
        }
        // `computePSetLimit` without the frame pointer's reserved registers: a
        // class the frame register is in has it allocatable, and the pin's
        // registers of that class the file does not describe (`RBP`).
        if let Some((sets, limits)) = free.pressure.as_mut() {
            let allocatable =
                |name: &str| RegId::named(name).is_some_and(|reg| free.available.contains(&self.registers.root(reg)));
            for (set, limit) in limits.iter_mut().enumerate() {
                // A file that does not say what a frame pointer reserves
                // (m16's) keeps its limits.
                let Some(class) = sets.class(&sets.sets[set].largest).filter(|class| class.frame > 0) else { continue };
                let described = class
                    .visible
                    .iter()
                    .filter(|name| RegId::named(name).is_some_and(|reg| self.registers.root(reg) == whole))
                    .count() as u32;
                *limit = sets.limit_with(set, allocatable, class.frame.saturating_sub(described));
            }
        }
        let key = self.registers.view(whole, 16).unwrap_or(whole);
        free.word_bases.insert(key);
        free.word_indexes.insert(key);
        free
    }

    /// 16-bit x86's, which the tests of this crate are written for.
    #[cfg(test)]
    pub fn m16() -> std::rc::Rc<Self> {
        std::rc::Rc::new(Self::of(&llrm_x86_m16::M16))
    }

    /// The register the x87 status word is stored in (`fnstsw`'s fixed
    /// destination); the flags reach `sahf` through it.
    pub fn status_word(&self) -> Option<RegId> {
        self.status_word
    }

    fn found_status_word(&self) -> Option<RegId> {
        let regs = self.registers;
        let forms = self.pins.get("fnstsw")?;
        let (_, _, _, pins) =
            forms.iter().find(|(op, dests, sources, _)| *op == "barrier" && *dests == 1 && *sources == 0)?;
        let (_, _, register) = pins.iter().find(|(side, index, _)| matches!(side, Side::Dest) && *index == 0)?;
        // The status word is 16 bits whatever width the form pins its register
        // at.
        regs.view(regs.root(*register), 16)
    }

    /// Every operand this instruction requires in one particular register.
    ///
    /// The one place those are written down: the `fixed` column of the form
    /// that takes this instruction's operands; `reads` and `writes` read it
    /// too. An operand that is an immediate is no register: a shift's count
    /// or an `in`'s port written as one pins nothing, and a segment
    /// register is pinned only while it is a held value, a placed one being
    /// where it is.
    pub fn requirements(
        &self,
        what: &Semantics,
    ) -> IndexMap<Occurrence, RegId> {
        let regs = self.registers;
        let mut out = IndexMap::default();
        if _on_the_stack(regs, what) {
            return out;
        }
        let Some(name) = what.name.as_deref() else { return out };
        let operation = what.op.as_str();
        let Some(pins) = self
            .pins
            .get(name)
            .and_then(|forms| {
                forms.iter().find(|(op, dests, sources, _)| {
                    *op == operation && *dests == what.dests.len() && *sources == what.sources.len()
                })
            })
            .map(|(_, _, _, pins)| pins)
        else {
            return out;
        };
        for (side, index, register) in pins {
            let places = match side {
                Side::Dest => &what.dests,
                Side::Source => &what.sources,
            };
            let pinned = match &places[*index] {
                Loc::Imm(_) => false,
                Loc::Held(_) => true,
                _ => !self.registers.is_segment(*register),
            };
            if pinned {
                out.insert(Occurrence::new(if *side == Side::Dest { "dest" } else { "source" }, *index), *register);
            }
        }
        out
    }
}

/// The register a form's `fixed` column names by its root: `ax` is EAX, and a
/// register with no wider one (`es`) is itself.
fn root_register(
    registers: &llrm_lir::registers::Info,
    root: &str,
) -> RegId {
    registers.by_name(root).unwrap_or_else(|| panic!("the target names no register `{root}`")).full_register32()
}

#[cfg(test)]
mod tests {
    /// A fixed root names its full register, found from the register, not a
    /// table of x86 names: `ax` is EAX, `es` stays ES.
    #[test]
    fn test_a_root_names_its_full_register() {
        for (root, full) in
            [("ax", RegId::EAX), ("sp", RegId::ESP), ("bp", RegId::EBP), ("es", RegId::ES), ("gs", RegId::GS)]
        {
            assert_eq!(root_register(llrm_target::Target::registers(&llrm_x86_m16::M16), root), full, "{root}");
        }
    }

    use super::*;

    /// QB m64 Os grew +37 B (+140 B with the pin's parameter order) against
    /// the tip with the fixed-register copies made after the coalescer, a
    /// `voice` of synth.c +178 B: x86-64 makes them after the scheduler, as the
    /// tip did.
    #[test]
    fn test_x86_64_makes_its_fixed_copies_after_the_scheduler() {
        use llrm_target::FixedCopiesAt::{AfterCoalescer, AfterScheduler};
        assert_eq!(RegisterClasses::of(&llrm_x86_m64::M64).fixed_copies_at, AfterScheduler);
        assert_eq!(RegisterClasses::of(&llrm_x86_m32::M32).fixed_copies_at, AfterCoalescer);
        assert_eq!(RegisterClasses::of(&llrm_x86_m16::M16).fixed_copies_at, AfterCoalescer);
    }

    /// What `registers.regs` says of m16 is what the allocator's statics and
    /// `llrm_x86_m16`'s constants say.
    /// The x87 status word's register is the `fnstsw` form's fixed destination.
    #[test]
    fn the_status_word_is_where_the_form_table_stores_it() {
        assert_eq!(RegisterClasses::of(&llrm_x86_m16::M16).status_word(), Some(RegId::AX));
    }

    /// The class table read the forms a second time after the DAG tables had
    /// read them (0.6 M Ir at start-up): the classes of one target, asked
    /// twice, read its forms at most once.
    #[test]
    fn test_the_class_table_reads_the_forms_once() {
        let before = llrm_target::instr::parsed();
        let (first, second) = (RegisterClasses::of(&llrm_x86_m64::M64), RegisterClasses::of(&llrm_x86_m64::M64));
        assert_eq!(first.status_word(), second.status_word());
        assert!(llrm_target::instr::parsed() - before <= 1, "the forms were read twice");
    }

    /// The order was the file's whatever the convention kept. A Watcom
    /// function, which keeps BX, SI and DI, is given BX first (DEVIATE
    /// M16-BX-FIRST).
    #[test]
    fn the_registers_a_convention_keeps_are_given_out_last() {
        use llrm_target::Target;
        let classes = Rc::new(RegisterClasses::of(&llrm_x86_m16::M16));
        let order = |convention: &str| {
            let one = llrm_x86_m16::M16.calling().named(convention).expect("a convention of m16");
            let kept: Vec<RegId> = llrm_x86_m16::M16
                .convention_callee_saved(one)
                .iter()
                .map(|(whole, _)| classes.registers.root(*whole))
                .collect();
            classes.with_saved_last(&kept).available.clone()
        };
        use RegId as R;
        assert_eq!(order("cdecl16"), [R::EAX, R::ECX, R::EDX, R::EBX, R::ESI, R::EDI]);
        assert_eq!(order("watcall16"), order("cdecl16"));
        assert_eq!(
            classes.with_saved_last(&[R::EAX, R::EBX]).available,
            [R::ECX, R::EDX, R::ESI, R::EDI, R::EAX, R::EBX]
        );
    }

    /// Every function compiled copied the classes, forms and all, to put in
    /// order what was in order.
    #[test]
    fn classes_with_the_kept_registers_last_already_are_not_copied() {
        let classes = Rc::new(RegisterClasses::of(&llrm_x86_m16::M16));
        assert!(Rc::ptr_eq(&classes, &classes.with_saved_last(&[RegId::EBX, RegId::ESI, RegId::EDI])));
        assert!(!Rc::ptr_eq(&classes, &classes.with_saved_last(&[RegId::EAX])));
    }

    #[test]
    fn m16_registers_are_its_description() {
        let classes = RegisterClasses::of(&llrm_x86_m16::M16);
        assert_eq!(classes.available, llrm_x86_m16::GENERAL);
        assert_eq!(classes.word_bases, llrm_x86_m16::word_bases().into_iter().collect());
        assert_eq!(classes.word_indexes, llrm_x86::addressing16::INDEXES.into_iter().collect());
        assert_eq!(classes.frame, llrm_x86_m16::FRAME);
        assert_eq!(classes.encodable_bases, llrm_x86::addressing16::BASES.into_iter().collect());
        assert_eq!(classes.addressing, [RegId::BX, RegId::BP, RegId::SI, RegId::DI].into_iter().collect());
    }

    /// The address keys (and registers) are now read from the target's own
    /// file, with the root itself where it has no 16-bit view. On every x86
    /// target they must be what x86's name table and word views gave: the
    /// word of each `base`/`index` root, and the frame's word once it is free.
    #[test]
    fn test_x86_address_keys_are_the_word_views_the_name_table_gave() {
        fn old(arch: &dyn Target) -> (Vec<RegId>, BTreeSet<RegId>, BTreeSet<RegId>) {
            let file = llrm_target::registers::file(&arch.registers_text()).unwrap();
            let named = |name: &str| RegId::named(name).unwrap();
            let word = |root: &str| {
                let one = file.iter().find(|one| one.bits == 16 && one.root == root).expect("a word view");
                named(&one.name)
            };
            let every = |class| llrm_target::registers::of_class(&file, class).into_iter().map(word).collect();
            let gpr = llrm_target::registers::of_class(&file, "gpr").into_iter().map(named).collect();
            (gpr, every("base"), every("index"))
        }
        let targets: [&dyn Target; 3] = [&llrm_x86_m16::M16, &llrm_x86_m32::M32, &llrm_x86_m64::M64];
        for arch in targets {
            let classes = RegisterClasses::of(arch);
            let (gpr, bases, indexes) = old(arch);
            assert_eq!((classes.available.clone(), classes.encodable_bases.clone()), (gpr, bases), "{}", arch.name());
            assert_eq!(
                classes.addressing,
                classes.encodable_bases.union(&indexes).copied().collect(),
                "{}",
                arch.name()
            );
            let free = classes.with_frame_free();
            let whole = classes.registers.root(classes.frame);
            let word = llrm_x86::registers::word_of(whole);
            assert!(word.is_some(), "{}: the frame has a word", arch.name());
            let word = word.unwrap();
            // The old sets plus the frame's word, exactly.
            let (mut bases, mut indexes) = (classes.word_bases.clone(), classes.word_indexes.clone());
            bases.insert(word);
            indexes.insert(word);
            assert_eq!((free.word_bases, free.word_indexes), (bases, indexes), "{}", arch.name());
        }
    }

    /// A function with no frame pointer has `EBP` and `RBP` unreserved in the
    /// pin's `computePSetLimit`: the GR16 set (limit 66, less the class's
    /// reserved registers) is 10 with one and 14 without (the pin's
    /// `-debug-only=machine-scheduler`: `GR16 Limit 14`, and 10 with
    /// `-frame-pointer=all`). The limits stayed a frame pointer's, so the
    /// pre-RA scheduler saw excess pressure the pin does not and reordered
    /// the handlers of QuickrBasic's `exec_loop`.
    #[test]
    fn test_m32_without_a_frame_pointer_has_the_pins_pressure_limits() {
        let classes = RegisterClasses::of(&llrm_x86_m32::M32);
        let limit = |classes: &RegisterClasses, name: &str| {
            let (sets, limits) = classes.pressure.as_ref().expect("m32 has pressure sets");
            limits[sets.sets.iter().position(|set| set.name == name).expect("the set")]
        };
        let free = classes.with_frame_free();
        assert_eq!(limit(&classes, "GR16"), 10);
        assert_eq!(limit(&free, "GR16"), 14);
        // The 8-bit sets: `BPL` is reserved in 32-bit mode with or without a
        // frame pointer.
        assert_eq!(limit(&classes, "GR8"), limit(&free, "GR8"));
        // `computePSetLimit` of a class with no allocatable register is its raw
        // limit; with `EBP` it is the raw limit less the weight of
        // `ESP`.
        assert_eq!(limit(&classes, "GR32_BPSP"), 6);
        assert_eq!(limit(&free, "GR32_BPSP"), 4);
    }

    /// `is_encodable` puts a spill cell through the target's own frame register
    /// when that register is wider than 16 bits: m16 must keep the abstract
    /// one.
    #[test]
    fn only_m16_has_a_sixteen_bit_frame_register() {
        let wide = |classes: &RegisterClasses| classes.registers.width_of(classes.frame).is_some_and(|width| width > 2);
        assert!(!wide(&RegisterClasses::of(&llrm_x86_m16::M16)));
        assert!(wide(&RegisterClasses::of(&llrm_x86_m32::M32)));
        assert!(wide(&RegisterClasses::of(&llrm_x86_m64::M64)));
    }
}

#[cfg(test)]
mod cost_tests {
    use super::*;

    /// The register classes of a target are made at every compile; each root's
    /// word view was a scan of the register file and the xmm class was made
    /// twice. Measured in allocations, which follow the work.
    #[test]
    fn test_the_register_classes_of_a_target_are_made_from_one_pass_over_its_file() {
        let (_, made) = llrm_support::alloc_count::counted(|| RegisterClasses::of(&llrm_x86_m64::M64));
        assert!(made < 9000, "{made} allocations (9,771 before)");
    }
}
