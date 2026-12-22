//! A stack object filled to its end is given whole words, and so is the fill.
//!
//! # How it works
//! An `llvm.memset` of constant length that ends where its `alloca` ends may
//! write past the object once the object is longer: nothing reads the added
//! bytes. The object grows to a multiple of the unit it is filled in, and each
//! such fill that starts a whole number of units into it grows by the same
//! bytes. A fill that stops short of the end keeps its length: the bytes after
//! it are the program's. So does a volatile one.
//!
//! The unit is the one that makes the fill fewer steps:
//! - of a fill the target expands to stores (`Tuning::memset_store_limit`), the
//!   widest native integer, where the end takes two stores or more: one narrow
//!   store costs no more than the wide one in its place.
//! - of a longer one, what the target's fill writes at once
//!   (`Tti::fill_cell_bytes`): a dword on x86, a word in real mode at size,
//!   where `rep stosd` is longer than `rep stosw`, a byte where the target has
//!   no wider fill.
//!
//! DEVIATE FILL-PAD (owner x86-m16, exit 2027-03-13, re-measure by 2027-01-14,
//! row FILL-PAD): the pin pads no stack object; its
//! `TargetTransformInfo::getNumBytesToPadGlobalArray` does this for a global
//! array a `memcpy` reads, on ARM only.
//!
//! # Example
//! In x86 real mode at speed,
//!
//! ```text
//! %t = alloca [903 x i16], align 2
//! call void @llvm.memset.p0.i16(ptr %t, i8 0, i16 1806, i1 false)
//! ```
//!
//! becomes
//!
//! ```text
//! %t = alloca [1808 x i8], align 2
//! call void @llvm.memset.p0.i16(ptr %t, i8 0, i16 1808, i1 false)
//! ```
//!
//! which is 452 `stosd`, not 903 `stosw`.
//!
//! # Runs
//! In `cgpaddr`, before `cgpmemalign`: after every pass that splits an `alloca`
//! or shortens a fill.

use llrm_mir::context::Context;
use llrm_mir::datalayout::DataLayout;
use llrm_mir::instructioncost::is_static_alloca;
use llrm_mir::intrinsics::Intrinsic;
use llrm_mir::module::{Function, GlobalValue, InstId, Operand};
use llrm_mir::opcode::Opcode;
use llrm_mir::types::{Type, TypeId};
use llrm_mir::valuetracking::objectsize::{ObjectSizeOpts, get_base_object_size};
use llrm_mir::valuetracking::{Query, pointer_base_with_constant_offset};

/// The operands of `llvm.memset`.
const LENGTH: usize = 2;
const VOLATILE: usize = 3;

/// A fill that ends where its stack object ends.
struct Fill {
    call: InstId,
    object: InstId,
    /// The object's bytes.
    size: u64,
    align: u64,
    length: u64,
    /// The type of the length.
    width: TypeId,
}

/// Whether any stack object of `function` was padded with its fills. `stores`
/// is the most stores the target expands a constant fill to, `cell` the bytes a
/// longer one writes at once at an alignment.
pub fn padded(
    context: &Context,
    layout: &DataLayout,
    globals: &[GlobalValue],
    stores: usize,
    cell: &dyn Fn(u64) -> u64,
    function: &mut Function,
) -> bool {
    let word = u64::from(layout.largest_legal_integer() / 8).max(1);
    let mut fills: Vec<(Fill, u64)> = {
        let function: &Function = function;
        let query = Query { globals, ..Query::bare(context, function, layout) };
        function
            .walk()
            .filter_map(|(_, call)| fill_to_the_end(&query, call))
            .filter_map(|fill| {
                let unit = unit_of(fill.length, word, stores).unwrap_or_else(|| cell(fill.align));
                let pads = fill.size % unit != 0 && (fill.size - fill.length) % unit == 0;
                pads.then(|| (fill, unit))
            })
            .collect()
    };
    // An object takes the widest unit of its fills: the last to grow it.
    fills.sort_by_key(|(_, unit)| *unit);
    for (fill, unit) in &fills {
        let pad = fill.size.next_multiple_of(*unit) - fill.size;
        grow(context, function, fill, fill.size + pad);
        let length = Operand::Constant(context.int(fill.width, i128::from(fill.length + pad)));
        function.set_operand(fill.call, LENGTH, length);
    }
    !fills.is_empty()
}

/// The unit a fill of `length` bytes the target expands to at most `stores`
/// stores is padded to: `word`, or a byte where its end is one store. None for
/// a longer fill.
fn unit_of(
    length: u64,
    word: u64,
    stores: usize,
) -> Option<u64> {
    let end = u64::from((length % word).count_ones());
    (length / word + end <= stores as u64).then_some(if end > 1 { word } else { 1 })
}

/// `call` as a fill, not volatile, of the last bytes of a static `alloca`.
fn fill_to_the_end(
    query: &Query,
    call: InstId,
) -> Option<Fill> {
    let function = query.function;
    let instruction = function.instruction(call);
    if query.intrinsic(call) != Some(Intrinsic::MemSet) {
        return None;
    }
    let number = |index: usize| query.int_constant(instruction.operands[index]).map(|(bits, _)| bits);
    if number(VOLATILE)? != 0 {
        return None;
    }
    let length = u64::try_from(number(LENGTH)?).ok()?;
    let (base, offset) =
        pointer_base_with_constant_offset(query.context(), query.layout, function, instruction.operands[0]);
    let (object, allocation) = query.instruction_of(base)?;
    let Opcode::Alloca { allocated, align, .. } = allocation.opcode else { return None };
    if !is_static_alloca(function, object) {
        return None;
    }
    let align = align.unwrap_or_else(|| query.layout.align(&query.context().types, allocated));
    let size = get_base_object_size(query, base, ObjectSizeOpts::default())?;
    let width = query.type_of(instruction.operands[LENGTH])?;
    let ends = u64::try_from(offset).ok()?.checked_add(length)? == size;
    ends.then_some(Fill { call, object, size, align, length, width })
}

/// Makes the object of `fill` one of `size` bytes, at the alignment it had.
fn grow(
    context: &Context,
    function: &mut Function,
    fill: &Fill,
    size: u64,
) {
    let Opcode::Alloca { address_space, .. } = function.instruction(fill.object).opcode else {
        unreachable!("a fill's object is an alloca")
    };
    let byte = context.types.int(8);
    let bytes = context.types.intern(Type::Array { element: byte, count: size });
    let align = Some(fill.align);
    function.set_operands(fill.object, Vec::new());
    function.set_opcode(fill.object, Opcode::Alloca { allocated: bytes, align, address_space });
}
