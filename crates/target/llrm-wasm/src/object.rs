//! The wasm relocatable object: the sections `llc -filetype=obj` writes.
//!
//! # How it works
//! Type, import (memory, functions, globals, the funcref table), function,
//! data and code sections, then the custom `reloc.*`, `linking` (version 2, the
//! symbol table, data segments and init functions) and `target_features`
//! sections. Section sizes are 5-byte padded LEBs so a
//! linker can rewrite them; function sizes are not.
//!
//! DEVIATE W12: no `name` or debug sections; the feature list is LLVM 20's
//! generic CPU, not the pin's. Reason: QB carries no debug info and the pin
//! build has no WebAssembly target to state its list. Exit: DWARF for wasm, and
//! the pin build with the target (undated, none planned).
//!
//! DEVIATE W23: at `-O0`, and for IR given straight to the backend, a call
//! naming an alias is a call of its aliasee (the text IR parser resolves the
//! operand, llrm-mir `parse.rs`), so its `R_WASM_FUNCTION_INDEX_LEB` is against
//! `impl`'s symbol; the pin keeps `call other` with the relocation against the
//! alias symbol
//! ([`GetGlobalAddressSymbol`](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/Target/WebAssembly/WebAssemblyMCInstLower.cpp#L71)
//! prints the symbol of the global it is given). At `-O1` and up the pin's own
//! pipeline makes the same call:
//! [`OptimizeGlobalAliases`](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/Transforms/IPO/GlobalOpt.cpp#L2260)
//! replaces the uses of a non-interposable alias with its aliasee (pin clang
//! `-O1/-O2/-Os` call `@impl`, `-O0` calls `@other`). The alias symbol itself
//! is the pin's. A weak alias, which a linker may replace, is refused by the
//! parser. Exit: the shared model gets alias globals (object-refactor's
//! GlobalAlias work), no later than 2026-11-30, else re-ruled that day;
//! `a_call_naming_an_alias_relocates_against_its_aliasee` pins the form until
//! then and flips with it.
//!
//! # See also
//! `WasmObjectWriter.cpp` (`writeObject`, `writeTypeSection`,
//! `writeImportSection`, `writeFunctionSection`, `writeCodeSection`,
//! `writeLinkingMetaDataSection`), `WebAssemblyMCCodeEmitter.cpp`
//! (`encodeInstruction`), pin d1106deb71cc.

use crate::asm_strings::find;
use crate::mir::{Binding, Function, Operand, ValType};

const SECTION_TYPE: u8 = 1;
const SECTION_IMPORT: u8 = 2;
const SECTION_FUNCTION: u8 = 3;
const SECTION_CODE: u8 = 10;
const SECTION_DATA: u8 = 11;
const SECTION_DATA_COUNT: u8 = 12;
const OPCODE_I32_CONST: u8 = 0x41;
const OPCODE_END: u8 = 0x0b;
const SYMBOL_KIND_DATA: u8 = 1;
const WASM_SEGMENT_INFO: u8 = 5;
const SECTION_CUSTOM: u8 = 0;
const SYMBOL_KIND_SECTION: u8 = 3;
const R_WASM_FUNCTION_OFFSET_I32: u8 = 8;
const R_WASM_SECTION_OFFSET_I32: u8 = 9;
const LINKING_VERSION: u8 = 2;
const WASM_SYMBOL_TABLE: u8 = 8;
const SYMBOL_KIND_FUNCTION: u8 = 0;
const EXTERNAL_FUNCTION: u8 = 0;
const EXTERNAL_TABLE: u8 = 1;
const EXTERNAL_MEMORY: u8 = 2;
const SECTION_ELEMENT: u8 = 9;
const SYMBOL_KIND_TABLE: u8 = 5;
const SYMBOL_KIND_TAG: u8 = 4;
const EXTERNAL_TAG: u8 = 4;
const WASM_SYMBOL_NO_STRIP: u8 = 0x80;
/// Of a data segment, in `WASM_SEGMENT_INFO`.
const WASM_SEG_FLAG_RETAIN: u64 = 4;
const WASM_INIT_FUNCS: u8 = 6;
const REF_FUNC_TYPE: u8 = 0x70;
const EXTERNAL_GLOBAL: u8 = 3;
const SYMBOL_KIND_GLOBAL: u8 = 2;
const WASM_SYMBOL_BINDING_WEAK: u8 = 1;
const WASM_SYMBOL_BINDING_LOCAL: u8 = 2;
const WASM_SYMBOL_VISIBILITY_HIDDEN: u8 = 4;
const R_WASM_MEMORY_ADDR_I32: u8 = 5;
const R_WASM_TABLE_INDEX_I32: u8 = 2;
const PAGE: u32 = 65536;
const WASM_SYMBOL_UNDEFINED: u8 = 0x10;
/// The position of the code section: after the type, import and function
/// sections.
const SECTION_INDEX_CODE: u64 = 3;

pub fn uleb(
    out: &mut Vec<u8>,
    mut value: u64,
) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            out.push(byte);
            return;
        }
        out.push(byte | 0x80);
    }
}

pub fn sleb(
    out: &mut Vec<u8>,
    mut value: i64,
) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if (value == 0 && byte & 0x40 == 0) || (value == -1 && byte & 0x40 != 0) {
            out.push(byte);
            return;
        }
        out.push(byte | 0x80);
    }
}

/// `encodeULEB128(value, OS, PadTo)` at five bytes.
fn uleb_padded(
    out: &mut Vec<u8>,
    value: u32,
) {
    for i in 0..4 {
        out.push((value >> (7 * i)) as u8 & 0x7f | 0x80);
    }
    out.push((value >> 28) as u8);
}

