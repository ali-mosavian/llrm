//! The object: the functions' machine code in one text section or one each, the
//! globals in data sections, the symbols and the relocations between them.

use std::collections::BTreeSet;

use llrm_mir::datalayout::DataLayout;
use llrm_mir::{GlobalKind, Linkage, Module};
use llrm_object::assembler::{AsmBackend, Fragment, layout as place};
use llrm_object::own::{Apart, OwnSections};
use llrm_object::{Binding, Definition, Object, Reloc, Role, Section, Symbol, Target as RelocTarget, Title};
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
    title: Title,
    retain: bool,
    role: Role,
    align: usize,
    image: Vec<u8>,
    relocs: Vec<Reloc>,
) -> Section {
    let spans = if role == Role::Bss || image.is_empty() { Vec::new() } else { vec![[0, image.len()]] };
    Section { name: name.to_owned(), title, retain, role, near: true, align, image, spans, relocs }
}

/// A text section being laid out.
struct Text<'a> {
    name: &'a str,
    title: Title,
    retain: bool,
    /// The bytes of the functions placed so far.
    size: usize,
    image: Vec<u8>,
    relocs: Vec<Reloc>,
}

impl<'a> Text<'a> {
    fn new(
        name: &'a str,
        title: Title,
        retain: bool,
    ) -> Self {
        Text { name, title, retain, size: 0, image: Vec::new(), relocs: Vec::new() }
    }
}

/// A section being laid out: its members at their offsets in `image`.
struct Laying<'a> {
    role: Role,
    name: &'a str,
    title: Title,
    retain: bool,
    align: usize,
    image: Vec<u8>,
    members: Vec<(usize, &'a data::Placed)>,
}

impl<'a> Laying<'a> {
    fn new(
        role: Role,
        name: &'a str,
        title: Title,
    ) -> Self {
        Laying { role, name, title, retain: false, align: 1, image: Vec::new(), members: Vec::new() }
    }

    /// `size` zeros aligned to `align`: where they start.
    fn reserve(
        &mut self,
        align: usize,
        size: usize,
    ) -> usize {
        let at = self.image.len().next_multiple_of(align);
        self.image.resize(at + size, 0);
        self.align = self.align.max(align);
        at
    }

    fn put(
        &mut self,
        one: &'a data::Placed,
    ) {
        let at = self.reserve(one.align, one.bytes.len());
        self.image[at..].copy_from_slice(&one.bytes);
        self.members.push((at, one));
    }
}

