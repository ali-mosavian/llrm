//! Where a module's data goes: the segments its frontend put each object
//! in, the rest in the default data segment.

use std::collections::BTreeSet;

use llrm_mir::{GlobalId, GlobalKind, Linkage, Module};
use llrm_support::hash::IndexMap;

use crate::backend::{constpool, dataorder, globals, masm};
use crate::hir::model;
use crate::objectfile::module::Space;
use crate::support::hash::HashMap;

/// A module's data objects by segment, in the order they come, each by its
/// global's name, which the pipeline keeps where it keeps the global; and
/// the segments holding far objects, which stay out of the data group.
pub struct Placed {
    segments: Vec<(String, Vec<String>)>,
    private: BTreeSet<String>,
}

impl Placed {
    /// `hir`'s placement, `data` its objects' globals in `module`.
    pub fn of(
        module: &Module,
        hir: &model::Module,
        data: &HashMap<i64, GlobalId>,
    ) -> Self {
        let mut segments: Vec<(String, Vec<String>)> = Vec::new();
        for object in &hir.data {
            let (Some(segment), Some(name)) =
                (&object.segment, data.get(&object.id).and_then(|&id| module.global(id).name.owned()))
            else {
                continue;
            };
            match segments.iter_mut().find(|(one, _)| one == segment) {
                Some((_, names)) => names.push(name),
                None => segments.push((segment.clone(), vec![name])),
            }
        }
        let far =
            hir.data.iter().filter(|one| matches!(
                one.address,
                model::AddressKind::Far | model::AddressKind::Huge
            ));
        Self { segments, private: far.filter_map(|one| one.segment.clone()).collect() }
    }