fn val_type(ty: ValType) -> u8 {
    match ty {
        ValType::I32 => 0x7f,
        ValType::I64 => 0x7e,
        ValType::F32 => 0x7d,
        ValType::F64 => 0x7c,
    }
}

fn name(
    out: &mut Vec<u8>,
    text: &str,
) {
    uleb(out, text.len() as u64);
    out.extend_from_slice(text.as_bytes());
}

fn section(
    out: &mut Vec<u8>,
    id: u8,
    payload: &[u8],
) {
    out.push(id);
    uleb_padded(out, payload.len() as u32);
    out.extend_from_slice(payload);
}

fn custom(
    out: &mut Vec<u8>,
    section_name: &str,
    payload: &[u8],
) {
    let mut body = Vec::new();
    name(&mut body, section_name);
    body.extend_from_slice(payload);
    section(out, SECTION_CUSTOM, &body);
}

/// `WASM_MEMARG_HAS_MEM_ORDER`.
const MEMARG_HAS_MEM_ORDER: u64 = 0x10;
/// `WASM_MEM_ORDER_RMW_ACQ_REL`: `getEncodedMemOrder` of a read-modify-write.
const MEM_ORDER_RMW_ACQ_REL: u8 = 0x11;

/// `encodeInstruction`: the opcode bytes, then the immediates by operand class.
pub fn encode_instruction(
    out: &mut Vec<u8>,
    inst: &crate::mir::Inst,
    symbols: &[(String, i64)],
    signatures: &[(Vec<ValType>, Vec<ValType>)],
    relocs: &mut Vec<Reloc>,
) {
    // A label is a symbol in the assembler's table, not a byte.
    if inst.opcode == crate::mir::EH_LABEL {
        return;
    }
    // An empty inline-asm block has no bytes.
    if inst.opcode == crate::mir::MEMBARRIER {
        return;
    }
    // The implicit return is the function's last `end`.
    if inst.opcode == crate::dagisel::post_ids::FALLTHROUGH_RETURN {
        return;
    }
    let asm = find(inst.opcode).unwrap_or_else(|| panic!("opcode {} has no encoding", inst.opcode));
    let binary = asm.binary;
    if binary < 1 << 8 {
        out.push(binary as u8);
    } else if binary < 1 << 16 {
        out.push((binary >> 8) as u8);
        uleb(out, u64::from(binary as u8));
    } else if binary < 1 << 24 {
        out.push((binary >> 16) as u8);
        uleb(out, u64::from(binary as u16));
    } else {
        panic!("opcode {} is a pseudo or has no encoding", asm.text);
    }
    let immediates = inst.operands.iter().filter(|o| o.is_immediate());
    if inst.opcode == crate::dagisel::post_ids::CALL_INDIRECT {
        // The type, then the table, each a five-byte LEB for the linker to fill
        // in.
        let mut immediates = immediates;
        let (Some(&Operand::Imm(at)), Some(&Operand::Sym(table))) = (immediates.next(), immediates.next()) else {
            unreachable!("a call_indirect names its type and its table")
        };
        relocs.push(Reloc {
            offset: out.len(),
            symbol: String::new(),
            kind: RelocKind::TypeIndexLeb,
            addend: 0,
            signature: Some(signatures[at as usize].clone()),
        });
        uleb_padded(out, 0);
        relocs.push(Reloc {
            offset: out.len(),
            symbol: symbols[table as usize].0.clone(),
            kind: RelocKind::TableNumberLeb,
            addend: 0,
            signature: None,
        });
        uleb_padded(out, 0);
        return;
    }
    if asm.names == ["brl"] {
        // `br_table`: the number of targets, each depth, then the default's.
        let depths: Vec<u64> = immediates
            .map(|operand| match *operand {
                Operand::Imm(depth) => depth as u64,
                other => panic!("br_table operand {other:?} is no depth"),
            })
            .collect();
        uleb(out, depths.len() as u64 - 1);
        depths.iter().for_each(|&depth| uleb(out, depth));
        return;
    }
    // `encodeP2AlignAndMemOrder`: a `seq_cst` order before a `p2align` has no
    // byte, any other is a flag of the `p2align` and the byte after it; a
    // fence's is one.
    let ordered_access = asm.kinds.starts_with(&["MemOrder", "P2Align"]);
    let mut immediates = immediates.peekable();
    let order = match immediates.peek() {
        Some(&&Operand::Imm(order)) if ordered_access && order != crate::mir::MEM_ORDER_SEQ_CST => {
            Some(if asm.text.contains(".rmw") { MEM_ORDER_RMW_ACQ_REL } else { order as u8 })
        }
        _ => None,
    };
    for (kind, operand) in asm.kinds.iter().zip(immediates).skip(usize::from(ordered_access)) {
        match *operand {
            Operand::F32(bits) => {
                out.extend(bits.to_le_bytes());
                continue;
            }
            Operand::F64(bits) => {
                out.extend(bits.to_le_bytes());
                continue;
            }
            _ => {}
        }
        if let Operand::Sym(at) = *operand {
            // The value is the symbol's final index or address, patched in by
            // `write`.
            let (symbol, addend) = &symbols[at as usize];
            let kind = match *kind {
                "function32_op" => RelocKind::FunctionIndex,
                "offset32_op" => RelocKind::MemoryAddrLeb,
                "i32imm_op" => RelocKind::MemoryAddrSleb,
                "global_op32" | "global_op64" => RelocKind::GlobalIndexLeb,
                "tag_op" => RelocKind::TagIndexLeb,
                other => panic!("operand class {other} of {} takes no symbol yet", asm.text),
            };
            relocs.push(Reloc { offset: out.len(), symbol: symbol.clone(), kind, addend: *addend, signature: None });
            uleb_padded(out, 0);
            continue;
        }
        let Operand::Imm(value) = *operand else {
            panic!("operand {operand:?} of {} needs a relocation, not written yet", asm.text)
        };
        match *kind {
            "i32imm_op" => sleb(out, i64::from(value as i32)),
            "i64imm_op" => sleb(out, value),
            "offset32_op" => uleb(out, u64::from(value as u32)),
            "P2Align" => {
                uleb(out, value as u64 | order.map_or(0, |_| MEMARG_HAS_MEM_ORDER));
                out.extend(order);
            }
            "f32imm_op" | "f64imm_op" | "function32_op" | "function64_op" | "global_op" => {
                panic!("operand class {kind} of {} is not encoded yet", asm.text)
            }
            _ => uleb(out, value as u64),
        }
    }
}

