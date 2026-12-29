//! A constant as the bytes it occupies in memory, and the pointers in them.
//!
//! What every target's data section needs of a global's initializer: the
//! layout is the module's data layout (sizes, struct offsets, byte order); what
//! a symbol is called in the object is the caller's.

use crate::context::signed;
use crate::datalayout::DataLayout;
use crate::opcode::CastOp;
use crate::structors::Structors;
use crate::{ConstantExpr, ConstantId, ConstantKind, FloatKind, GlobalKind, Linkage, Module, Type, TypeId};

/// A pointer in a constant's bytes: where, to what, and the addend.
#[derive(Clone, Debug)]
pub struct Reloc {
    pub at: usize,
    pub symbol: String,
    pub addend: i64,
}

/// Writes constant `id` of type `ty` into `out` at `at`; the pointers go to
/// `relocs`, named by `symbol_of`. Bytes it does not write stay as they are
/// (zero for `zeroinitializer`, `undef`, `poison` and `null`).
pub struct Writer<'a> {
    pub module: &'a Module,
    pub layout: &'a DataLayout,
    pub symbol_of: &'a dyn Fn(&str) -> String,
    /// What the address of a block is called, for a target that can name one
    /// (`GetBlockAddressSymbol`); none refuses a `blockaddress`.
    pub block_symbol: Option<&'a dyn Fn(crate::context::GlobalId, crate::module::BlockId) -> String>,
}