    /// `built`'s data laid out: the default segment first, then each placed
    /// one; the compiler's constants in `constants`, else the default. Each
    /// variable aligned as `AsmPrinter::getGVAlignment` says
    /// (`globals::alignment`), public where external; each declared one
    /// an extern, near where it is in `data_space`.
    pub fn lay_out(
        &self,
        built: &mut masm::Module,
        module: &Module,
        data_space: u32,
        constants: Option<&str>,
        bracketed: &[String],
        far_bss: bool,
        bss_begin: bool,
        segment_bytes: Option<usize>,
        size: bool,
    ) -> Result<(), String> {
        // Assembly's far segment, if any, is laid out again below with the
        // rest.
        let (default, items) = built.data.drain(..).next().ok_or("an assembled module without its data segment")?;
        built.private.clear();
        // What assembly adds to the globals' data, wherever its order put it
        // (at -Os the pool goes among the variables): its constant pool
        // and jump tables. The globals are laid out again below.
        let mut pool: Vec<dataorder::Item> =
            objects(items).into_iter().filter_map(|object| pool_item(object, size)).collect();
        let placed: BTreeSet<&str> = self.segments.iter().flat_map(|(_, names)| names).map(String::as_str).collect();
        let mut unplaced = Vec::new();
        for (at, global) in module.globals.iter().enumerate() {
            let GlobalKind::Variable(variable) = &global.kind else { continue };
            if variable.initializer.is_none() {
                let size = if global.address_space == data_space { "byte" } else { "far-byte" };
                built.externs.push((built.names[&(Space::External, at as i64)].clone(), size.to_owned()));
            } else if !global.name.as_deref().is_some_and(|name| placed.contains(name)) {
                unplaced.push(GlobalId(at as u32));
            }
        }
        built.externs.sort();
        let mut segments = vec![(default, unplaced)];
        for (segment, names) in &self.segments {
            segments.push((segment.clone(), names.iter().filter_map(|name| module.named(name)).collect()));
        }
        let layout = module.datalayout.as_deref().and_then(|text| llrm_mir::datalayout::DataLayout::parse(text).ok());
        let mut bss: Vec<(String, Vec<GlobalId>)> = Vec::new();
        let in_code: BTreeSet<String> = built
            .code_data
            .values()
            .flat_map(|datums| crate::backend::codetables::labels(datums))
            .map(str::to_owned)
            .collect();
        for (number, (segment, members)) in segments.into_iter().enumerate() {
            // Segment 0 is the default; the others a frontend named, which
            // LLVM would call a section: a stated alignment is kept exactly.
            let placed_here = number != 0;
            // What the image need not store (`stored_zero`): an object of zeros
            // in far data, where the start-up zeroes far
            // uninitialised data, in a segment of its own beside its segment.
            let (zero, members): (Vec<GlobalId>, Vec<GlobalId>) = if far_bss && self.private.contains(&segment) {
                members.into_iter().partition(|&global| stored_zero(module, global, &built.names))
            } else {
                (Vec::new(), members)
            };
            if !zero.is_empty() {
                bss.push((format!("{segment}_BSS"), zero));
            }
            // The default segment is laid down widest first at -Os
            // (`dataorder`), the pool with it unless it has a segment of its
            // own.
            let mut laid = Vec::new();
            for global in members {
                let GlobalKind::Variable(variable) = &module.global(global).kind else { continue };
                // A table assembly put in the code of its reader stays there.
                if in_code.contains(built.names[&(globals::space(module, global), i64::from(global.0))].as_str()) {
                    continue;
                }
                let alignment = |place| {
                    crate::backend::globals::alignment(
                        module,
                        layout.as_ref(),
                        variable,
                        placed_here,
                        segment_bytes.is_some(),
                        place,
                    )
                };
                let mut datums: Vec<masm::Datum> =
                    alignment(llrm_mir::datalayout::Placement::bss(uninitialized(&segment)))
                        .map(|to| masm::Datum::Align(masm::Align { to }))
                        .into_iter()
                        .collect();
                for datum in globals::datums(module, global, &built.names)? {
                    datums.push(match datum {
                        masm::Datum::Bytes(bytes) if uninitialized(&segment) => {
                            masm::Datum::Fill(masm::Fill { size: bytes.len() as i64, byte: None })
                        }
                        datum => datum,
                    });
                }
                // `zero_to_bss` moves it after this, as it does from
                // assembly's.
                let zeros = number == 0
                    && !variable.constant
                    && module.global(global).address_space == data_space
                    && stored_zero(module, global, &built.names);
                let if_free = alignment(llrm_mir::datalayout::Placement::Unstored).unwrap_or(1);
                laid.push(dataorder::Item { datums, comdat: None, zeros, if_free });
                if module.global(global).linkage == Linkage::External {
                    built.publics.push(built.names[&(globals::space(module, global), i64::from(global.0))].clone());
                }
            }
            if number == 0 && constants.is_none() {
                laid.append(&mut pool);
            }
            let items = if number == 0 {
                dataorder::laid_down(laid, size).0
            } else {
                laid.into_iter().flat_map(|one| one.datums).collect()
            };
            // An object past 64K runs on through further segments, each a full
            // 64K and paragraph aligned, which the linker lays end
            // to end: the segment value of a huge pointer's next
            // 64K is this one's plus 0x1000.
            let parts = split(items, &segment, segment_bytes)?;
            for (at, part) in parts.into_iter().enumerate() {
                if at == 0 {
                    built.data.push((segment.clone(), part));
                } else {
                    let name = format!("{segment}_{at}");
                    built.private.insert(name.clone());
                    built.data.push((name, part));
                }
            }
        }
        for (segment, objects) in bss {
            let mut items = Vec::new();
            for global in objects {
                if let GlobalKind::Variable(variable) = &module.global(global).kind
                    && let Some(to) = crate::backend::globals::alignment(
                        module,
                        layout.as_ref(),
                        variable,
                        true,
                        segment_bytes.is_some(),
                        llrm_mir::datalayout::Placement::Unstored,
                    )
                {
                    items.push(masm::Datum::Align(masm::Align { to }));
                }
                let size = globals::datums(module, global, &built.names)?
                    .iter()
                    .map(|one| match one {
                        masm::Datum::Bytes(bytes) => bytes.len(),
                        _ => 0,
                    })
                    .sum::<usize>();
                items.push(masm::Datum::Label(masm::Label {
                    name: built.names[&(Space::Segment, i64::from(global.0))].clone(),
                }));
                items.push(masm::Datum::Fill(masm::Fill { size: size as i64, byte: None }));
                if module.global(global).linkage == Linkage::External {
                    built.publics.push(built.names[&(globals::space(module, global), i64::from(global.0))].clone());
                }
            }
            for (at, part) in split(items, &segment, segment_bytes)?.into_iter().enumerate() {
                let name = if at == 0 { segment.clone() } else { format!("{segment}_{at}") };
                built.private.insert(name.clone());
                built.far_bss.insert(name.clone());
                built.data.push((name, part));
            }
        }
        // The rule of the llc path, `getKindForGlobal`: a variable of zeros in
        // the data space is uninitialised data (a frontend's `[0] * N`
        // is `zeroinitializer` all the same).
        // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/TargetLoweringObjectFile.cpp#L246-L285
        zero_to_bss(built, module, data_space, false, segment_bytes.is_some());
        if let Some(segment) = constants
            && !pool.is_empty()
        {
            built.data.push((segment.to_owned(), dataorder::laid_down(pool, size).0));
        }
        // The first segment of the near uninitialised data, empty, ahead of it
        // in this object: whichever object the linker meets first, `BSSB` is
        // before every `_BSS`.
        if bss_begin && let Some(at) = built.data.iter().position(|(segment, _)| segment == "_BSS") {
            built.data.insert(at, ("BSSB".to_owned(), Vec::new()));
        }
        // A segment a linker lays out between two markers, the markers declared
        // around it in every object that has it.
        for bracket in bracketed {
            let [begin, middle, end] = bracket.split(':').collect::<Vec<_>>()[..] else { continue };
            if let Some(at) = built.data.iter().position(|(segment, _)| segment == middle) {
                for (name, place) in [(end, at + 1), (begin, at)] {
                    if !built.data.iter().any(|(segment, _)| segment == name) {
                        built.data.insert(place, (name.to_owned(), Vec::new()));
                    }
                }
            }
        }
        built.private.extend(self.private.iter().cloned());
        Ok(())
    }
}

