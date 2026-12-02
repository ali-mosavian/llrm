//! The object: the functions' machine code in one text section, the globals in
//! data sections, the symbols and the relocations between them.

use llrm_mir::datalayout::DataLayout;
use llrm_mir::{GlobalKind, Linkage, Module};
use llrm_object::assembler::{AsmBackend, Fragment, layout as place};
use llrm_object::{Binding, Definition, Object, Reloc, Role, Section, Symbol, Target as RelocTarget};
use llrm_support::hash::HashMap;

use crate::data::{self, DataReloc};
use crate::frame::Lowered;
use crate::machine::Platform;
use crate::mc::backend::Arm64Backend;
use crate::mc::encode::{FixupKind, encode};
use crate::mc::inst::{Inst, Target};

/// The words a block's instructions encode to (a directive has none).
pub(crate) fn words(block: &Lowered) -> usize {
    block.insts.iter().filter(|inst| !inst.is_directive()).count()
}

/// The unwind directive an instruction states, if it is one.
fn directive(inst: &Inst) -> Option<llrm_object::assembler::Cfi> {
    match inst {
        Inst::Cfi(cfi) => Some(*cfi),
        _ => None,
    }
}

/// One lowered function.
#[derive(Clone, PartialEq)]
pub struct Function {
    pub symbol: String,
    pub binding: Binding,
    pub blocks: Vec<Lowered>,
    /// The source variables in the frame: each variable's metadata node and its
    /// distance below the canonical frame address.
    pub variables: Vec<(llrm_mir::MetadataId, i64)>,
    /// The constants the code loads, each under its label.
    pub pool: Vec<crate::mfunc::PoolEntry>,
    /// The jump tables its jumps read.
    pub tables: Vec<crate::jumptable::Table>,
    /// Whether it has an entry in the unwind tables.
    pub unwind: bool,
    /// The labels of the blocks that end in a call that never returns.
    pub dead_ends: Vec<String>,
    /// The label of each block whose address is taken, with the symbol that
    /// names it.
    pub block_symbols: Vec<(String, String)>,
}

/// A function's pieces for the layout: a block's label, then its words.
enum Laid<'a> {
    Label(&'a str),
    Words(usize),
}

impl Fragment for Laid<'_> {
    type Context = ();

    fn label(&self) -> Option<&str> {
        match self {
            Laid::Label(name) => Some(name),
            Laid::Words(_) => None,
        }
    }

    fn size(
        &self,
        _: i64,
        _: &(),
    ) -> usize {
        match self {
            Laid::Label(_) => 0,
            Laid::Words(count) => count * 4,
        }
    }

    fn relax(
        &mut self,
        _: i64,
        _: &HashMap<String, i64>,
        _: &(),
    ) -> Result<bool, llrm_object::Unsupported> {
        Ok(false)
    }
}

struct Symbols {
    list: Vec<Symbol>,
    index: HashMap<String, usize>,
}

impl Symbols {
    fn defined(
        &mut self,
        name: &str,
        binding: Binding,
        section: usize,
        offset: usize,
        size: usize,
    ) {
        let defined = Symbol {
            name: name.to_owned(),
            binding,
            definition: Definition::Defined { section, offset },
            size,
            group: None,
            visibility: Default::default(),
        };
        // A name something already refers to keeps its place: the references
        // made before the definition (a block's address read by a function
        // that comes first) hold its number.
        match self.index.get(name).copied().filter(|&at| matches!(self.list[at].definition, Definition::Undefined)) {
            Some(at) => self.list[at] = defined,
            None => {
                self.index.insert(name.to_owned(), self.list.len());
                self.list.push(defined);
            }
        }
    }

    /// The symbol `name`, undefined if nothing defined it.
    fn find(
        &mut self,
        name: &str,
    ) -> usize {
        if let Some(found) = self.index.get(name) {
            return *found;
        }
        self.index.insert(name.to_owned(), self.list.len());
        self.list.push(Symbol {
            name: name.to_owned(),
            binding: Binding::Public,
            definition: Definition::Undefined,
            size: 0,
            group: None,
            visibility: Default::default(),
        });
        self.list.len() - 1
    }
}

fn section(
    name: &str,
    role: Role,
    align: usize,
    image: Vec<u8>,
    relocs: Vec<Reloc>,
) -> Section {
    let spans = if role == Role::Bss || image.is_empty() { Vec::new() } else { vec![[0, image.len()]] };
    Section { name: name.to_owned(), role, near: true, align, image, spans, relocs }
}