impl Writer<'_> {
    pub fn write(
        &self,
        id: ConstantId,
        ty: TypeId,
        out: &mut [u8],
        at: usize,
        relocs: &mut Vec<Reloc>,
    ) -> Result<(), String> {
        let context = &self.module.context;
        let types = &context.types;
        let constant = context.get(id);
        match (&constant.kind, types.get(ty)) {
            (ConstantKind::Zero | ConstantKind::Null | ConstantKind::Undef | ConstantKind::Poison, _) => Ok(()),
            (ConstantKind::Int(value), Type::Int(bits)) => {
                let bytes = (*bits as usize).div_ceil(8);
                self.put(out, at, &value.to_le_bytes()[..bytes]);
                Ok(())
            }
            // The layout's image of the 80 bits ([`DataLayout::f80_bytes`]),
            // already in memory order: not through `put`, which swaps a
            // little-endian slice.
            (kind, Type::Float(FloatKind::X86Fp80)) => {
                let number = crate::fp80::value(kind).ok_or("an x86_fp80 global of a kind that is not a number")?;
                let image = self.layout.f80_bytes(number.to_bits());
                out[at..at + image.len()].copy_from_slice(&image);
                Ok(())
            }
            (ConstantKind::Float(bits), Type::Float(kind)) => {
                let bytes = match kind {
                    FloatKind::Float => 4,
                    FloatKind::Double => 8,
                    other => return Err(format!("a global of type {other:?}")),
                };
                self.put(out, at, &bits.to_le_bytes()[..bytes]);
                Ok(())
            }
            (ConstantKind::Float128(bits), Type::Float(FloatKind::F128)) => {
                self.put(out, at, &bits.to_le_bytes());
                Ok(())
            }
            // The bytes are the memory image of an `[N x i8]` (`c"..."`, a data
            // object's image): copied as they are. Wider elements would need
            // the layout's byte order, and nothing builds that.
            (ConstantKind::Bytes(data), Type::Array { element, .. }) if matches!(types.get(*element), Type::Int(8)) => {
                out[at..at + data.len()].copy_from_slice(data);
                Ok(())
            }
            (ConstantKind::Bytes(_), ty) => Err(format!("a byte-backed constant of type {ty:?}, not an i8 array")),
            (ConstantKind::Aggregate(members), Type::Array { element, .. }) => {
                let stride = self.layout.alloc_size(types, *element) as usize;
                for (index, member) in members.iter().enumerate() {
                    self.write(*member, *element, out, at + index * stride, relocs)?;
                }
                Ok(())
            }
            (ConstantKind::Aggregate(members), _) if types.fields(ty).is_some() => {
                let (_, offsets) = self.layout.struct_layout(types, ty);
                let fields = types.fields(ty).expect("a struct").to_vec();
                for (index, member) in members.iter().enumerate() {
                    self.write(*member, fields[index], out, at + offsets[index] as usize, relocs)?;
                }
                Ok(())
            }
            (ConstantKind::Expr(ConstantExpr::BlockAddress { function, block }), Type::Pointer(_)) => {
                let Some(symbol_of) = self.block_symbol else {
                    return Err("a blockaddress in a constant: this target has no symbol for a block".into());
                };
                // The block the address follows to, or LLVM's `inttoptr 1`
                // where it is gone.
                let target = match &self.module.global(*function).kind {
                    GlobalKind::Function(target) => target.resolve_block_address(*block),
                    _ => None,
                };
                match target {
                    Some(block) => relocs.push(Reloc { at, symbol: symbol_of(*function, block), addend: 0 }),
                    None => {
                        let bytes = self.layout.pointer(0).bits as usize / 8;
                        self.put(out, at, &1u64.to_le_bytes()[..bytes]);
                    }
                }
                Ok(())
            }
            // `inttoptr (iN n)`: the number itself, as an expanded block
            // address is (`IndirectBrExpandPass`).
            (ConstantKind::Expr(ConstantExpr::Cast { op: CastOp::IntToPtr, value }), Type::Pointer(_))
                if matches!(context.get(*value).kind, ConstantKind::Int(_)) =>
            {
                let ConstantKind::Int(number) = context.get(*value).kind else { unreachable!() };
                let bytes = self.layout.pointer(0).bits as usize / 8;
                self.put(out, at, &number.to_le_bytes()[..bytes]);
                Ok(())
            }
            // `ptrtoint` into a slot of the pointer's own size is the address
            // (`AsmPrinter::lowerConstant`). The pin also takes a narrower
            // slot and a narrower relocation; none is made here.
            (ConstantKind::Expr(ConstantExpr::Cast { op: CastOp::PtrToInt, value }), Type::Int(bits))
                if matches!(
                    types.get(context.get(*value).ty),
                    Type::Pointer(space) if self.layout.pointer(*space).bits == *bits
                ) =>
            {
                self.write(*value, context.get(*value).ty, out, at, relocs)
            }
            (ConstantKind::Global(global), Type::Pointer(_)) => {
                let name = self.module.global(*global).name.owned().ok_or("an unnamed global")?;
                relocs.push(Reloc { at, symbol: (self.symbol_of)(&name), addend: 0 });
                Ok(())
            }
            (ConstantKind::Expr(ConstantExpr::GetElementPtr { source, operands, .. }), Type::Pointer(_)) => {
                let base = context.get(operands[0]);
                let ConstantKind::Global(global) = base.kind else {
                    return Err("a constant gep on a non-global".into());
                };
                let mut indices = Vec::new();
                for &index in &operands[1..] {
                    let index = context.get(index);
                    indices.push(match index.kind {
                        ConstantKind::Int(value) => Some(signed(value, types.int_bits(index.ty).unwrap_or(64))),
                        ConstantKind::Zero => Some(0),
                        _ => return Err("a constant gep with a variable index".into()),
                    });
                }
                let (offset, variable) = self.layout.collect_offset(types, *source, &indices);
                if !variable.is_empty() {
                    return Err("a constant gep with a variable index".into());
                }
                let name = self.module.global(global).name.owned().ok_or("an unnamed global")?;
                relocs.push(Reloc { at, symbol: (self.symbol_of)(&name), addend: offset as i64 });
                Ok(())
            }
            (kind, ty) => Err(format!("the global initializer {kind:?} of type {ty:?}")),
        }
    }

    /// `little`, the value's low bytes first, in the layout's byte order.
    fn put(
        &self,
        out: &mut [u8],
        at: usize,
        little: &[u8],
    ) {
        let target = &mut out[at..at + little.len()];
        target.copy_from_slice(little);
        if self.layout.big_endian {
            target.reverse();
        }
    }
}