/// A module read from LLVM IR names no segments, so its data is all `_DATA`:
/// the variables of zeros that `getKindForGlobal` makes BSS move to `_BSS` (the
/// rest of `built` stays as assembled), with `BSSB` ahead of it where
/// `bss_begin`. A constant of zeros stays where it is.
pub fn zero_to_bss(
    built: &mut masm::Module,
    module: &Module,
    data_space: u32,
    bss_begin: bool,
    pack: bool,
) {
    let mut bss = zeros_out(built, module, 0, pack, |space| space == data_space);
    if bss.is_empty() {
        return;
    }
    // A COMDAT's extent indexes `bss` by position: it stays in the order it was
    // made.
    if pack && !built.comdats.values().any(|one| matches!(&one.extent, Some((segment, _)) if segment == "_BSS")) {
        bss = packed(bss);
    }
    // A frontend's own `_BSS` (a variable it declared there) takes them too:
    // one segment.
    if let Some(at) = built.data.iter().position(|(segment, _)| segment == "_BSS") {
        built.data[at].1.extend(bss);
        return;
    }
    if bss_begin {
        built.data.push(("BSSB".to_owned(), Vec::new()));
    }
    built.data.push(("_BSS".to_owned(), bss));
}

/// `items` cut into objects: an optional `align`, a label, and what follows
/// up to the next of either.
fn objects(items: Vec<masm::Datum>) -> Vec<Vec<masm::Datum>> {
    use masm::Datum;
    let mut parts: Vec<Vec<Datum>> = Vec::new();
    for datum in items {
        match (&datum, parts.last()) {
            (Datum::Label(_) | Datum::Object(_), Some(last)) if matches!(last.as_slice(), [Datum::Align(_)]) => {}
            (Datum::Align(_) | Datum::Label(_) | Datum::Object(_), _) | (_, None) => parts.push(Vec::new()),
            _ => {}
        }
        parts.last_mut().expect("pushed above").push(datum);
    }
    parts
}

/// An object of assembly's own (`constpool::is_pool`) as the segment lays it
/// down again: a constant by the pool's own rule (`constpool::entry`), whose
/// `align` assembly decided at an offset it no longer has; a jump table as it
/// is. None for a global's, which is laid out again from the module.
fn pool_item(
    object: Vec<masm::Datum>,
    size: bool,
) -> Option<dataorder::Item> {
    use masm::Datum;
    let name = object
        .iter()
        .find_map(
            |one| match one {
                Datum::Label(label) | Datum::Object(label) => Some(label.name.clone()),
                _ => None,
            },
        )?;
    if !constpool::is_pool(&name) {
        return None;
    }
    if let [.., Datum::Label(_), Datum::Bytes(bytes)] = object.as_slice()
        && name.starts_with("$K")
    {
        return Some(constpool::entry(name, bytes.clone(), size));
    }
    Some(dataorder::Item { datums: object, comdat: None, zeros: false, if_free: 1 })
}

/// `objects` (an optional `align`, a label, a fill each) by decreasing
/// alignment, the ones whose size is not a multiple of it last in their class,
/// so no `align` pads: GNU ld's `--sort-common` (descending). The sort is
/// stable.
fn packed(objects: Vec<masm::Datum>) -> Vec<masm::Datum> {
    use masm::Datum;
    let mut parts = self::objects(objects);
    let key = |part: &Vec<Datum>| {
        let align =
            part.iter().find_map(|one| if let Datum::Align(masm::Align { to }) = one { Some(*to) } else { None });
        let size: i64 =
            part.iter().map(|one| if let Datum::Fill(masm::Fill { size, .. }) = one { *size } else { 0 }).sum();
        let align = align.unwrap_or(1);
        (std::cmp::Reverse(align), size % align != 0)
    };
    parts.sort_by_key(key);
    parts.into_iter().flatten().collect()
}