fn symbol_flags(
    binding: Binding,
    hidden: bool,
) -> u8 {
    let binding = match binding {
        Binding::Global => 0,
        Binding::Weak => WASM_SYMBOL_BINDING_WEAK,
        Binding::Local => WASM_SYMBOL_BINDING_LOCAL,
    };
    binding | if hidden { WASM_SYMBOL_VISIBILITY_HIDDEN } else { 0 }
}

/// What a relocation in a debug section names.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DebugTarget {
    /// `R_WASM_FUNCTION_OFFSET_I32`: the function of this name, a byte offset
    /// into its body (the field holds the offset, the addend repeats it).
    Function(String),
    /// `R_WASM_SECTION_OFFSET_I32`: the debug section of this index in the
    /// list given to [`write_with_debug`], a byte offset into it.
    Section(usize),
}

/// A four-byte field of a debug section the linker rewrites.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DebugReloc {
    pub offset: usize,
    pub target: DebugTarget,
    pub addend: i64,
}

/// A custom `.debug_*` section and the relocations (`reloc..debug_*`) against
/// it. `WasmObjectWriter::writeCustomSection` and `writeRelocSection`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DebugSection {
    pub name: String,
    pub bytes: Vec<u8>,
    pub relocs: Vec<DebugReloc>,
}

/// A function after the passes, encoded: the body is the locals and the code.
pub struct Encoded {
    pub name: String,
    pub params: Vec<ValType>,
    pub results: Vec<ValType>,
    pub body: Vec<u8>,
    pub relocs: Vec<Reloc>,
    /// The signature of each function the body calls.
    pub callees: Vec<(String, Vec<ValType>, Vec<ValType>)>,
    /// The wasm globals the body names.
    pub globals: Vec<(String, ValType)>,
    /// The exception tags the body throws, each with its parameter.
    pub tags: Vec<(String, ValType)>,
    pub binding: Binding,
    pub hidden: bool,
    /// The function has a personality: the pin keeps the indirect function
    /// table alive for it.
    pub personality: bool,
    /// The body offset and source line of each instruction that has one.
    pub lines: Vec<(usize, u32)>,
    /// `-g`: the metadata record and the stack-pointer displacement of each
    /// variable that lives in a stack object.
    pub variables: Vec<(u32, i64)>,
    /// The local that holds the stack pointer after the prologue.
    pub frame_base: Option<u32>,
    /// `-g`: the metadata record and the local of each variable that is an
    /// argument the code never overwrites.
    pub argument_variables: Vec<(u32, u32)>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RelocKind {
    /// `R_WASM_FUNCTION_INDEX_LEB`.
    FunctionIndex,
    /// `R_WASM_MEMORY_ADDR_LEB`.
    MemoryAddrLeb,
    /// `R_WASM_MEMORY_ADDR_SLEB`.
    MemoryAddrSleb,
    /// `R_WASM_GLOBAL_INDEX_LEB`.
    GlobalIndexLeb,
    /// `R_WASM_TABLE_INDEX_SLEB`: the table slot of a function whose address is
    /// taken.
    TableIndexSleb,
    /// `R_WASM_TYPE_INDEX_LEB`: the type of a `call_indirect`.
    TypeIndexLeb,
    /// `R_WASM_TABLE_NUMBER_LEB`.
    TableNumberLeb,
    /// `R_WASM_TAG_INDEX_LEB`.
    TagIndexLeb,
}

impl RelocKind {
    fn code(self) -> u8 {
        match self {
            RelocKind::FunctionIndex => 0,
            RelocKind::MemoryAddrLeb => 3,
            RelocKind::MemoryAddrSleb => 4,
            RelocKind::GlobalIndexLeb => 7,
            RelocKind::TableIndexSleb => 1,
            RelocKind::TypeIndexLeb => 6,
            RelocKind::TableNumberLeb => 20,
            RelocKind::TagIndexLeb => 10,
        }
    }
}

/// A relocation in a body: the offset of its five-byte LEB from the start of
/// the body, the symbol it names and the addend of an address.
pub struct Reloc {
    pub offset: usize,
    pub symbol: String,
    pub kind: RelocKind,
    pub addend: i64,
    /// The (parameters, results) of a [`RelocKind::TypeIndexLeb`].
    pub signature: Option<(Vec<ValType>, Vec<ValType>)>,
}

pub fn encode_function(f: &Function) -> Encoded {
    let mut body = Vec::new();
    let mut groups: Vec<(u64, ValType)> = Vec::new();
    for &ty in &f.locals {
        match groups.last_mut() {
            Some((count, last)) if *last == ty => *count += 1,
            _ => groups.push((1, ty)),
        }
    }
    uleb(&mut body, groups.len() as u64);
    for (count, ty) in groups {
        uleb(&mut body, count);
        body.push(val_type(ty));
    }
    let mut relocs = Vec::new();
    let mut lines = Vec::new();
    for inst in f.blocks.iter().flatten() {
        if inst.line != 0 {
            lines.push((body.len(), inst.line));
        }
        encode_instruction(&mut body, inst, &f.symbols, &f.signatures, &mut relocs);
    }
    Encoded {
        name: f.name.clone(),
        params: f.params.clone(),
        results: f.results.clone(),
        body,
        relocs,
        callees: f.callees.clone(),
        globals: f.globals.clone(),
        tags: f.tags.clone(),
        binding: f.binding,
        hidden: f.hidden,
        personality: f.personality,
        lines,
        variables: f.variables.iter().map(|one| (one.record, one.disp)).collect(),
        frame_base: frame_base_local(f),
        argument_variables: unwritten_arguments(f),
    }
}

/// The variables that are arguments, whose local no instruction writes: the
/// local holds the argument through the whole function.
fn unwritten_arguments(f: &Function) -> Vec<(u32, u32)> {
    use crate::dagisel::generated::ids::opcode as op;
    let written: std::collections::BTreeSet<i64> = f
        .blocks
        .iter()
        .flatten()
        .filter_map(|inst| match (inst.opcode, &inst.operands[..]) {
            (
                op::LOCAL_SET_I32 | op::LOCAL_SET_I64 | op::LOCAL_SET_F32 | op::LOCAL_SET_F64,
                [Operand::Imm(local), ..],
            ) => Some(*local),
            (code, [_, Operand::Imm(local), ..]) if is_local_tee(code) => Some(*local),
            _ => None,
        })
        .collect();
    f.argument_variables
        .iter()
        .filter(|&&(_, number)| (number as usize) < f.params.len() && !written.contains(&i64::from(number)))
        .copied()
        .collect()
}

fn is_local_tee(opcode: u16) -> bool {
    use crate::dagisel::post_ids as post;
    [post::LOCAL_TEE_I32, post::LOCAL_TEE_I64, post::LOCAL_TEE_F32, post::LOCAL_TEE_F64].contains(&opcode)
}

/// The local the prologue stores the lowered stack pointer in: the `local.set`
/// after `global.get __stack_pointer; const N; sub`. None where the function
/// has no frame of its own, or keeps the value on the stack.
fn frame_base_local(f: &Function) -> Option<u32> {
    use crate::dagisel::generated::ids::opcode as op;
    let insts: Vec<&crate::mir::Inst> = f.blocks.iter().flatten().collect();
    let at = insts.iter().position(|one| matches!(one.opcode, op::SUB_I32 | op::SUB_I64))?;
    insts.get(at.checked_sub(2)?).filter(|one| matches!(one.opcode, op::GLOBAL_GET_I32 | op::GLOBAL_GET_I64))?;
    let set = insts.get(at + 1).filter(|one| matches!(one.opcode, op::LOCAL_SET_I32 | op::LOCAL_SET_I64))?;
    match set.operands.first().copied() {
        Some(Operand::Imm(local)) => u32::try_from(local).ok(),
        _ => None,
    }
}

/// Where a data object goes, as `TargetLoweringObjectFile` picks its section:
/// `.rodata.NAME` for a constant, `.bss.NAME` for a zero variable, else
/// `.data.NAME`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DataKind {
    Data,
    Bss,
    Rodata,
}