/// How an object exports a global of some linkage: not at all, as a
/// definition another may replace, or plainly.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Export {
    Local,
    Weak,
    Public,
}

impl Export {
    pub fn of(linkage: Linkage) -> Self {
        match linkage {
            Linkage::Internal | Linkage::Private => Export::Local,
            Linkage::Weak
            | Linkage::WeakOdr
            | Linkage::LinkOnce
            | Linkage::LinkOnceOdr
            | Linkage::Common
            | Linkage::ExternWeak => Export::Weak,
            _ => Export::Public,
        }
    }
}

/// One global variable with an initializer, laid out.
#[derive(Clone, Debug)]
pub struct Variable {
    /// The name in the IR.
    pub name: String,
    pub linkage: Linkage,
    pub export: Export,
    pub bytes: Vec<u8>,
    pub relocs: Vec<Reloc>,
    pub align: usize,
    pub constant: bool,
    /// Only zeros and no pointers: a section without contents holds it.
    pub zero: bool,
    /// The section of a nameless table of functions the loader calls
    /// (`Structors::section`).
    pub loader_section: Option<String>,
}

impl Variable {
    /// Whether a section without contents (`.bss`) holds it.
    pub fn uninitialized(&self) -> bool {
        uninitialized(self.zero, self.constant)
    }
}

/// `TargetLoweringObjectFile::getKindForGlobal`'s BSS: a variable of zeros.
fn uninitialized(
    zero: bool,
    constant: bool,
) -> bool {
    zero && !constant
}

/// `variable`, which is `list`, as a table of function pointers for each
/// priority, lowest first: the function of each `{ i32 priority, ptr function,
/// ptr data }` entry (`3 * pointer` bytes), in order within one, as
/// `AsmPrinter::emitXXStructorList` sorts them; an entry without a function is
/// dropped.
fn structor_tables(
    variable: &Variable,
    list: Structors,
    pointer: usize,
    big_endian: bool,
) -> Vec<Variable> {
    let size = 3 * pointer;
    let mut entries: Vec<(u32, &Reloc)> = variable
        .bytes
        .chunks(size)
        .enumerate()
        .filter_map(|(index, entry)| {
            let function = variable.relocs.iter().find(|reloc| reloc.at == index * size + pointer)?;
            let priority: [u8; 4] = entry[..4].try_into().ok()?;
            Some((if big_endian { u32::from_be_bytes(priority) } else { u32::from_le_bytes(priority) }, function))
        })
        .collect();
    entries.sort_by_key(|(priority, _)| *priority);
    entries
        .chunk_by(|(one, _), (other, _)| one == other)
        .map(|entries| Variable {
            name: String::new(),
            linkage: Linkage::Internal,
            export: Export::Local,
            bytes: vec![0; entries.len() * pointer],
            relocs: entries
                .iter()
                .enumerate()
                .map(|(index, (_, function))| Reloc { at: index * pointer, ..(*function).clone() })
                .collect(),
            align: pointer,
            constant: false,
            zero: false,
            loader_section: Some(list.section(entries[0].0)),
        })
        .collect()
}

/// Every global variable `module` defines. `llvm.used` and
/// `llvm.compiler.used` are for the compiler and the linker only and are left
/// out; `llvm.global_ctors` and `llvm.global_dtors` are tables of function
/// pointers.
pub fn variables(
    module: &Module,
    layout: &DataLayout,
    symbol_of: &dyn Fn(&str) -> String,
) -> Result<Vec<Variable>, String> {
    variables_with_blocks(module, layout, symbol_of, None)
}