/// Under `far_bss` the far variables of zeros move out of the far data segment
/// (`<code>_FARDATA`) to one beside it that the object stores no bytes for, as
/// `lay_out` does for a frontend's far variables, and a huge object's pieces
/// of zeros become FAR_BSS where they are: the start-up zeroes far
/// uninitialised data.
pub fn zero_far_to_bss(
    built: &mut masm::Module,
    module: &Module,
) {
    huge_zero_pieces(built, 1);
    let Some(at) = built.data.iter().position(|(name, _)| name.ends_with("_FARDATA")) else { return };
    let bss = zeros_out(built, module, at, true, |space| space == crate::backend::assemble::FAR_SPACE);
    if bss.is_empty() {
        return;
    }
    let name = format!("{}_BSS", built.data[at].0);
    built.private.insert(name.clone());
    built.far_bss.insert(name.clone());
    built.data.push((name, bss));
}

/// A huge object's 64K pieces, each a segment of its own, of `least` bytes or
/// more and wholly zero, made FAR_BSS where they are: their names and sizes.
fn huge_zero_pieces(
    built: &mut masm::Module,
    least: i64,
) -> Vec<(String, i64)> {
    let mut zeroed = Vec::new();
    for (name, items) in built.data.iter_mut() {
        if !built.private.contains(name) || !name.contains("_FARDATA_") || !name.contains('$') {
            continue;
        }
        let all_zero = items
            .iter()
            .all(
                |one| match one {
                    masm::Datum::Align(_) | masm::Datum::Label(_) | masm::Datum::Object(_) => true,
                    masm::Datum::Bytes(bytes) => bytes.iter().all(|byte| *byte == 0),
                    masm::Datum::Fill(fill) => fill.byte.is_none_or(|byte| byte == 0),
                    _ => false,
                },
            );
        let size = masm::data_size(items, 0);
        if !all_zero || size < least {
            continue;
        }
        for one in items.iter_mut() {
            if let masm::Datum::Bytes(bytes) = one {
                *one = masm::Datum::Fill(masm::Fill { size: bytes.len() as i64, byte: None });
            }
        }
        built.far_bss.insert(name.clone());
        zeroed.push((name.clone(), size));
    }
    zeroed
}

/// Bytes of code and table one segment's zeroing costs under `far_bss_init`:
/// the routine (27, 28 for an odd size, with its frame) and its entry in the
/// initializer table (6). A segment of fewer zeros than this is stored as it
/// is.
const ZEROING_BYTES: i64 = 34;

/// Where the start-up leaves FAR_BSS as DOS found it but the runtime runs a
/// table of initializers before `main` (Open Watcom's `XI`, `rt_init` in
/// `bld/watcom/h/rtinit.h`): the far variables of zeros, which the image would
/// store, go to FAR_BSS segments, and each is zeroed by a routine that its
/// own entry in the object's `XI` calls. Only a segment of more zeros than
/// the routine and the entry weigh is moved (`ZEROING_BYTES`), so an object
/// with little far zero data keeps it stored and no object grows.
pub fn zero_far_with_init(
    built: &mut masm::Module,
    module: &Module,
) {
    let Some(registers) = built.procedures.first().map(|one| one.registers.clone()) else { return };
    let mut zeroed: Vec<(String, i64)> = Vec::new();
    let far_segment = built.data.iter().position(|(name, _)| name.ends_with("_FARDATA"));
    if let Some(at) = far_segment {
        let (items, comdats) = (built.data[at].1.clone(), built.comdats.clone());
        let bss = zeros_out(built, module, at, true, |space| space == crate::backend::assemble::FAR_SPACE);
        let size = masm::data_size(&bss, 0);
        if size > ZEROING_BYTES {
            let name = format!("{}_BSS", built.data[at].0);
            built.private.insert(name.clone());
            built.far_bss.insert(name.clone());
            built.data.push((name.clone(), bss));
            zeroed.push((name, size));
        } else {
            built.data[at].1 = items;
            built.comdats = comdats;
        }
    }
    zeroed.extend(huge_zero_pieces(built, ZEROING_BYTES + 1));
    if zeroed.is_empty() {
        return;
    }
    let mut table: Vec<masm::Datum> = Vec::new();
    for (segment, size) in zeroed {
        let routine = format!("$ZFB${segment}");
        // The routine loads the segment's base through a label at its start:
        // a segment is no symbol, and a huge object's later pieces hold none.
        let start = format!("$FB${segment}");
        if let Some((_, items)) = built.data.iter_mut().find(|(name, _)| *name == segment) {
            items.insert(0, masm::Datum::Label(masm::Label { name: start.clone() }));
        }
        // push es; push di; push cx; mov ax, SEG; mov es, ax; mov di, OFFSET;
        // xor ax, ax; mov cx, size / 2; cld; rep stosw; [stosb]; pop
        // cx; pop di; pop es (the frame and the return are the
        // procedure's). `__InitRtns` keeps its priority limit in cx and
        // its cursor in si/di across the call: all are preserved.
        // The label's frame is shared among the FAR_BSS segments, so its offset
        // is not zero: starting at the frame's base left the last bytes
        // unzeroed.
        let words = (size / 2) as u16;
        let mut code = vec![masm::InlinePart::Bytes(vec![0x06, 0x57, 0x51, 0xB8])];
        code.push(masm::InlinePart::Fixup("segment".into(), start.clone(), 0));
        code.push(masm::InlinePart::Bytes(vec![0x8E, 0xC0, 0xBF]));
        code.push(masm::InlinePart::Fixup("offset".into(), start, 0));
        let mut rest = vec![0x31, 0xC0, 0xB9];
        rest.extend(words.to_le_bytes());
        rest.extend([0xFC, 0xF3, 0xAB]);
        if size % 2 == 1 {
            rest.push(0xAA);
        }
        rest.extend([0x59, 0x5F, 0x07]);
        code.push(masm::InlinePart::Bytes(rest));
        built.procedures.push(inline_procedure(&routine, code, registers.clone(), built.registers.clone(), true));
        // `rt_init`: far routine (1), priority 1 (runs before the others), the
        // routine's offset and selector words.
        table.push(masm::Datum::Bytes(vec![1, 1]));
        table.push(masm::Datum::Pointer(masm::Pointer { name: routine, offset: 0, far: true, bytes: 4 }));
    }
    match built.data.iter_mut().find(|(name, _)| name == "XI") {
        Some((_, items)) => items.extend(table),
        None => built.data.push(("XI".to_owned(), table)),
    }
}