/// The object for `functions` and the globals of `module`.
pub fn object(
    module: &Module,
    layout: &DataLayout,
    platform: Platform,
    name: &str,
    functions: &[Function],
) -> Result<Object, String> {
    let mut placed = data::globals(module, layout, platform)?;
    // The constant pools sit with the read-only data, local to the object.
    for entry in functions.iter().flat_map(|function| &function.pool) {
        placed.push(data::Placed {
            name: entry.label.clone(),
            binding: Binding::Local,
            bytes: entry.bytes.clone(),
            relocs: Vec::new(),
            align: entry.align,
            constant: true,
            zero: false,
            init_functions: false,
        });
    }
    let mut symbols = Symbols { list: Vec::new(), index: HashMap::default() };
    // Section indices: text, then each data role that has contents.
    let text_index = 0;
    let mut text_offsets = Vec::new();
    let mut at = 0usize;
    for function in functions {
        text_offsets.push(at);
        at += function.blocks.iter().map(|block| words(block) * 4).sum::<usize>();
    }
    let text_size = at;
    for (function, offset) in functions.iter().zip(&text_offsets) {
        let size = function.blocks.iter().map(|block| words(block) * 4).sum();
        symbols.defined(&function.symbol, function.binding, text_index, *offset, size);
    }
    // Data sections: constants, writable data, zero-filled. A constant the
    // code loads from memory of 4, 8, 16 or 32 bytes sits in the mergeable
    // section of its size (`getSectionForConstant`), the rest in `.rodata`.
    let pool: rustc_hash::FxHashSet<&str> =
        functions.iter().flat_map(|function| &function.pool).map(|entry| entry.label.as_str()).collect();
    let mergeable = |one: &data::Placed| {
        platform == Platform::Linux && pool.contains(one.name.as_str()) && matches!(one.bytes.len(), 4 | 8 | 16 | 32)
    };
    let roles = [
        (Role::ROData, ".rodata"),
        (Role::ROData, ".rodata.cst4"),
        (Role::ROData, ".rodata.cst8"),
        (Role::ROData, ".rodata.cst16"),
        (Role::ROData, ".rodata.cst32"),
        (Role::Data, ".data"),
        (Role::Bss, ".bss"),
        (Role::InitFunctions, ".init_array"),
    ];
    let role_of = |one: &data::Placed| {
        if one.init_functions {
            Role::InitFunctions
        } else if one.zero && !one.constant {
            Role::Bss
        } else if one.constant {
            Role::ROData
        } else {
            Role::Data
        }
    };
    let section_of = |one: &data::Placed| match role_of(one) {
        Role::ROData if mergeable(one) => format!(".rodata.cst{}", one.bytes.len()),
        Role::ROData => ".rodata".to_owned(),
        Role::Data => ".data".to_owned(),
        Role::Bss => ".bss".to_owned(),
        _ => ".init_array".to_owned(),
    };
    let mut data_sections: Vec<(Role, &str, Vec<u8>, Vec<(usize, &data::Placed)>, usize)> = Vec::new();
    for (role, section_name) in roles {
        let mut image = Vec::new();
        let mut members = Vec::new();
        let mut align = 1;
        for one in placed.iter().filter(|one| role_of(one) == role && section_of(one) == section_name) {
            image.resize(image.len().next_multiple_of(one.align), 0);
            members.push((image.len(), one));
            align = align.max(one.align);
            image.extend(&one.bytes);
        }
        if !members.is_empty() {
            data_sections.push((role, section_name, image, members, align));
        }
    }
    // The jump tables go after the constants, in the read-only section.
    let mut table_places: Vec<(usize, usize, usize)> = Vec::new();
    let mut table_section = 0;
    if functions.iter().any(|function| !function.tables.is_empty()) {
        table_section = match data_sections.iter().position(|one| one.1 == ".rodata") {
            Some(found) => found,
            None => {
                data_sections.insert(0, (Role::ROData, ".rodata", Vec::new(), Vec::new(), 1));
                0
            }
        };
        let (_, _, image, _, align) = &mut data_sections[table_section];
        for (f, function) in functions.iter().enumerate() {
            for (t, table) in function.tables.iter().enumerate() {
                image.resize(image.len().next_multiple_of(table.width()), 0);
                table_places.push((f, t, image.len()));
                symbols.defined(
                    &table.symbol,
                    Binding::Local,
                    1 + table_section,
                    image.len(),
                    table.entries.len() * table.width(),
                );
                image.resize(image.len() + table.entries.len() * table.width(), 0);
                *align = (*align).max(table.width());
            }
        }
    }
    for (offset_of_section, (_, _, _, members, _)) in data_sections.iter().enumerate() {
        for (offset, one) in members.iter().filter(|(_, one)| !one.init_functions) {
            symbols.defined(&one.name, one.binding, 1 + offset_of_section, *offset, one.bytes.len());
        }
    }
    // An alias is a second name at its aliasee's place (`globals::exports`).
    for alias in &module.aliases {
        let target = data::symbol_name(platform, &module.global(alias.aliasee).name.owned().unwrap_or_default());
        let Some(&found) = symbols.index.get(&target) else {
            return Err(format!("@{} aliases @{}, which this object does not define", alias.name, target));
        };
        let Definition::Defined { section, offset } = symbols.list[found].definition else {
            return Err(format!("@{} aliases @{}, which this object does not define", alias.name, target));
        };
        // The name of a merged global is a place inside its struct, as large as
        // the global it replaced.
        let size = if matches!(
            module.global(alias.aliasee).kind,
            llrm_mir::module::GlobalKind::Variable(_)
        ) {
            layout.alloc_size(&module.context.types, alias.ty) as usize
        } else {
            symbols.list[found].size
        };
        symbols.defined(
            &data::symbol_name(platform, &alias.name),
            data::binding_of(alias.linkage),
            section,
            offset + alias.offset as usize,
            size,
        );
    }
    // The code.
    let mut text = Vec::with_capacity(text_size);
    let mut text_relocs = Vec::new();
    for (function, function_offset) in functions.iter().zip(&text_offsets) {
        // Every instruction is a word, so nothing relaxes: the layout only
        // places the blocks' labels.
        let mut fragments = Vec::new();
        for block in &function.blocks {
            fragments.push(Laid::Label(block.label.as_str()));
            // A label inside the block (a jump table's base) splits its words.
            let mut run = 0;
            for inst in &block.insts {
                match inst {
                    Inst::Label(name) => {
                        fragments.push(Laid::Words(std::mem::take(&mut run)));
                        fragments.push(Laid::Label(name.as_str()));
                    }
                    _ if inst.is_directive() => {}
                    _ => run += 1,
                }
            }
            fragments.push(Laid::Words(run));
        }
        let placed = place(&mut fragments, &()).map_err(|error| format!("{}: {}", function.symbol, error.0))?;
        let labels: HashMap<String, usize> =
            placed.into_iter().map(|(name, at)| (name, function_offset + at as usize)).collect();
        for (label, symbol) in &function.block_symbols {
            let at = labels.get(label.as_str()).ok_or_else(|| format!("{}: no block {label}", function.symbol))?;
            symbols.defined(symbol, Binding::Local, text_index, *at, 0);
        }
        for (f, t, offset) in table_places.iter().filter(|(f, ..)| std::ptr::eq(&functions[*f], function)) {
            let table = &functions[*f].tables[*t];
            let bytes = llrm_object::table::differences(table.entry, &table.base, &table.entries, &|name| {
                labels.get(name).map(|&at| at as i64)
            })
            .map_err(|error| format!("{}: {}", function.symbol, error.0))?;
            data_sections[table_section].2[*offset..*offset + bytes.len()].copy_from_slice(&bytes);
        }
        let mut cursor = *function_offset;
        for block in &function.blocks {
            for inst in block.insts.iter().filter(|inst| !inst.is_directive()) {
                let encoded = encode(inst).map_err(|error| format!("{}: {inst}: {error}", function.symbol))?;
                let mut word = encoded.word;
                if let Some(fixup) = encoded.fixup {
                    match fixup.target {
                        Target::Label(label) => {
                            let Some(&target) = labels.get(label.as_str()) else {
                                return Err(format!("{}: no block {label}", function.symbol));
                            };
                            let kind = fixup
                                .kind
                                .label_kind()
                                .ok_or_else(
                                    || format!("{}: {inst}: {:?} does not name a label", function.symbol, fixup.kind),
                                )?;
                            let mut bytes = word.to_le_bytes();
                            Arm64Backend
                                .apply_fixup(&mut bytes, 0, kind, true, target as i64 - cursor as i64, &function.symbol)
                                .map_err(|error| format!("{}: {inst}: {}", function.symbol, error.0))?;
                            word = u32::from_le_bytes(bytes);
                        }
                        Target::Symbol { name, addend } => {
                            let Some(fix) = fixup.kind.relocation() else {
                                return Err(format!("{}: {inst}: no relocation for {:?}", function.symbol, fixup.kind));
                            };
                            let target = RelocTarget::Symbol(symbols.find(&name));
                            text_relocs.push(Reloc::new(cursor, fix, target, addend));
                        }
                        Target::Offset(_) => unreachable!("an offset is encoded"),
                    }
                }
                text.extend(word.to_le_bytes());
                cursor += 4;
            }
        }
    }
    let _ = FixupKind::Branch26;
    let frames = functions
        .iter()
        .zip(&text_offsets)
        .filter(|(function, _)| function.unwind)
        .map(|(function, &offset)| llrm_object::Frame {
            section: text_index,
            offset,
            length: function.blocks.iter().map(|block| words(block) * 4).sum(),
            rows: crate::cfi::rows(&function.blocks, &function.dead_ends),
            cfi: function.blocks.iter().flat_map(|block| &block.insts).filter_map(directive).collect(),
            seh: Vec::new(),
        })
        .collect();
    let mut sections = vec![section(".text", Role::Text, 4, text, text_relocs)];
    for (role, section_name, image, members, align) in data_sections {
        let mut relocs = Vec::new();
        for (offset, one) in &members {
            for DataReloc { at, symbol, addend } in &one.relocs {
                relocs.push(Reloc::new(
                    offset + at,
                    llrm_object::Fix::abs(8),
                    RelocTarget::Symbol(symbols.find(symbol)),
                    *addend,
                ));
            }
        }
        sections.push(section(section_name, role, align, image, relocs));
    }
    let _ = (GlobalKind::Variable, Linkage::External);
    Ok(Object {
        name: name.to_owned(),
        bits: 64,
        sections,
        symbols: symbols.list,
        omf_groups: Vec::new(),
        omf_comdat: Vec::new(),
        comdats: Vec::new(),
        frames,
    })
}