/// [`variables`] for a target that names the address of a block.
pub fn variables_with_blocks(
    module: &Module,
    layout: &DataLayout,
    symbol_of: &dyn Fn(&str) -> String,
    block_symbol: Option<&dyn Fn(crate::context::GlobalId, crate::module::BlockId) -> String>,
) -> Result<Vec<Variable>, String> {
    let types = &module.context.types;
    let mut out = Vec::new();
    for global in &module.globals {
        let GlobalKind::Variable(variable) = &global.kind else { continue };
        let Some(initializer) = variable.initializer else { continue };
        let name = global.name.owned().ok_or("an unnamed variable")?;
        if matches!(name.as_str(), "llvm.used" | "llvm.compiler.used") {
            continue;
        }
        let size = layout.alloc_size(types, variable.ty) as usize;
        let mut bytes = vec![0u8; size];
        let mut relocs = Vec::new();
        Writer { module, layout, symbol_of, block_symbol }.write(
            initializer,
            variable.ty,
            &mut bytes,
            0,
            &mut relocs,
        )?;
        let zero = relocs.is_empty() && bytes.iter().all(|byte| *byte == 0);
        let place = crate::datalayout::Placement::bss(uninitialized(zero, variable.constant));
        let in_section = module.sections.contains_key(&name);
        let align = layout.global_align(
            types,
            variable.ty,
            variable.align,
            in_section,
            true,
            true,
            place,
            variable.align_if_free,
        ) as usize;
        let list = Structors::of(&name);
        let variable = Variable {
            name,
            linkage: global.linkage,
            export: Export::of(global.linkage),
            bytes,
            relocs,
            align: align.max(1),
            constant: variable.constant,
            zero,
            loader_section: None,
        };
        match list {
            Some(list) => {
                let pointer = layout.pointer(0).bits as usize / 8;
                out.extend(structor_tables(&variable, list, pointer, layout.big_endian));
            }
            None => out.push(variable),
        }
    }
    Ok(out)
}