/// A procedure that is its inline `code` alone: no instruction of its own.
pub fn inline_procedure(
    name: &str,
    code: Vec<masm::InlinePart>,
    registers: llrm_target::FrameRegisters,
    regs: llrm_lir::registers::Regs,
    far: bool,
) -> masm::Procedure {
    use crate::model::ir::{Operation, Semantics};
    use crate::model::lir;
    let what = Semantics { name: Some(name.into()), ..Semantics::new(Operation::Call) };
    let instruction = lir::Insn::new(1, None, Some(what), vec![], vec![]);
    let leave = lir::Insn::new(2, None, Some(Semantics::new(Operation::Return)), vec![], vec![]);
    let mut body = lir::LirBody::new(
        name,
        1,
        vec![lir::LirBlock::new(1, vec![std::sync::Arc::new(instruction), std::sync::Arc::new(leave)]).into()],
        Default::default(),
        Default::default(),
    );
    body.registers = Some(regs);
    masm::Procedure {
        name: name.into(),
        public: false,
        far,
        body,
        reserve: 0,
        callees: crate::support::hash::IndexMap::from_iter([(
            1,
            masm::Callee {
                name: format!("${name}"),
                far: false,
                pops: 0,
                code: Some(code),
                frame_free: false,
                tail: false,
            },
        )]),
        interrupt: None,
        size: false,
        entry: 0,
        stack_check: None,
        probe_stack: None,
        unwind: true,
        registers,
    }
}