/// A defined variable: one data segment.
pub struct DataObject {
    /// The assembler name: `.L` first for a private one.
    pub name: String,
    pub kind: DataKind,
    /// The log2 of the alignment.
    pub align: u32,
    pub bytes: Vec<u8>,
    /// `WASM_SYMBOL_BINDING_*`.
    pub binding: Binding,
    pub hidden: bool,
    /// A mergeable C string: `WASM_SEGMENT_FLAG_STRINGS`.
    pub strings: bool,
    /// The pointers in `bytes`: `R_WASM_MEMORY_ADDR_I32` at each.
    pub relocs: Vec<DataReloc>,
}

/// A pointer in a data object: where it is, what it points to and how far in.
pub struct DataReloc {
    pub offset: usize,
    pub symbol: String,
    pub addend: i64,
}

/// A module's variables: the defined ones, and the names of the declared ones.
#[derive(Default)]
pub struct Data {
    pub objects: Vec<DataObject>,
    pub undefined: Vec<String>,
    /// The signature of each function a pointer in `objects` or `init_funcs`
    /// names.
    pub functions: Vec<(String, Vec<ValType>, Vec<ValType>)>,
    /// `llvm.global_ctors`: the priority and function of each entry, by
    /// ascending priority.
    pub init_funcs: Vec<(u16, String)>,
    /// `@a = alias ..., ptr @f`, the assembler's `a = f`.
    pub aliases: Vec<Alias>,
    /// The symbols `llvm.used` names: `.no_dead_strip`.
    pub retained: Vec<String>,
}

/// A second name for a defined function: a symbol of the same index.
pub struct Alias {
    pub name: String,
    pub target: String,
    pub binding: Binding,
    pub hidden: bool,
}

impl DataObject {
    fn segment_name(&self) -> String {
        let prefix = match self.kind {
            DataKind::Data => ".data.",
            DataKind::Bss => ".bss.",
            DataKind::Rodata => ".rodata.",
        };
        format!("{prefix}{}", self.name)
    }
}