/// The order a section lays its items down in when size is preferred: by
/// decreasing alignment, the module's order among equals, so no narrow item
/// pads the wider one after it and the widest start the section.
///
/// DEVIATE DATA-ORDER-OS x86-m16 2027-03-31: the pin's AsmPrinter emits
/// globals in the module's order (`emitGlobalVariable` over `M.globals()`),
/// padding each to its alignment; at -Os the padding is bytes saved for
/// nothing. Exit: the Os bytes stage over the m16 programs, with this order
/// off, no longer exceeds it (+24 B over 3 of 244 at 657263c9c5, none smaller,
/// 2026-12-24), or the pin orders globals by alignment.
pub fn size_first<T>(
    items: &mut [T],
    align: impl Fn(&T) -> u64,
) {
    items.sort_by_key(|one| std::cmp::Reverse(align(one)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A word between two dwords padded 2 bytes before the second, and a
    /// byte first padded 3: laid down widest first, neither pads.
    #[test]
    fn test_size_first_lays_the_widest_down_first_and_keeps_order_among_equals() {
        let mut items = [("b", 1), ("w", 2), ("d1", 4), ("w2", 2), ("d2", 4)];
        size_first(&mut items, |one| one.1);
        assert_eq!(items.map(|one| one.0), ["d1", "d2", "w", "w2", "b"]);
    }

    fn bytes_of(
        text: &str,
        name: &str,
    ) -> Vec<u8> {
        let module = crate::parse::module(text).expect("parses");
        let layout = DataLayout::parse(module.datalayout.as_deref().expect("a datalayout")).expect("a layout");
        let symbol_of = |name: &str| name.to_owned();
        let all = variables(&module, &layout, &symbol_of).expect("laid out");
        all.into_iter().find(|one| one.name == name).expect("the variable").bytes
    }

    /// The byte order is the data layout's: an i32 and an i16 in an `E`
    /// layout start with their most significant byte, and in an `e` layout
    /// with the least. Without the layout's order every target wrote the
    /// little-endian bytes (m68k's `-2` would have read back as `-1`).
    #[test]
    fn integers_are_written_in_the_layouts_byte_order() {
        let body = "@w = global i16 258\n@l = global i32 16909060\n";
        let big =
            format!("target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"\n{body}");
        let little = format!("target datalayout = \"e-m:e-p:32:32-i64:32-n8:16:32\"\n{body}");
        assert_eq!(bytes_of(&big, "w"), [1, 2]);
        assert_eq!(bytes_of(&big, "l"), [1, 2, 3, 4]);
        assert_eq!(bytes_of(&little, "w"), [2, 1]);
        assert_eq!(bytes_of(&little, "l"), [4, 3, 2, 1]);
    }

    /// A struct initializer holding `(uint32_t)(uintptr_t)array` was refused
    /// by m68k and arm64: QuickrBasic `plat/dos32/pmem.c` and `psys.c` did not
    /// compile.
    #[test]
    fn a_pointer_sized_ptrtoint_is_the_address_it_converts() {
        let module = crate::parse::module(
            "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"\n\
             @g = global [4 x i8] zeroinitializer\n\
             @r = global i32 ptrtoint (ptr getelementptr (i8, ptr @g, i32 2) to i32)\n",
        )
        .expect("parses");
        let layout = DataLayout::parse(module.datalayout.as_deref().expect("a datalayout")).expect("a layout");
        let all = variables(&module, &layout, &|name| name.to_owned()).expect("laid out");
        let relocs = &all.iter().find(|one| one.name == "r").expect("the variable").relocs;
        assert_eq!(relocs.len(), 1);
        assert_eq!((relocs[0].at, relocs[0].symbol.as_str(), relocs[0].addend), (0, "g", 2));
    }

    /// The address of a deleted block is the pointer 1 in the layout's byte
    /// order: m68k wrote it as the bytes 1, 0, 0, 0.
    #[test]
    fn the_address_of_a_deleted_block_is_one_in_the_layouts_byte_order() {
        for (order, expected) in [("E", [0, 0, 0, 1]), ("e", [1, 0, 0, 0])] {
            let mut module = crate::parse::module(&format!(
                "target datalayout = \"{order}-p:32:16:32-n8:16:32\"\n\
                 @t = global [1 x ptr] [ptr blockaddress(@f, %gone)]\n\
                 define void @f() {{\nb0:\n  ret void\ngone:\n  ret void\n}}\n"
            ))
            .expect("parses");
            let layout = DataLayout::parse(module.datalayout.as_deref().expect("a datalayout")).expect("a layout");
            let function = module.function_mut("f").expect("@f").1;
            let gone = function.layout()[1];
            let last = function.terminator(gone).expect("its ret");
            function.erase(last).expect("no use left");
            function.erase_block(gone).expect("an empty block");
            let all =
                variables_with_blocks(&module, &layout, &|name| name.to_owned(), Some(&|_, _| "block".to_owned()))
                    .expect("laid out");
            let table = all.iter().find(|one| one.name == "t").expect("the variable");
            assert_eq!((&table.bytes[..], table.relocs.len()), (&expected[..], 0), "{order}");
        }
    }

    /// `ConstantKind::Bytes` is the image of an `[N x i8]`; given a wider
    /// element type its bytes would be copied in the order they were made in,
    /// wrong on a big-endian target. It is refused, not copied.
    #[test]
    fn a_byte_backed_constant_of_wider_elements_is_refused() {
        let module = crate::parse::module(
            "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"\n",
        )
        .expect("parses");
        let layout = DataLayout::parse(module.datalayout.as_deref().expect("a datalayout")).expect("a layout");
        let (i8, i16) = (module.context.types.int(8), module.context.types.int(16));
        let narrow = module.context.types.intern(Type::Array { element: i8, count: 2 });
        let wide = module.context.types.intern(Type::Array { element: i16, count: 2 });
        let symbol_of = |name: &str| name.to_owned();
        let mut out = [0u8; 4];
        let mut relocs = Vec::new();
        let ok = module.context.constant(crate::Constant { ty: narrow, kind: ConstantKind::Bytes(vec![1, 2]) });
        let bad = module.context.constant(crate::Constant { ty: wide, kind: ConstantKind::Bytes(vec![1, 2, 3, 4]) });
        let writer = Writer { module: &module, layout: &layout, symbol_of: &symbol_of, block_symbol: None };
        assert!(writer.write(ok, narrow, &mut out, 0, &mut relocs).is_ok());
        assert_eq!(out[..2], [1, 2]);
        assert!(writer.write(bad, wide, &mut out, 0, &mut relocs).is_err(), "copied unswapped");
    }
}