/// The objects of zeros of `module`'s variables in address space `wanted`,
/// taken out of segment `at` of `built` and returned as labels with fills.
fn zeros_out(
    built: &mut masm::Module,
    module: &Module,
    at: usize,
    segmented: bool,
    wanted: impl Fn(u32) -> bool,
) -> Vec<masm::Datum> {
    let layout = module.datalayout.as_deref().and_then(|text| llrm_mir::datalayout::DataLayout::parse(text).ok());
    let mut bss: Vec<masm::Datum> = Vec::new();
    for (index, global) in module.globals.iter().enumerate() {
        let GlobalKind::Variable(variable) = &global.kind else { continue };
        let id = GlobalId(index as u32);
        if variable.initializer.is_none() || variable.constant || !wanted(global.address_space) {
            continue;
        }
        // A variable nothing emitted has no label, and no data to move.
        let Some(label) = built.names.get(&(Space::Segment, index as i64)).cloned() else { continue };
        if !stored_zero(module, id, &built.names) {
            continue;
        }
        let items = &mut built.data[at].1;
        let Some(first) = items.iter().position(|one| matches!(one, masm::Datum::Label(l) if l.name == label)) else {
            continue;
        };
        let start = if first > 0 && matches!(items[first - 1], masm::Datum::Align(_)) { first - 1 } else { first };
        let mut end = first + 1;
        let mut size = 0;
        while let Some(masm::Datum::Bytes(bytes)) = items.get(end) {
            size += bytes.len();
            end += 1;
        }
        let object: Vec<masm::Datum> = items.drain(start..end).collect();
        let (from, removed) = (start, end - start);
        let segment = built.data[at].0.clone();
        let moved_to = bss.len();
        // Its alignment is decided again where padding costs no byte.
        let in_section = global.name.as_deref().is_some_and(|name| module.sections.contains_key(name));
        if let Some(to) = globals::alignment(
            module,
            layout.as_ref(),
            variable,
            in_section,
            segmented,
            llrm_mir::datalayout::Placement::Unstored,
        ) {
            bss.push(masm::Datum::Align(masm::Align { to }));
        }
        bss.extend(object.into_iter().filter(|one| matches!(one, masm::Datum::Label(_))));
        bss.push(masm::Datum::Fill(masm::Fill { size: size as i64, byte: None }));
        // A COMDAT records where its items are: the ones after the moved items
        // shift down, and the moved ones are now in `_BSS`.
        for (symbol, comdat) in built.comdats.iter_mut() {
            let Some((in_segment, range)) = &mut comdat.extent else { continue };
            if *symbol == label {
                *comdat.extent.as_mut().expect("matched above") = ("_BSS".to_owned(), moved_to..bss.len());
            } else if *in_segment == segment && range.start >= from + removed {
                range.start -= removed;
                range.end -= removed;
            }
        }
    }
    bss
}

/// What one segment can hold: a 16-bit offset's range.
/// `items` cut into segments of at most `limit` bytes (64K where segments are),
/// each but the last full. Only the one object a huge segment holds may be cut:
/// it is alone, so its bytes start at offset 0.
fn split(
    items: Vec<masm::Datum>,
    segment: &str,
    limit: Option<usize>,
) -> Result<Vec<Vec<masm::Datum>>, String> {
    use masm::Datum;
    let limit = limit.unwrap_or(usize::MAX / 2);
    let mut parts: Vec<Vec<Datum>> = vec![Vec::new()];
    let mut used = 0;
    let mut total = 0;
    let mut objects = 0;
    for datum in items {
        if matches!(datum, Datum::Label(_) | Datum::Object(_)) {
            objects += 1;
        }
        // What is left of a datum to place, as bytes or fill, may be cut
        // anywhere.
        let (mut rest, make): (usize, Box<dyn Fn(usize, usize) -> Datum>) = match datum {
            Datum::Bytes(bytes) => {
                let whole = bytes.clone();
                (bytes.len(), Box::new(move |from, to| Datum::Bytes(whole[from..to].to_vec())))
            }
            Datum::Fill(masm::Fill { size, byte }) => {
                (size as usize, Box::new(move |from, to| Datum::Fill(masm::Fill { size: (to - from) as i64, byte })))
            }
            Datum::Align(masm::Align { to }) => {
                let pad = (-(total as i64)).rem_euclid(to) as usize;
                // Kept as asked where it fits, for the segment to be aligned
                // as it says; cut into fill only where it straddles a 64K end.
                if used + pad <= limit {
                    used += pad;
                    total += pad;
                    parts.last_mut().expect("a part").push(Datum::Align(masm::Align { to }));
                    continue;
                }
                (pad, Box::new(move |from, to| Datum::Fill(masm::Fill { size: (to - from) as i64, byte: Some(0) })))
            }
            other => {
                let size = match &other {
                    Datum::Pointer(masm::Pointer { bytes, .. }) => *bytes as usize,
                    Datum::SegmentWord(_) => 2,
                    _ => 0,
                };
                if size > 0 && used == limit {
                    parts.push(Vec::new());
                    used = 0;
                }
                if used + size > limit {
                    return Err(format!("{segment}: an address straddles the end of a 64K segment"));
                }
                used += size;
                total += size;
                parts.last_mut().expect("a part").push(other);
                continue;
            }
        };
        let mut from = 0;
        while rest > 0 {
            if used == limit {
                parts.push(Vec::new());
                used = 0;
            }
            let room = limit - used;
            let take = rest.min(room);
            parts.last_mut().expect("a part").push(make(from, from + take));
            from += take;
            rest -= take;
            used += take;
            total += take;
        }
    }
    if parts.len() > 1 && objects > 1 {
        return Err(format!("{segment}: a huge object shares its segment with another"));
    }
    Ok(parts)
}