/// A symbol, in the order the assembler created it: a function's own when its
/// header is printed, a callee's or a variable's at its first use, then the
/// variables nothing used.
enum Symbol<'a> {
    Function {
        name: &'a str,
        /// The position in `functions` of its definition, `None` for an import.
        defined: Option<usize>,
        binding: Binding,
        hidden: bool,
        params: &'a [ValType],
        results: &'a [ValType],
    },
    Data {
        /// The position in `data`.
        object: usize,
    },
    /// A variable declared here and defined elsewhere.
    UndefinedData { name: &'a str },
    /// A wasm global the module imports.
    Global { name: &'a str, ty: ValType },
    /// An exception tag the module imports.
    Tag { name: &'a str, params: &'a [ValType] },
    /// The funcref table `call_indirect` and function addresses use, imported.
    Table,
}

fn type_index<'a>(
    types: &mut Vec<(&'a [ValType], &'a [ValType])>,
    signature: (&'a [ValType], &'a [ValType]),
) -> usize {
    types
        .iter()
        .position(|t| *t == signature)
        .unwrap_or_else(
            || {
                types.push(signature);
                types.len() - 1
            },
        )
}

fn sleb_padded(
    out: &mut Vec<u8>,
    value: i32,
) {
    for i in 0..4 {
        out.push((value >> (7 * i)) as u8 & 0x7f | 0x80);
    }
    out.push((value >> 28) as u8 & 0x7f);
}

/// Adds the symbol `name` if the assembler would have just created it: a
/// variable of the module, a wasm global or a called function (`f` has the
/// signature).
fn introduce<'a>(
    symbols: &mut Vec<Symbol<'a>>,
    data: &'a Data,
    f: Option<&'a Encoded>,
    name: &'a str,
) {
    let known = symbols
        .iter()
        .any(
            |s| match s {
                Symbol::Function { name: one, .. }
                | Symbol::UndefinedData { name: one }
                | Symbol::Global { name: one, .. }
                | Symbol::Tag { name: one, .. } => *one == name,
                Symbol::Data { object } => data.objects[*object].name == name,
                Symbol::Table => name == crate::INDIRECT_FUNCTION_TABLE,
            },
        );
    if known {
        return;
    }
    if name == crate::INDIRECT_FUNCTION_TABLE {
        symbols.push(Symbol::Table);
    } else if let Some(object) = data.objects.iter().position(|d| d.name == name) {
        symbols.push(Symbol::Data { object });
    } else if data.undefined.iter().any(|d| d == name) {
        symbols.push(Symbol::UndefinedData { name });
    } else if let Some((_, ty)) = f.and_then(|f| f.globals.iter().find(|(one, _)| one == name)) {
        symbols.push(Symbol::Global { name, ty: *ty });
    } else if let Some((_, ty)) = f.and_then(|f| f.tags.iter().find(|(one, _)| one == name)) {
        symbols.push(Symbol::Tag { name, params: std::slice::from_ref(ty) });
    } else if let Some((_, params, results)) = f.and_then(|f| f.callees.iter().find(|(one, ..)| one == name)) {
        symbols.push(Symbol::Function {
            name,
            defined: None,
            binding: Binding::Global,
            hidden: false,
            params,
            results,
        });
    } else if let Some((_, params, results)) = data.functions.iter().find(|(one, ..)| one == name) {
        symbols.push(Symbol::Function {
            name,
            defined: None,
            binding: Binding::Global,
            hidden: false,
            params,
            results,
        });
    } else {
        panic!("symbol {name} is no variable, global or called function");
    }
}

/// The object file for `functions` and `data`, in order.
pub fn write(
    functions: &[Encoded],
    data: &Data,
    features: crate::features::Features,
) -> Vec<u8> {
    write_with_debug(functions, data, features, &[])
}