/// The object for `functions` and the globals of `module`, those `own` names,
/// and those the linker must keep, in a section each.
pub fn object(
    module: &Module,
    layout: &DataLayout,
    platform: Platform,
    name: &str,
    functions: &[Function],
    own: OwnSections,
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
    // Section indices: `.text`, the functions' own, then each data role that
    // has contents.
    let bytes_of = |function: &Function| function.blocks.iter().map(|block| words(block) * 4).sum::<usize>();
    let kept = llrm_codegen::backend::globals::retained(module);
    let kept = kept.into_iter().filter_map(|id| Some(data::symbol_name(platform, &module.global(id).name.owned()?)));
    let kept: BTreeSet<String> = kept.collect();
    // The section the program named for each symbol that has one.
    let named = module.sections.iter().filter(|_| platform == Platform::Linux);
    let named: HashMap<String, &str> =
        named.map(|(name, section)| (data::symbol_name(platform, name), section.as_str())).collect();
    // A Mach-O section holds what the linker splits at its symbols.
    let apart = if platform == Platform::Linux { Apart { own, retained: &kept } } else { Apart::NONE };
    let mut texts = vec![Text::new(".text", Title::Role, false)];
    // The section several functions share, by its name.
    let mut shared: HashMap<&str, usize> = HashMap::from_iter([(".text", 0)]);
    // Each function's section and where it starts there.
    let mut homes: Vec<(usize, usize)> = Vec::new();
    for function in functions {
        let size = bytes_of(function);
        let retain = apart.retained.contains(&function.symbol);
        let (name, title) = match named.get(&function.symbol) {
            Some(&name) => (name, Title::Program),
            None if apart.function(&function.symbol) => (".text", Title::Definition(function.symbol.clone())),
            None => (".text", Title::Role),
        };
        let alone = retain || matches!(title, Title::Definition(_));
        let at = shared
            .get(name)
            .copied()
            .filter(|_| !alone)
            .unwrap_or_else(
                || {
                    texts.push(Text::new(name, title, retain));
                    texts.len() - 1
                },
            );
        if !alone {
            shared.insert(name, at);
        }
        let home = (at, texts[at].size);
        texts[at].size += size;
        symbols.defined(&function.symbol, function.binding, home.0, home.1, size);
        homes.push(home);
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
    let alone = |one: &data::Placed| apart.data(&one.name) && !one.init_functions && !pool.contains(one.name.as_str());
    let mut data_sections: Vec<Laying> = Vec::new();
    for (role, name) in roles {
        let mut shared = Laying::new(role, name, Title::Role);
        let mut owned = Vec::new();
        let unnamed = placed.iter().filter(|one| !named.contains_key(&one.name));
        for one in unnamed.filter(|one| role_of(one) == role && section_of(one) == name) {
            if alone(one) {
                let retain = apart.retained.contains(&one.name);
                owned.push(Laying { retain, ..Laying::new(role, name, Title::Definition(one.name.clone())) });
            }
            owned.last_mut().filter(|_| alone(one)).unwrap_or(&mut shared).put(one);
        }
        data_sections.extend((!shared.members.is_empty()).then_some(shared));
        data_sections.extend(owned);
    }
    // The section several globals share, by its name and role.
    let mut shared: HashMap<(&str, Role), usize> = HashMap::default();
    for (one, &name) in placed.iter().filter_map(|one| Some((one, named.get(&one.name)?))) {
        let role = llrm_object::named::role(name, one.constant, one.zero);
        let retain = apart.retained.contains(&one.name);
        let at = shared
            .get(&(name, role))
            .copied()
            .filter(|_| !retain)
            .unwrap_or_else(
                || {
                    data_sections.push(Laying { retain, ..Laying::new(role, name, Title::Program) });
                    data_sections.len() - 1
                },
            );
        if !retain {
            shared.insert((name, role), at);
        }
        data_sections[at].put(one);
    }
    // The jump tables go after the constants, in the read-only section, or in
    // their function's own.
    let shared_tables = !apart.own.functions && functions.iter().any(|function| !function.tables.is_empty());
    if shared_tables && !data_sections.iter().any(|one| one.name == ".rodata" && one.title == Title::Role) {
        data_sections.insert(0, Laying::new(Role::ROData, ".rodata", Title::Role));
    }
    let shared_rodata = data_sections.iter().position(|one| one.name == ".rodata" && one.title == Title::Role);
    let mut table_places: Vec<(usize, usize, usize, usize)> = Vec::new();
    for (f, function) in functions.iter().enumerate().filter(|(_, function)| !function.tables.is_empty()) {
        let home = shared_rodata.filter(|_| !apart.own.functions).unwrap_or_else(|| {
            data_sections.push(Laying::new(Role::ROData, ".rodata", Title::Definition(function.symbol.clone())));
            data_sections.len() - 1
        });
        for (t, table) in function.tables.iter().enumerate() {
            let size = table.entries.len() * table.width();
            let at = data_sections[home].reserve(table.width(), size);
            table_places.push((f, t, home, at));
            symbols.defined(&table.symbol, Binding::Local, texts.len() + home, at, size);
        }
    }
    for (number, laid) in data_sections.iter().enumerate() {
        for (offset, one) in laid.members.iter().filter(|(_, one)| !one.init_functions) {
            symbols.defined(&one.name, one.binding, texts.len() + number, *offset, one.bytes.len());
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
    for (number, (function, &(home, function_offset))) in functions.iter().zip(&homes).enumerate() {
        let Text { image: text, relocs: text_relocs, .. } = &mut texts[home];
        text.reserve(bytes_of(function));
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
            symbols.defined(symbol, Binding::Local, home, *at, 0);
        }
        for &(_, t, section, offset) in table_places.iter().filter(|(f, ..)| *f == number) {
            let table = &function.tables[t];
            let bytes = llrm_object::table::differences(table.entry, &table.base, &table.entries, &|name| {
                labels.get(name).map(|&at| at as i64)
            })
            .map_err(|error| format!("{}: {}", function.symbol, error.0))?;
            data_sections[section].image[offset..offset + bytes.len()].copy_from_slice(&bytes);
        }
        let mut cursor = function_offset;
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
        .zip(&homes)
        .filter(|(function, _)| function.unwind)
        .map(|(function, &(section, offset))| llrm_object::Frame {
            section,
            offset,
            length: bytes_of(function),
            rows: crate::cfi::rows(&function.blocks, &function.dead_ends),
            cfi: function.blocks.iter().flat_map(|block| &block.insts).filter_map(directive).collect(),
            seh: Vec::new(),
        })
        .collect();
    let mut sections: Vec<Section> = texts
        .into_iter()
        .map(|Text { name, title, retain, image, relocs, .. }| {
            section(name, title, retain, Role::Text, 4, image, relocs)
        })
        .collect();
    for Laying { role, name, title, retain, align, image, members } in data_sections {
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
        sections.push(section(name, title, retain, role, align, image, relocs));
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