/// Whether `global`'s data is all zeros, with no address in it: what an image
/// need not store. The one decision that zero data is uninitialised data,
/// whatever shape its initializer has.
fn stored_zero(
    module: &Module,
    global: GlobalId,
    names: &IndexMap<(Space, i64), String>,
) -> bool {
    if !matches!(module.global(global).kind, GlobalKind::Variable(_)) {
        return false;
    }
    globals::datums(module, global, names).is_ok_and(|datums| {
        datums
            .iter()
            .all(
                |one| matches!(one, masm::Datum::Label(_))
                    || matches!(
                        one,
                        masm::Datum::Bytes(bytes) if bytes.iter().all(|byte| *byte == 0)
                    ),
            )
    })
}

/// Whether the object format keeps no bytes for `segment`.
fn uninitialized(segment: &str) -> bool {
    masm::SEGMENTS.get(segment) == Some(&".data?")
}

#[cfg(test)]
mod tests {
    use masm::{Datum, Fill, Label, Pointer};

    use super::*;

    /// A global that stated no alignment was byte aligned however wide its
    /// type: a dword read across two cache lines. `getGVAlignment` gives the
    /// type's preferred alignment (here `i32:32`), 16 for an initialized
    /// global over 128 bits, and a module with no layout keeps what it stated.
    #[test]
    fn test_a_global_is_aligned_as_getgvalignment_says() {
        let text = |layout: &str| {
            format!(
                "{layout}@w = global i32 5\n@big = global [40 x i8] zeroinitializer\n@b = global i8 1\n@s = global i8 1, align 2\n"
            )
        };
        let aligned = |layout: &str, segmented: bool| {
            let module = llrm_mir::parse::module(&text(layout)).unwrap();
            let layout =
                module.datalayout.as_deref().and_then(|text| llrm_mir::datalayout::DataLayout::parse(text).ok());
            ["w", "big", "b", "s"].map(|name| {
                let id = module.named(name).unwrap();
                let GlobalKind::Variable(variable) = &module.global(id).kind else { unreachable!("a variable") };
                crate::backend::globals::alignment(
                    &module,
                    layout.as_ref(),
                    variable,
                    false,
                    segmented,
                    llrm_mir::datalayout::Placement::Stored,
                )
            })
        };
        let flat = "target datalayout = \"e-i32:32-i8:8\"\n";
        assert_eq!(aligned(flat, false), [Some(4), Some(16), None, Some(2)]);
        assert_eq!(aligned("", false), [None, None, None, Some(2)], "no layout: only what is stated");
        // QB runtime input.c: a 19-byte table raised to 16 made its segment
        // paragraph aligned, +32 B of DGROUP; dgroup_nearly_full ran out.
        assert_eq!(aligned(flat, true), [Some(4), None, None, Some(2)], "64K segments: no raise to 16");
    }

    /// A zero-initialized variable the object has no label for (gcc torture
    /// `pr78791`, i64 divrem) panicked in `datums`: "no entry found for key".
    #[test]
    fn test_a_zero_variable_with_no_label_is_left_alone_by_zero_to_bss() {
        let module = llrm_mir::parse::module("target datalayout = \"e-i32:32\"\n@z = global i32 0\n").unwrap();
        let mut built = masm::Module {
            registers: crate::backend::registerinfo::test_regs(),
            code: String::new(),
            names: IndexMap::default(),
            externs: Vec::new(),
            publics: Vec::new(),
            visibility: Default::default(),
            preemptible: Default::default(),
            aliases: Vec::new(),
            data: vec![("_DATA".into(), Vec::new())],
            procedures: Vec::new(),
            private: Default::default(),
            far_bss: Default::default(),
            weak: Default::default(),
            named: Default::default(),
            retained: Default::default(),
            code_segments: Default::default(),
            code_data: Default::default(),
            comdats: Default::default(),
            padding: Default::default(),
            object: llrm_target::Target::object(&llrm_x86_m16::M16),
            requests: Default::default(),
            stack: 0,
            debug: None,
        };
        zero_to_bss(&mut built, &module, 0, false, false);
        assert_eq!(built.data.len(), 1, "no _BSS for a variable with no label");
    }

    /// m16 jpeg_single: a 1-byte variable before an `align 2` one padded a byte
    /// of `.data?` (+1 B of static against bcc). The odd-sized one goes
    /// after the even, and the unaligned last.
    #[test]
    fn test_bss_objects_are_packed_by_decreasing_alignment() {
        let object = |name: &str, align: Option<i64>, size: i64| {
            let mut one = Vec::new();
            one.extend(align.map(|to| Datum::Align(masm::Align { to })));
            one.extend([Datum::Label(Label { name: name.into() }), Datum::Fill(Fill { size, byte: None })]);
            one
        };
        let objects: Vec<Datum> = [object("odd", Some(2), 1), object("plain", None, 5), object("even", Some(2), 2)]
            .into_iter()
            .flatten()
            .collect();
        let names: Vec<String> = packed(objects)
            .into_iter()
            .filter_map(|one| if let Datum::Label(Label { name }) = one { Some(name) } else { None })
            .collect();
        assert_eq!(names, ["even", "odd", "plain"]);
    }