/// [`write`] with custom debug sections after the data: each one, its
/// section symbol in the `linking` table, and its `reloc.` section.
pub fn write_with_debug(
    functions: &[Encoded],
    data: &Data,
    features: crate::features::Features,
    debug: &[DebugSection],
) -> Vec<u8> {
    let objects = &data.objects;
    let mut symbols: Vec<Symbol> = Vec::new();
    // The `call_indirect` types, each with the number of symbols made before
    // it: a type is numbered where the assembler met it.
    let mut signature_events: Vec<(usize, &(Vec<ValType>, Vec<ValType>))> = Vec::new();
    for (at, f) in functions.iter().enumerate() {
        let defined = Symbol::Function {
            name: &f.name,
            defined: Some(at),
            binding: f.binding,
            hidden: f.hidden,
            params: &f.params,
            results: &f.results,
        };
        let known = symbols.iter().position(|s| matches!(s, Symbol::Function { name, .. } if *name == f.name));
        match known {
            Some(known) => symbols[known] = defined,
            None => symbols.push(defined),
        }
        for reloc in &f.relocs {
            match &reloc.signature {
                Some(signature) => signature_events.push((symbols.len(), signature)),
                None => introduce(&mut symbols, data, Some(f), &reloc.symbol),
            }
        }
    }
    for one in objects {
        introduce(&mut symbols, data, None, &one.name);
        for reloc in &one.relocs {
            introduce(&mut symbols, data, None, &reloc.symbol);
        }
    }
    for (_, name) in &data.init_funcs {
        introduce(&mut symbols, data, None, name);
    }
    // `emitGlobalAlias` follows every function and variable.
    for alias in &data.aliases {
        let target = symbols
            .iter()
            .find_map(|s| match s {
                Symbol::Function { name, defined: Some(at), params, results, .. } if *name == alias.target => {
                    Some((*at, *params, *results))
                }
                _ => None,
            })
            .expect("an alias of a defined function");
        symbols.push(Symbol::Function {
            name: &alias.name,
            defined: Some(target.0),
            binding: alias.binding,
            hidden: alias.hidden,
            params: target.1,
            results: target.2,
        });
    }
    let symbol_named = |symbols: &[Symbol], name: &str| {
        symbols
            .iter()
            .position(
                |s| match s {
                    Symbol::Function { name: one, .. }
                    | Symbol::UndefinedData { name: one }
                    | Symbol::Global { name: one, .. }
                    | Symbol::Tag { name: one, .. } => *one == name,
                    Symbol::Data { object } => objects[*object].name == name,
                    Symbol::Table => name == crate::INDIRECT_FUNCTION_TABLE,
                },
            )
    };
    // The table slot of each function whose address is taken, in the order the
    // assembler met them: the code first, then the data. Slot 1 is the
    // first.
    let mut slots: Vec<usize> = Vec::new();
    let taken = functions
        .iter()
        .flat_map(|f| f.relocs.iter().filter(|r| r.kind == RelocKind::MemoryAddrSleb).map(|r| r.symbol.as_str()))
        .chain(objects.iter().flat_map(|one| one.relocs.iter().map(|r| r.symbol.as_str())));
    for name in taken {
        if let Some(s) = symbol_named(&symbols, name) {
            if matches!(symbols[s], Symbol::Function { .. }) && !slots.contains(&s) {
                slots.push(s);
            }
        }
    }
    // `emitEndOfAsmFile`: a function whose address is taken, a constructor
    // included, keeps the table alive. An alias names its function, which
    // `Function::hasAddressTaken` counts.
    let address_taken = !slots.is_empty()
        || !data.init_funcs.is_empty()
        || !data.aliases.is_empty()
        || functions.iter().any(|f| f.personality || data.retained.contains(&f.name));
    if address_taken {
        introduce(&mut symbols, data, None, crate::INDIRECT_FUNCTION_TABLE);
    }
    let is_import = |symbol: &Symbol| {
        matches!(
            symbol,
            Symbol::Function { defined: None, .. } | Symbol::Global { .. } | Symbol::Tag { .. } | Symbol::Table
        )
    };
    let imports: Vec<usize> = (0..symbols.len()).filter(|&s| is_import(&symbols[s])).collect();
    // Function and global indices: the imports first, then the definitions.
    let mut index_of = vec![0u32; symbols.len()];
    let (mut functions_imported, mut globals_imported, mut tags_imported) = (0u32, 0u32, 0u32);
    for &s in &imports {
        match symbols[s] {
            Symbol::Global { .. } => {
                index_of[s] = globals_imported;
                globals_imported += 1;
            }
            Symbol::Tag { .. } => {
                index_of[s] = tags_imported;
                tags_imported += 1;
            }
            Symbol::Table => index_of[s] = 0,
            _ => {
                index_of[s] = functions_imported;
                functions_imported += 1;
            }
        }
    }
    for (s, symbol) in symbols.iter().enumerate() {
        if let Symbol::Function { defined: Some(at), .. } = symbol {
            index_of[s] = functions_imported + *at as u32;
        }
    }
    let position = |name: &str| symbol_named(&symbols, name).expect("a symbol");
    let slot_of = |s: usize| slots.iter().position(|&one| one == s).map(|at| at as u32 + 1);
    // Segment addresses: each aligned to its object's alignment.
    let mut address = Vec::with_capacity(objects.len());
    let mut end = 0u32;
    for one in objects {
        end = end.next_multiple_of(1 << one.align);
        address.push(end);
        end += one.bytes.len() as u32;
    }
    // The address of a symbol: where its segment is, nothing for an undefined
    // one.
    let address_of = |s: usize| match symbols[s] {
        Symbol::Data { object } => i64::from(address[object]),
        _ => 0,
    };

    // Types are numbered in the order the symbols were created, imports and
    // definitions alike.
    let mut types: Vec<(&[ValType], &[ValType])> = Vec::new();
    let mut events = signature_events.iter().peekable();
    for (at, symbol) in symbols.iter().enumerate() {
        while let Some((_, (params, results))) = events.next_if(|(before, _)| *before <= at) {
            type_index(&mut types, (params, results));
        }
        match symbol {
            Symbol::Function { params, results, .. } => {
                type_index(&mut types, (params, results));
            }
            Symbol::Tag { params, .. } => {
                type_index(&mut types, (params, &[]));
            }
            _ => {}
        }
    }
    for (_, (params, results)) in events {
        type_index(&mut types, (params, results));
    }
    let signatures: Vec<usize> = functions.iter().map(|f| type_index(&mut types, (&f.params, &f.results))).collect();
    let import_types: Vec<usize> = imports
        .iter()
        .map(|&s| match &symbols[s] {
            Symbol::Function { params, results, .. } => type_index(&mut types, (params, results)),
            Symbol::Tag { params, .. } => type_index(&mut types, (params, &[])),
            _ => 0,
        })
        .collect();

    let mut out = b"\0asm\x01\0\0\0".to_vec();

    let mut payload = Vec::new();
    uleb(&mut payload, types.len() as u64);
    for (params, results) in &types {
        payload.push(0x60);
        for list in [params, results] {
            uleb(&mut payload, list.len() as u64);
            payload.extend(list.iter().map(|t| val_type(*t)));
        }
    }
    section(&mut out, SECTION_TYPE, &payload);

    payload.clear();
    uleb(&mut payload, 1 + imports.len() as u64);
    name(&mut payload, "env");
    name(&mut payload, "__linear_memory");
    // Limits: no maximum, the pages the data fills as the minimum.
    payload.extend([EXTERNAL_MEMORY, 0]);
    uleb(&mut payload, u64::from(end.div_ceil(PAGE)));
    for (&s, &ty) in imports.iter().zip(&import_types) {
        name(&mut payload, "env");
        match symbols[s] {
            Symbol::Function { name: import, .. } => {
                name(&mut payload, import);
                payload.push(EXTERNAL_FUNCTION);
                uleb(&mut payload, ty as u64);
            }
            Symbol::Global { name: import, ty } => {
                name(&mut payload, import);
                // Mutable: the stack pointer.
                payload.extend([EXTERNAL_GLOBAL, val_type(ty), 1]);
            }
            Symbol::Tag { name: import, .. } => {
                name(&mut payload, import);
                // Attribute 0: an exception.
                payload.extend([EXTERNAL_TAG, 0]);
                uleb(&mut payload, ty as u64);
            }
            Symbol::Table => {
                name(&mut payload, crate::INDIRECT_FUNCTION_TABLE);
                // A funcref table, no maximum, the slots taken as the minimum.
                payload.extend([EXTERNAL_TABLE, REF_FUNC_TYPE, 0]);
                uleb(&mut payload, slots.len() as u64);
            }
            _ => unreachable!("an import is a function, a global, a tag or the table"),
        }
    }
    section(&mut out, SECTION_IMPORT, &payload);

    payload.clear();
    uleb(&mut payload, functions.len() as u64);
    for &signature in &signatures {
        uleb(&mut payload, signature as u64);
    }
    section(&mut out, SECTION_FUNCTION, &payload);

    if !slots.is_empty() {
        // One active segment at slot 1: the function index of each slot.
        payload.clear();
        uleb(&mut payload, 1);
        payload.push(0);
        payload.extend([OPCODE_I32_CONST, 1, OPCODE_END]);
        uleb(&mut payload, slots.len() as u64);
        for &s in &slots {
            uleb(&mut payload, u64::from(index_of[s]));
        }
        section(&mut out, SECTION_ELEMENT, &payload);
    }

    if !objects.is_empty() {
        payload.clear();
        uleb(&mut payload, objects.len() as u64);
        section(&mut out, SECTION_DATA_COUNT, &payload);
    }

    // The code section, with each relocated value patched in and its offset
    // from the section's start.
    payload.clear();
    uleb(&mut payload, functions.len() as u64);
    let mut code_relocs: Vec<(usize, usize, RelocKind, i64)> = Vec::new();
    for f in functions {
        uleb(&mut payload, f.body.len() as u64);
        let start = payload.len();
        payload.extend_from_slice(&f.body);
        for reloc in &f.relocs {
            let at = start + reloc.offset;
            let mut value = Vec::new();
            // The index a relocation names: a symbol's, or a type's.
            let (s, kind) = match &reloc.signature {
                Some((params, results)) => (type_index(&mut types, (params, results)), RelocKind::TypeIndexLeb),
                None => {
                    let s = position(&reloc.symbol);
                    // The address of a function is its table slot.
                    let kind = match (reloc.kind, &symbols[s]) {
                        (RelocKind::MemoryAddrSleb, Symbol::Function { .. }) => RelocKind::TableIndexSleb,
                        (kind, _) => kind,
                    };
                    (s, kind)
                }
            };
            match kind {
                RelocKind::FunctionIndex | RelocKind::GlobalIndexLeb | RelocKind::TagIndexLeb => {
                    uleb_padded(&mut value, index_of[s])
                }
                RelocKind::MemoryAddrLeb => uleb_padded(&mut value, (address_of(s) + reloc.addend) as u32),
                RelocKind::MemoryAddrSleb => sleb_padded(&mut value, (address_of(s) + reloc.addend) as i32),
                RelocKind::TableIndexSleb => sleb_padded(&mut value, slot_of(s).expect("a slot") as i32),
                RelocKind::TypeIndexLeb => uleb_padded(&mut value, s as u32),
                RelocKind::TableNumberLeb => uleb_padded(&mut value, 0),
            }
            payload[at..at + 5].copy_from_slice(&value);
            code_relocs.push((at, s, kind, reloc.addend));
        }
    }
    section(&mut out, SECTION_CODE, &payload);

    // The data section; each pointer is patched in and recorded by its offset
    // from the section's start.
    let mut data_relocs: Vec<(usize, usize, i64, bool)> = Vec::new();
    if !objects.is_empty() {
        payload.clear();
        uleb(&mut payload, objects.len() as u64);
        for (one, at) in objects.iter().zip(&address) {
            // Active segment of memory 0 at `i32.const address`.
            payload.extend([0, OPCODE_I32_CONST]);
            sleb(&mut payload, i64::from(*at));
            payload.push(OPCODE_END);
            uleb(&mut payload, one.bytes.len() as u64);
            let start = payload.len();
            payload.extend_from_slice(&one.bytes);
            for reloc in &one.relocs {
                let s = position(&reloc.symbol);
                // A function's address is its table slot.
                let slot = slot_of(s);
                let value = match slot {
                    Some(slot) => slot,
                    None => (address_of(s) + reloc.addend) as u32,
                };
                payload[start + reloc.offset..start + reloc.offset + 4].copy_from_slice(&value.to_le_bytes());
                data_relocs.push((start + reloc.offset, s, reloc.addend, slot.is_some()));
            }
        }
        section(&mut out, SECTION_DATA, &payload);
    }
    for one in debug {
        custom(&mut out, &one.name, &one.bytes);
    }

    let no_strip = |symbol: &str| {
        if data.retained.iter().any(|one| one == symbol) { WASM_SYMBOL_NO_STRIP } else { 0 }
    };
    payload.clear();
    payload.push(LINKING_VERSION);
    let mut table = Vec::new();
    uleb(&mut table, (symbols.len() + debug.len()) as u64);
    for (s, symbol) in symbols.iter().enumerate() {
        match symbol {
            Symbol::Function { name: function, defined, binding, hidden, .. } => {
                table.push(SYMBOL_KIND_FUNCTION);
                if defined.is_some() {
                    // Flags (binding, default visibility, defined), index,
                    // name.
                    uleb(&mut table, u64::from(symbol_flags(*binding, *hidden) | no_strip(function)));
                    uleb(&mut table, u64::from(index_of[s]));
                    name(&mut table, function);
                } else {
                    table.push(WASM_SYMBOL_UNDEFINED);
                    uleb(&mut table, u64::from(index_of[s]));
                }
            }
            Symbol::Global { .. } => {
                table.extend([SYMBOL_KIND_GLOBAL, WASM_SYMBOL_UNDEFINED]);
                uleb(&mut table, u64::from(index_of[s]));
            }
            Symbol::Tag { .. } => {
                table.extend([SYMBOL_KIND_TAG, WASM_SYMBOL_UNDEFINED]);
                uleb(&mut table, u64::from(index_of[s]));
            }
            Symbol::Data { object } => {
                // Flags, name, segment, offset in it, size.
                let one = &objects[*object];
                table.push(SYMBOL_KIND_DATA);
                uleb(&mut table, u64::from(symbol_flags(one.binding, one.hidden) | no_strip(&one.name)));
                name(&mut table, &one.name);
                uleb(&mut table, *object as u64);
                uleb(&mut table, 0);
                uleb(&mut table, one.bytes.len() as u64);
            }
            Symbol::UndefinedData { name: one } => {
                table.extend([SYMBOL_KIND_DATA, WASM_SYMBOL_UNDEFINED]);
                name(&mut table, one);
            }
            Symbol::Table => {
                // Undefined, named by its import; kept for the function
                // addresses.
                table.push(SYMBOL_KIND_TABLE);
                uleb(
                    &mut table,
                    u64::from(WASM_SYMBOL_UNDEFINED | if address_taken { WASM_SYMBOL_NO_STRIP } else { 0 }),
                );
                uleb(&mut table, u64::from(index_of[s]));
            }
        }
    }
    // The first section after the data is the first debug section.
    let first_debug = SECTION_INDEX_CODE
        + u64::from(!slots.is_empty())
        + u64::from(!objects.is_empty())
        + 1
        + u64::from(!objects.is_empty());
    for s in 0..debug.len() {
        table.extend([SYMBOL_KIND_SECTION, WASM_SYMBOL_BINDING_LOCAL]);
        uleb(&mut table, first_debug + s as u64);
    }
    payload.push(WASM_SYMBOL_TABLE);
    uleb_padded(&mut payload, table.len() as u32);
    payload.extend_from_slice(&table);
    if !objects.is_empty() {
        let mut info = Vec::new();
        uleb(&mut info, objects.len() as u64);
        for one in objects {
            name(&mut info, &one.segment_name());
            uleb(&mut info, u64::from(one.align));
            let retained = if data.retained.contains(&one.name) { WASM_SEG_FLAG_RETAIN } else { 0 };
            uleb(&mut info, u64::from(one.strings) | retained);
        }
        payload.push(WASM_SEGMENT_INFO);
        uleb_padded(&mut payload, info.len() as u32);
        payload.extend_from_slice(&info);
    }
    if !data.init_funcs.is_empty() {
        let mut inits = Vec::new();
        uleb(&mut inits, data.init_funcs.len() as u64);
        for (priority, function) in &data.init_funcs {
            uleb(&mut inits, u64::from(*priority));
            uleb(&mut inits, position(function) as u64);
        }
        payload.push(WASM_INIT_FUNCS);
        uleb_padded(&mut payload, inits.len() as u32);
        payload.extend_from_slice(&inits);
    }
    custom(&mut out, "linking", &payload);

    let code_section = SECTION_INDEX_CODE + u64::from(!slots.is_empty()) + u64::from(!objects.is_empty());
    if !code_relocs.is_empty() {
        payload.clear();
        uleb(&mut payload, code_section);
        uleb(&mut payload, code_relocs.len() as u64);
        for &(offset, s, kind, addend) in &code_relocs {
            payload.push(kind.code());
            uleb(&mut payload, offset as u64);
            uleb(&mut payload, s as u64);
            if matches!(kind, RelocKind::MemoryAddrLeb | RelocKind::MemoryAddrSleb) {
                sleb(&mut payload, addend);
            }
        }
        custom(&mut out, "reloc.CODE", &payload);
    }
    if !data_relocs.is_empty() {
        payload.clear();
        uleb(&mut payload, code_section + 1);
        uleb(&mut payload, data_relocs.len() as u64);
        for &(offset, s, addend, table) in &data_relocs {
            payload.push(if table { R_WASM_TABLE_INDEX_I32 } else { R_WASM_MEMORY_ADDR_I32 });
            uleb(&mut payload, offset as u64);
            uleb(&mut payload, s as u64);
            if !table {
                sleb(&mut payload, addend);
            }
        }
        custom(&mut out, "reloc.DATA", &payload);
    }

    for (s, one) in debug.iter().enumerate() {
        if one.relocs.is_empty() {
            continue;
        }
        payload.clear();
        uleb(&mut payload, first_debug + s as u64);
        uleb(&mut payload, one.relocs.len() as u64);
        for reloc in &one.relocs {
            let (code, symbol) = match &reloc.target {
                DebugTarget::Function(function) => (R_WASM_FUNCTION_OFFSET_I32, position(function)),
                DebugTarget::Section(i) => (R_WASM_SECTION_OFFSET_I32, symbols.len() + i),
            };
            payload.push(code);
            uleb(&mut payload, reloc.offset as u64);
            uleb(&mut payload, symbol as u64);
            sleb(&mut payload, reloc.addend);
        }
        custom(&mut out, &format!("reloc.{}", one.name), &payload);
    }

    payload.clear();
    // No feature, no section.
    let features: Vec<&str> = features.names().collect();
    if !features.is_empty() {
        uleb(&mut payload, features.len() as u64);
        for feature in features {
            payload.push(b'+');
            name(&mut payload, feature);
        }
        custom(&mut out, "target_features", &payload);
    }
    out
}