    /// A jump table (an `Object`, with no `align` before it) that followed a
    /// variable's bytes was cut into the variable's object, which the layout
    /// drops with the variable: the table's label was never defined (jpeg_fixed
    /// -Omax -m32: "references to nothing defined or declared: ['$J64']").
    #[test]
    fn test_a_jump_table_after_a_variable_is_an_object_of_its_own() {
        let label = |name: &str| Label { name: name.into() };
        let items = vec![
            Datum::Label(label("_v")),
            Datum::Bytes(vec![1, 2]),
            Datum::Object(label("$J64")),
            Datum::Pointer(Pointer { name: "L1".into(), offset: 0, far: false, bytes: 4 }),
        ];
        let kept: Vec<Option<String>> = objects(items)
            .into_iter()
            .map(|one| pool_item(one, false).map(|item| format!("{:?}", item.datums.first())))
            .collect();
        assert_eq!(kept.len(), 2);
        assert!(kept[0].is_none(), "a variable is laid out again from the module");
        assert!(kept[1].as_deref().is_some_and(|first| first.contains("$J64")), "{kept:?}");
    }

    fn size(part: &[Datum]) -> usize {
        part.iter()
            .map(|one| match one {
                Datum::Bytes(bytes) => bytes.len(),
                Datum::Fill(Fill { size, .. }) => *size as usize,
                Datum::Pointer(Pointer { bytes, .. }) => *bytes as usize,
                _ => 0,
            })
            .sum()
    }

    fn label() -> Datum {
        Datum::Label(Label { name: "_big".into() })
    }

    /// An 80000-byte object was one 80000-byte segment, which no object file
    /// holds. A flat target has no 64K segment: an 80000-byte object was
    /// cut in two (and refused beside another), as a huge one is, so a flat
    /// program with a large array did not link.
    #[test]
    fn a_target_without_segments_does_not_cut_an_object() {
        let parts = split(vec![label(), Datum::Fill(Fill { size: 80000, byte: None })], "S", None).unwrap();
        assert_eq!(parts.len(), 1);
    }

    #[test]
    fn test_an_object_past_64k_is_cut_into_full_segments_and_a_rest() {
        let parts = split(vec![label(), Datum::Fill(Fill { size: 80000, byte: None })], "S", Some(0x1_0000)).unwrap();
        assert_eq!(parts.iter().map(|part| size(part)).collect::<Vec<_>>(), [65536, 14464]);
        assert!(matches!(parts[0][0], Datum::Label(_)) && !parts[1].iter().any(|one| matches!(one, Datum::Label(_))));
    }

    #[test]
    fn test_an_object_of_exactly_64k_is_one_segment() {
        let parts = split(vec![label(), Datum::Bytes(vec![1; 65536])], "S", Some(0x1_0000)).unwrap();
        assert_eq!(parts.iter().map(|part| size(part)).collect::<Vec<_>>(), [65536]);
    }

    #[test]
    fn test_an_address_after_a_full_segment_starts_the_next() {
        let pointer = Datum::Pointer(Pointer { name: "_x".into(), offset: 0, far: true, bytes: 4 });
        let parts = split(vec![label(), Datum::Bytes(vec![0; 65536]), pointer], "S", Some(0x1_0000)).unwrap();
        assert_eq!(parts.iter().map(|part| size(part)).collect::<Vec<_>>(), [65536, 4]);
    }

    #[test]
    fn test_a_huge_object_shares_its_segment_with_none() {
        let two = vec![label(), Datum::Bytes(vec![0; 40000]), label(), Datum::Bytes(vec![0; 40000])];
        assert!(split(two, "S", Some(0x1_0000)).unwrap_err().contains("shares its segment"));
    }

    /// A variable's `align 4` became bytes of fill before the object file
    /// saw it, so the segment never learned its widest request.
    #[test]
    fn test_an_align_request_survives_for_the_segment_to_keep() {
        let parts = split(
            vec![label(), Datum::Bytes(vec![1]), Datum::Align(masm::Align { to: 4 }), Datum::Bytes(vec![2])],
            "S",
            Some(0x1_0000),
        )
        .unwrap();
        assert!(parts[0].iter().any(|one| matches!(one, Datum::Align(masm::Align { to: 4 }))), "{:?}", parts[0]);
    }
}
