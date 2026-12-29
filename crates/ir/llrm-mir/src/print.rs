//! Writes MIR as LLVM's assembly language, following LLVM's `AsmWriter`
//! except that function attributes are written inline, not as `#N` groups.

use std::fmt::{self, Write};

/// MIR keeps a `llvm.experimental.noalias.scope.decl` call's node as this
/// attachment and the call without operands; the pin's text has it as the
/// argument, `(metadata !N)`.
pub(crate) const SCOPE_DECL_KIND: &str = "noalias.scope.decl";
pub(crate) const SCOPE_DECL_NAME: &str = "llvm.experimental.noalias.scope.decl";

use crate::apfloat::{ApFloat, IEEE_DOUBLE, IEEE_QUAD};
use crate::context::{Constant, ConstantExpr, ConstantId, ConstantKind, Context, GlobalId, signed};
use crate::fpclass::RoundingMode;
use crate::hash::HashMap;
use crate::lexer::is_name;
use crate::metadatakind::MetadataKind;
use crate::module::{
    Alias, BlockId, DebugWhat, Function, GlobalKind, GlobalValue, InstId, LINKAGE, Linkage, MetadataId,
    MetadataOperand, Module, Operand, Special, UnnamedAddr, VISIBILITY, ValueId, Visibility,
};
use crate::opcode::{
    AtomicKind, Attribute, CAST, Clause, FLOAT_PREDICATE, INT_PREDICATE, Opcode, RMW_OPS, Tail, spelling,
};
use crate::types::{FloatKind, Type, TypeId, struct_text};

/// Each function with a body, by name, as [`module`] prints it.
pub fn functions(module: &Module) -> Vec<(String, String)> {
    let printer = Printer::of(module);
    module
        .globals
        .iter()
        .enumerate()
        .filter_map(|(at, global)| match &global.kind {
            GlobalKind::Function(function) if !function.is_declaration() => {
                Some((global.name.as_deref().unwrap_or_default().to_owned(), printer.function(at, global, function)))
            }
            _ => None,
        })
        .collect()
}

/// [`module`] in parts, for what is kept by some of them.
pub struct Parts {
    /// Each global in order, by the name [`symbol`] gives it.
    pub globals: Vec<(String, String)>,
    /// The line of each metadata node, in order.
    pub nodes: Vec<String>,
    /// The rest, which the code of every function may read: the layout, the
    /// types, aliases and the lists of nodes by name.
    pub around: String,
}

pub fn parts(module: &Module) -> Parts {
    let printer = Printer::of(module);
    let globals = module
        .globals
        .iter()
        .enumerate()
        .map(
            |(at, global)| {
                let text = match &global.kind {
                    GlobalKind::Function(function) => printer.function(at, global, function),
                    GlobalKind::Variable(_) => printer.placed_variable(module, at, global),
                };
                (printer.globals[at].trim_start_matches('@').trim_matches('"').to_owned(), text)
            },
        );
    Parts {
        globals: globals.collect(),
        nodes: nodes(&printer, module).collect(),
        around: printed(&printer, module, false),
    }
}

/// `name` as a text names it after its `@`, without the quotes.
pub fn symbol(name: &str) -> String {
    quoted(name).trim_matches('"').to_owned()
}

pub fn module(module: &Module) -> String {
    printed(&Printer::of(module), module, true)
}

/// `module` as a text, or, but for `globals`, without its functions, variables
/// and metadata nodes.
fn printed(
    printer: &Printer,
    module: &Module,
    globals: bool,
) -> String {
    let mut out = String::new();
    if let Some(layout) = &module.datalayout {
        let _ = writeln!(out, "target datalayout = {}", string(layout.as_bytes()));
    }
    let types = &module.context.types;
    section(
        &mut out,
        types
            .named
            .iter()
            .map(
                |(name, body)| {
                    let text = match body {
                        None => "opaque".to_owned(),
                        Some(body) => struct_text(
                            &body.fields.iter().map(|&one| types.display(one)).collect::<Vec<_>>().join(", "),
                            body.packed,
                        ),
                    };
                    format!("%{} = type {text}\n", quoted(name))
                },
            ),
    );
    section(&mut out, module.comdats.iter().map(|(name, kind)| format!("${} = comdat {kind}\n", quoted(name))));
    section(
        &mut out,
        module
            .globals
            .iter()
            .enumerate()
            .filter(|(_, one)| globals && matches!(one.kind, GlobalKind::Variable(_)))
            .map(|(at, one)| printer.placed_variable(module, at, one)),
    );
    section(&mut out, module.aliases.iter().map(|one| printer.alias(one)));
    for (at, global) in module.globals.iter().enumerate() {
        if let GlobalKind::Function(function) = &global.kind
            && globals
        {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(&printer.function(at, global, function));
        }
    }
    section(
        &mut out,
        module
            .named_metadata
            .iter()
            .map(
                |(name, nodes)| {
                    let list = nodes.iter().map(|one| format!("!{}", one.0)).collect::<Vec<_>>().join(", ");
                    format!("!{name} = !{{{list}}}\n")
                },
            ),
    );
    if globals {
        section(&mut out, nodes(printer, module));
    }
    out
}

/// The line of each metadata node, in order.
fn nodes<'m>(
    printer: &'m Printer<'m>,
    module: &'m Module,
) -> impl Iterator<Item = String> + 'm {
    module
        .metadata
        .iter()
        .enumerate()
        .map(
            move |(at, node)| match module.special.get(&MetadataId(at as u32)) {
                Some(special) => format!(
                    "!{at} = {}!{}({})\n",
                    if node.distinct { "distinct " } else { "" },
                    special.kind,
                    printer.special_operands(special, &node.operands)
                ),
                None => format!(
                    "!{at} = {}!{{{}}}\n",
                    if node.distinct { "distinct " } else { "" },
                    printer.metadata_operands(&node.operands)
                ),
            },
        )
}

/// `function`'s blocks, naming globals by index: two bodies print alike
/// when they are the same up to value and block numbering.
pub fn body(
    context: &Context,
    function: &Function,
) -> String {
    let mut out = String::new();
    let _ = Printer { context, globals: Vec::new(), comdats: Vec::new(), module: None, labels: Default::default() }
        .blocks(&mut out, function, &Slots::new(function));
    out
}

/// A 128-bit digest (not a cryptographic one) of what `body` prints, without
/// printing it: the same for two bodies that print alike (up to value and block
/// numbering), and, but for a collision of 2^-128, different for two that do
/// not. The fixed point keeps one of every state it has been in to know a
/// cycle, and a printed body (formatted a line at a time, then held and
/// compared) was 1.4% of a d_faces compile.
pub fn fingerprint(function: &Function) -> u128 {
    crate::counts::bump(crate::counts::Event::Fingerprints);
    printed_digest(function)
}

/// [`fingerprint`], for a check: not counted as the pipeline's own.
pub(crate) fn printed_digest(function: &Function) -> u128 {
    use std::hash::{Hash, Hasher};

    /// Two multiply-and-rotate hashes (rustc's Fx) with different salts and
    /// multipliers, both fed what the other is: not keyed, for input no one
    /// chooses against it.
    struct Wide(u64, u64);
    impl Wide {
        fn add(
            &mut self,
            word: u64,
        ) {
            self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
            self.1 = (self.1.rotate_left(23) ^ word).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        }
    }
    impl Hasher for Wide {
        fn write(
            &mut self,
            bytes: &[u8],
        ) {
            let mut chunks = bytes.chunks_exact(8);
            for chunk in &mut chunks {
                self.add(u64::from_le_bytes(chunk.try_into().expect("eight bytes")));
            }
            for &byte in chunks.remainder() {
                self.add(u64::from(byte));
            }
        }

        fn write_u8(
            &mut self,
            word: u8,
        ) {
            self.add(u64::from(word));
        }

        fn write_u32(
            &mut self,
            word: u32,
        ) {
            self.add(u64::from(word));
        }

        fn write_u64(
            &mut self,
            word: u64,
        ) {
            self.add(word);
        }

        fn write_usize(
            &mut self,
            word: usize,
        ) {
            self.add(word as u64);
        }

        fn finish(&self) -> u64 {
            self.0
        }
    }
    let mut digest = Wide(0, 0x2545_f491_4f6c_dd1d);
    // The slots `Slots` gives: parameters, then each block and its results in
    // layout order, a name where there is one, else the next number; what is
    // hashed is the slot where the text shows it, not where it is made.
    let mut values = crate::dense::IdMap::<ValueId, (Option<&str>, u32)>::new();
    let mut blocks = crate::dense::IdMap::<BlockId, (Option<&str>, u32)>::new();
    let mut next = 0u32;
    fn slot<'f>(
        next: &mut u32,
        given: &'f Option<String>,
    ) -> (Option<&'f str>, u32) {
        let number = *next;
        *next += u32::from(given.is_none());
        (given.as_deref(), number)
    }
    for &parameter in &function.parameters {
        values.insert(parameter, slot(&mut next, &function.value(parameter).name));
    }
    for &block in &function.layout {
        blocks.insert(block, slot(&mut next, &function.blocks[block.0 as usize].name));
        for inst in function.iter_block(block) {
            if let Some(result) = function.instruction(inst).result {
                values.insert(result, slot(&mut next, &function.value(result).name));
            }
        }
    }
    fn shown<'a>(
        slot: Option<&(Option<&'a str>, u32)>,
        raw: u32,
    ) -> (u8, &'a str, u32) {
        match slot {
            Some((Some(name), _)) => (1, name, 0),
            Some((None, number)) => (2, "", *number),
            None => (3, "", raw),
        }
    }
    let operand = |digest: &mut Wide, operand: Operand| match operand {
        Operand::Value(id) => (0u8, shown(values.get(&id), id.0)).hash(digest),
        Operand::Constant(id) => (1u8, id).hash(digest),
        Operand::Block(id) => (2u8, shown(blocks.get(&id), id.0)).hash(digest),
    };
    let mut records = crate::dense::IdMap::<InstId, Vec<&crate::module::DebugRecord>>::new();
    for record in function.debug_records() {
        records.get_or_insert_with(record.before, Vec::new).push(record);
    }
    for (index, &block) in function.layout.iter().enumerate() {
        digest.write_u8(0xb);
        if index > 0 || function.block(block).name.is_some() {
            shown(blocks.get(&block), block.0).hash(&mut digest);
        }
        for inst in function.iter_block(block) {
            for record in records.get(&inst).into_iter().flatten() {
                record.variable.hash(&mut digest);
                match record.what {
                    DebugWhat::Declare(at) => {
                        digest.write_u8(1);
                        operand(&mut digest, at);
                    }
                    DebugWhat::Value(at) => {
                        digest.write_u8(2);
                        operand(&mut digest, at);
                    }
                    DebugWhat::Args(list) => {
                        digest.write_u8(6);
                        for &one in function.debug_args(list) {
                            operand(&mut digest, one);
                        }
                    }
                    DebugWhat::Piece { value, offset, bytes } => {
                        digest.write_u8(3);
                        operand(&mut digest, value);
                        (offset, bytes).hash(&mut digest);
                    }
                    DebugWhat::GonePiece { offset, bytes } => (4u8, offset, bytes).hash(&mut digest),
                    DebugWhat::Gone => digest.write_u8(5),
                    DebugWhat::Assign { value, address, id, address_expression } => {
                        digest.write_u8(7);
                        value.is_some().hash(&mut digest);
                        address.is_some().hash(&mut digest);
                        for one in value.into_iter().chain(address) {
                            operand(&mut digest, one);
                        }
                        (id, address_expression).hash(&mut digest);
                    }
                }
            }
            let instruction = function.instruction(inst);
            instruction.opcode.hash(&mut digest);
            (instruction.ty, instruction.flags, instruction.operands.len()).hash(&mut digest);
            for &one in &instruction.operands {
                operand(&mut digest, one);
            }
            instruction.result.map(|result| shown(values.get(&result), result.0)).hash(&mut digest);
            instruction.metadata.hash(&mut digest);
        }
    }
    u128::from(digest.0) << 64 | u128::from(digest.1)
}

/// Lines under a blank line, when there are any.
fn section(
    out: &mut String,
    lines: impl Iterator<Item = String>,
) {
    let lines: Vec<String> = lines.collect();
    if !lines.is_empty() {
        if !out.is_empty() {
            out.push('\n');
        }
        lines.iter().for_each(|line| out.push_str(line));
    }
}

/// `name` as LLVM writes it after a sigil: bare when it can be, else quoted.
pub fn quoted(name: &str) -> String {
    Quoted(name).to_string()
}

/// [`quoted`], written where it is shown.
pub(crate) struct Quoted<'a>(pub &'a str);

impl fmt::Display for Quoted<'_> {
    fn fmt(
        &self,
        out: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        let name = self.0;
        let bare = !name.is_empty() && !name.as_bytes()[0].is_ascii_digit() && name.bytes().all(is_name);
        if bare { out.write_str(name) } else { out.write_str(&string(name.as_bytes())) }
    }
}

/// What `write` writes, where it is shown: a part of a line, with no string of
/// its own.
pub(crate) fn written(write: impl Fn(&mut fmt::Formatter<'_>) -> fmt::Result) -> impl fmt::Display {
    struct Written<F>(F);
    impl<F: Fn(&mut fmt::Formatter<'_>) -> fmt::Result> fmt::Display for Written<F> {
        fn fmt(
            &self,
            out: &mut fmt::Formatter<'_>,
        ) -> fmt::Result {
            self.0(out)
        }
    }
    Written(write)
}

/// `items` as `one` writes each, a comma between two.
pub(crate) fn list<'a, T>(
    items: &'a [T],
    one: impl Fn(&mut fmt::Formatter<'_>, &'a T) -> fmt::Result,
) -> impl fmt::Display {
    written(move |out| {
        items
            .iter()
            .enumerate()
            .try_for_each(
                |(at, item)| {
                    if at > 0 {
                        out.write_str(", ")?;
                    }
                    one(out, item)
                },
            )
    })
}

/// A quoted string, escaping as LLVM does.
fn string(bytes: &[u8]) -> String {
    let mut out = String::from("\"");
    for &b in bytes {
        if b == b'\\' {
            out.push_str("\\\\");
        } else if b.is_ascii_graphic() && b != b'"' || b == b' ' {
            out.push(b as char);
        } else {
            let _ = write!(out, "\\{b:02X}");
        }
    }
    out.push('"');
    out
}

/// Each global's `comdat` marker: bare when the comdat has the global's own
/// name, else `comdat($name)`.
fn comdat_markers(module: &Module) -> Vec<Option<String>> {
    module
        .globals
        .iter()
        .map(|one| {
            let own = one.name.owned()?;
            let comdat = module.comdat_of.get(&own)?;
            Some(if *comdat == own { "comdat".to_owned() } else { format!("comdat(${})", quoted(comdat)) })
        })
        .collect()
}

/// `@name`, or `@N` for the unnamed, numbered in order.
fn global_names(module: &Module) -> Vec<String> {
    let mut next = 0;
    module
        .globals
        .iter()
        .map(|one| match one.name.as_deref() {
            Some(name) => format!("@{}", quoted(name)),
            None => {
                next += 1;
                format!("@{}", next - 1)
            }
        })
        .collect()
}

/// LLVM's spelling of a floating constant: `%e` when that reads back exactly,
/// else the hex of its bits as a double.
fn float(
    kind: FloatKind,
    bits: u64,
) -> String {
    let value = match kind {
        FloatKind::Double => f64::from_bits(bits),
        FloatKind::X86Fp80 => unreachable!("an x86_fp80 constant is printed as 0xK"),
        FloatKind::Float => f64::from(f32::from_bits(bits as u32)),
        FloatKind::F128 => unreachable!("an fp128 constant is Float128, printed in hex"),
    };
    if value.is_finite() {
        let text = format!("{value:.6e}");
        let (mantissa, exponent) = text.split_once('e').expect("exponent form");
        let exponent: i32 = exponent.parse().expect("an exponent");
        let text = format!("{mantissa}e{}{:02}", if exponent < 0 { '-' } else { '+' }, exponent.abs());
        if text.parse::<f64>().is_ok_and(|back| back.to_bits() == value.to_bits()) {
            return text;
        }
    }
    format!("0x{:016X}", value.to_bits())
}

/// A float wider than a double as the pin's `writeAPFloatInternal`
/// (AsmWriter.cpp) spells it: `%e` with 6 digits when that text reads back as
/// the same value (not as the same double: 0.1 is two values), else `hex`,
/// the bits in the caller's `0xK` or `0xL` form (the pin writes `f0x`; its
/// reader takes all three, not the double's hex). The text is read as `digits
/// * 10^e` with both exact in the format and one rounding, like
/// `APFloat::convertFromString`; `reach` is the largest exponent of ten the
/// format holds exactly, past it the text is hex. The digits come from the
/// nearest double: a miss only costs the decimal form, never a wrong value.
fn wide_float(
    value: &ApFloat,
    hex: String,
    reach: i32,
) -> String {
    let exact = |number: f64| {
        let mut one = ApFloat::from_bits(IEEE_DOUBLE, u128::from(number.to_bits()));
        one.convert(value.get_semantics(), RoundingMode::NearestTiesToEven);
        one
    };
    let mut near = *value;
    near.convert(IEEE_DOUBLE, RoundingMode::NearestTiesToEven);
    let double = f64::from_bits(near.to_bits() as u64);
    if !double.is_finite() {
        return hex;
    }
    let text = format!("{double:.6e}");
    let (mantissa, exponent) = text.split_once('e').expect("exponent form");
    let negative = mantissa.starts_with('-');
    let digits: f64 = mantissa.chars().filter(char::is_ascii_digit).collect::<String>().parse().expect("digits");
    let power: i32 = exponent.parse::<i32>().expect("an exponent") - 6;
    let ten = exact(10.0);
    let scale = (0..power.unsigned_abs()).fold(exact(1.0), |one, _| one.times(&ten));
    let mut read = match power {
        p if (-reach..0).contains(&p) => exact(digits).divided_by(&scale),
        p if (0..=reach).contains(&p) => exact(digits).times(&scale),
        _ => return hex,
    };
    if negative {
        read.change_sign();
    }
    if read.bitwise_is_equal(value) {
        format!("{}e{}{:02}", mantissa, if power + 6 < 0 { '-' } else { '+' }, (power + 6).abs())
    } else {
        hex
    }
}

/// The largest power of ten an `x86_fp80`'s 64-bit significand holds exactly
/// (5^27 < 2^64).
const FP80_TEN_REACH: i32 = 27;
/// The same for an `fp128`'s 113 bits (5^48 < 2^113).
const FP128_TEN_REACH: i32 = 48;

/// An `x86_fp80` as `wide_float` spells it, `0xK` and 20 digits in hex.
fn fp80(value: &ApFloat) -> String {
    wide_float(value, format!("0xK{:020X}", value.to_bits()), FP80_TEN_REACH)
}

fn attributes(
    context: &Context,
    attrs: &[Attribute],
) -> String {
    let mut text = spaced(context, attrs).to_string();
    // The space before the first.
    text.drain(..text.len().min(1));
    text
}

/// Each of `attrs` after a space.
fn spaced<'a>(
    context: &'a Context,
    attrs: &'a [Attribute],
) -> impl fmt::Display + 'a {
    written(move |out| {
        attrs
            .iter()
            .try_for_each(
                |one| {
                    out.write_str(" ")?;
                    attribute(out, context, one)
                },
            )
    })
}

/// `, align N`, or nothing.
fn aligned(align: Option<u64>) -> impl fmt::Display {
    written(move |out| align.map_or(Ok(()), |one| write!(out, ", align {one}")))
}

fn attribute(
    out: &mut fmt::Formatter<'_>,
    context: &Context,
    one: &Attribute,
) -> fmt::Result {
    match one {
        Attribute::Flag(name) => write!(out, "{name}"),
        Attribute::Int(name, value) if name == "align" => write!(out, "align {value}"),
        Attribute::Int(name, value) => write!(out, "{name}({value})"),
        Attribute::Type(name, ty) => write!(out, "{name}({})", context.types.shown(*ty)),
        Attribute::Memory(effects) => {
            let effects = list(effects, |out, (location, access)| match location {
                Some(location) => write!(out, "{location}: {access}"),
                None => write!(out, "{access}"),
            });
            write!(out, "memory({effects})")
        }
        Attribute::Range { ty, lower, upper } => {
            let bits = context.types.int_bits(*ty).expect("a range is of an integer type");
            write!(out, "range({} {}, {})", context.types.shown(*ty), signed(*lower, bits), signed(*upper, bits))
        }
        Attribute::Initializes(ranges) => {
            write!(out, "initializes({})", list(ranges, |out, (lower, upper)| write!(out, "({lower}, {upper})")))
        }
        Attribute::Str(key, None) => out.write_str(&string(key.as_bytes())),
        Attribute::Str(key, Some(value)) => write!(out, "{}={}", string(key.as_bytes()), string(value.as_bytes())),
    }
}

struct Printer<'a> {
    context: &'a Context,
    globals: Vec<String>,
    /// What a `blockaddress` outside its function names a label of, read
    /// from the function's own numbering.
    module: Option<&'a Module>,
    labels: std::cell::RefCell<HashMap<GlobalId, crate::dense::IdMap<BlockId, String>>>,
    comdats: Vec<Option<String>>,
}

impl<'a> Printer<'a> {
    fn of(module: &'a Module) -> Self {
        Self {
            context: &module.context,
            globals: global_names(module),
            comdats: comdat_markers(module),
            module: Some(module),
            labels: Default::default(),
        }
    }
}

/// A function's local names: named values as they are, the rest numbered.
struct Slots<'a> {
    values: HashMap<ValueId, Label<'a>>,
    blocks: HashMap<BlockId, Label<'a>>,
}

/// A value's or block's name, else its slot.
#[derive(Clone, Copy)]
enum Label<'a> {
    Named(&'a str),
    Slot(usize),
}

impl fmt::Display for Label<'_> {
    fn fmt(
        &self,
        out: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            Label::Named(name) => Quoted(name).fmt(out),
            Label::Slot(at) => at.fmt(out),
        }
    }
}

/// The label each parameter and result is written with, `%` left off: its
/// name, else its slot.
pub fn value_labels(function: &Function) -> crate::dense::IdMap<ValueId, String> {
    let mut labels = crate::dense::IdMap::new();
    for (value, label) in Slots::new(function).values {
        labels.insert(value, label.to_string());
    }
    labels
}

/// The label each placed block is written with, `%` left off: its name, else
/// its slot.
pub fn block_labels(function: &Function) -> crate::dense::IdMap<BlockId, String> {
    let mut labels = crate::dense::IdMap::new();
    for (block, label) in Slots::new(function).blocks {
        labels.insert(block, label.to_string());
    }
    labels
}

impl<'a> Slots<'a> {
    fn new(function: &'a Function) -> Self {
        let mut next = 0;
        let mut name = |given: &'a Option<String>| match given {
            Some(name) => Label::Named(name),
            None => {
                next += 1;
                Label::Slot(next - 1)
            }
        };
        let mut values = HashMap::default();
        let mut blocks = HashMap::default();
        for &parameter in &function.parameters {
            values.insert(parameter, name(&function.value(parameter).name));
        }
        for &block in &function.layout {
            blocks.insert(block, name(&function.block(block).name));
            for inst in function.iter_block(block) {
                if let Some(result) = function.instruction(inst).result {
                    values.insert(result, name(&function.value(result).name));
                }
            }
        }
        // A block replaced by another is named by the replacement's label.
        for &(old, _) in &function.address_forward {
            if let Some(label) = function.resolve_block_address(old).and_then(|new| blocks.get(&new).copied()) {
                blocks.insert(old, label);
            }
        }
        Self { values, blocks }
    }
}

impl Printer<'_> {
    fn types(&self) -> &crate::types::Types {
        &self.context.types
    }

    fn ty(
        &self,
        ty: TypeId,
    ) -> impl fmt::Display + '_ {
        self.types().shown(ty)
    }

    fn linkage(linkage: Linkage) -> Option<&'static str> {
        (linkage != Linkage::External).then(|| spelling(&LINKAGE, linkage))
    }

    fn visibility(visibility: Visibility) -> Option<&'static str> {
        (visibility != Visibility::Default).then(|| spelling(&VISIBILITY, visibility))
    }

    fn unnamed_addr(unnamed_addr: UnnamedAddr) -> Option<&'static str> {
        match unnamed_addr {
            UnnamedAddr::None => None,
            UnnamedAddr::Local => Some("local_unnamed_addr"),
            UnnamedAddr::Global => Some("unnamed_addr"),
        }
    }

    /// A calling convention as LLVM writes it; none for C's.
    fn convention(number: u32) -> Option<String> {
        // Only the conventions LLVM names are named: llrm's own are `cc N`,
        // which LLVM's parser reads.
        match crate::opcode::CONVENTIONS.iter().find(|(_, one)| *one == number) {
            Some((_, 0)) => None,
            Some((name, one)) if *one < 1000 => Some((*name).to_owned()),
            _ => Some(format!("cc {number}")),
        }
    }

    fn address_space(space: u32) -> Option<String> {
        (space != 0).then(|| format!("addrspace({space})"))
    }

    fn alias(
        &self,
        alias: &Alias,
    ) -> String {
        let words: Vec<&str> =
            [Self::linkage(alias.linkage), Self::visibility(alias.visibility), Self::unnamed_addr(alias.unnamed_addr)]
                .into_iter()
                .flatten()
                .collect();
        let space = Self::address_space(alias.address_space).map(|one| format!(" {one}")).unwrap_or_default();
        format!(
            "@{} = {}alias {}, ptr{space} {}\n",
            quoted(&alias.name),
            words.iter().map(|one| format!("{one} ")).collect::<String>(),
            self.ty(alias.ty),
            if alias.offset == 0 {
                self.globals[alias.aliasee.0 as usize].to_string()
            } else {
                format!(
                    "getelementptr inbounds (i8, ptr {}, i64 {})",
                    self.globals[alias.aliasee.0 as usize], alias.offset
                )
            },
        )
    }

    /// Variable `at` with its attachments and section.
    fn placed_variable(
        &self,
        module: &Module,
        at: usize,
        global: &GlobalValue,
    ) -> String {
        self.variable(
            at,
            global,
            module.global_metadata.get(&(at as u32)),
            global.name.owned().and_then(|name| module.sections.get(&name)),
        )
    }

    fn variable(
        &self,
        at: usize,
        global: &GlobalValue,
        attached: Option<&Vec<(MetadataKind, MetadataId)>>,
        section: Option<&String>,
    ) -> String {
        let GlobalKind::Variable(variable) = &global.kind else { unreachable!("a variable") };
        let linkage = match (global.linkage, variable.initializer) {
            (Linkage::External, None) => Some("external"),
            (linkage, _) => Self::linkage(linkage),
        };
        let mut words: Vec<String> =
            [linkage, Self::visibility(global.visibility), Self::unnamed_addr(global.unnamed_addr)]
                .into_iter()
                .flatten()
                .map(str::to_owned)
                .collect();
        words.extend(Self::address_space(global.address_space));
        if variable.externally_initialized {
            words.push("externally_initialized".to_owned());
        }
        words.push((if variable.constant { "constant" } else { "global" }).to_owned());
        words.push(self.ty(variable.ty).to_string());
        words.extend(variable.initializer.map(|one| self.constant(one).to_string()));
        let section = section.map(|one| format!(", section {}", string(one.as_bytes()))).unwrap_or_default();
        let comdat = self.comdats.get(at).and_then(Option::as_ref).map(|one| format!(", {one}")).unwrap_or_default();
        let align = variable.align.map(|one| format!(", align {one}")).unwrap_or_default();
        let attached: String =
            attached.into_iter().flatten().map(|(kind, node)| format!(", !{kind} !{}", node.0)).collect();
        format!("{} = {}{section}{comdat}{align}{attached}\n", self.globals[at], words.join(" "))
    }

    fn function(
        &self,
        at: usize,
        global: &GlobalValue,
        function: &Function,
    ) -> String {
        let (returns, parameter_types, variadic) = self.signature(function.ty);
        let slots = Slots::new(function);
        let declaration = function.is_declaration();
        let mut parameters: Vec<String> = parameter_types
            .iter()
            .enumerate()
            .map(|(index, &ty)| {
                let attrs = spaced(self.context, &function.parameter_attrs[index]);
                let name = if declaration {
                    String::new()
                } else {
                    format!(" %{}", slots.values[&function.parameters[index]])
                };
                format!("{}{attrs}{name}", self.ty(ty))
            })
            .collect();
        if variadic {
            parameters.push("...".to_owned());
        }
        if parameters.is_empty() && global.name.as_deref() == Some(SCOPE_DECL_NAME) {
            parameters.push("metadata".to_owned());
        }
        let mut words: Vec<String> = vec![(if declaration { "declare" } else { "define" }).to_owned()];
        // A declaration has no linkage but external's and `extern_weak`, in
        // LLVM's syntax.
        if !declaration || global.linkage == Linkage::ExternWeak {
            words.extend(Self::linkage(global.linkage).map(str::to_owned));
        }
        words.extend(Self::visibility(global.visibility).map(str::to_owned));
        words.extend(Self::convention(function.calling_convention));
        let return_attrs = attributes(self.context, &function.return_attrs);
        if !return_attrs.is_empty() {
            words.push(return_attrs);
        }
        words.push(self.ty(returns).to_string());
        words.push(format!("{}({})", self.globals[at], parameters.join(", ")));
        words.extend(Self::unnamed_addr(global.unnamed_addr).map(str::to_owned));
        words.extend(Self::address_space(global.address_space));
        let attrs = attributes(self.context, &function.attrs);
        if !attrs.is_empty() {
            words.push(attrs);
        }
        let named = self.module.zip(global.name.as_deref());
        if let Some(section) = named.and_then(|(module, name)| module.sections.get(name)) {
            words.push(format!("section {}", string(section.as_bytes())));
        }
        if let Some(comdat) = self.comdats.get(at).and_then(Option::as_ref).filter(|_| !declaration) {
            words.push(comdat.clone());
        }
        if let Some(personality) = function.personality {
            words.push(format!("personality {}", self.typed_constant(personality)));
        }
        if declaration {
            // Clang's spelling: the attachments follow `declare`.
            for (at, (kind, node)) in function.metadata.iter().enumerate() {
                words.insert(1 + at, format!("!{kind} !{}", node.0));
            }
        } else {
            for (kind, node) in &function.metadata {
                words.push(format!("!{kind} !{}", node.0));
            }
        }
        let mut out = words.join(" ");
        if declaration {
            out.push('\n');
            return out;
        }
        out.push_str(" {\n");
        let _ = self.blocks(&mut out, function, &slots);
        // `LLRM_USELISTS=1`: the use-list orders, as
        // `-preserve-ll-uselistorder`.
        static USELISTS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *USELISTS.get_or_init(|| llrm_env::set("LLRM_USELISTS")) {
            for (value, shuffle) in function.use_list_orders() {
                let order: Vec<String> = shuffle.iter().map(u32::to_string).collect();
                let _ = writeln!(
                    out,
                    "  uselistorder {} %{}, {{ {} }}",
                    self.ty(function.value(value).ty),
                    slots.values[&value],
                    order.join(", ")
                );
            }
        }
        out.push_str("}\n");
        out
    }

    fn blocks(
        &self,
        out: &mut String,
        function: &Function,
        slots: &Slots,
    ) -> fmt::Result {
        for (index, &block) in function.layout.iter().enumerate() {
            if index > 0 {
                out.push('\n');
            }
            if index > 0 || function.block(block).name.is_some() {
                writeln!(out, "{}:", slots.blocks[&block])?;
            }
            for inst in function.iter_block(block) {
                for record in function.debug_records().iter().filter(|one| one.before == inst) {
                    let extra: String = record
                        .expression
                        .iter()
                        .chain(record.location.iter())
                        .map(|node| format!(", !{}", node.0))
                        .collect();
                    match record.what {
                        DebugWhat::Declare(at) => writeln!(
                            out,
                            "  #dbg_declare({}, !{}{extra})",
                            self.typed(function, slots, at),
                            record.variable.0
                        ),
                        DebugWhat::Value(at) => writeln!(
                            out,
                            "  #dbg_value({}, !{}{extra})",
                            self.typed(function, slots, at),
                            record.variable.0
                        ),
                        DebugWhat::Args(list) => writeln!(
                            out,
                            "  #dbg_value(!DIArgList({}), !{}{extra})",
                            function
                                .debug_args(list)
                                .iter()
                                .map(|&one| self.typed(function, slots, one).to_string())
                                .collect::<Vec<_>>()
                                .join(", "),
                            record.variable.0
                        ),
                        DebugWhat::Piece { value, offset, bytes } => writeln!(
                            out,
                            "  #dbg_piece({}, !{}, {offset}, {bytes})",
                            self.typed(function, slots, value),
                            record.variable.0
                        ),
                        DebugWhat::GonePiece { offset, bytes } => {
                            writeln!(out, "  #dbg_gonepiece(!{}, {offset}, {bytes})", record.variable.0)
                        }
                        DebugWhat::Gone => writeln!(out, "  #dbg_gone(!{})", record.variable.0),
                        DebugWhat::Assign { value, address, id, address_expression } => writeln!(
                            out,
                            "  #dbg_assign({}, !{}, !{}, !{}, {}, !{}, !{})",
                            value.map_or_else(
                                || "i1 poison".to_owned(),
                                |one| self.typed(function, slots, one).to_string()
                            ),
                            record.variable.0,
                            record.expression.map_or(0, |one| one.0),
                            id.0,
                            address.map_or_else(
                                || "ptr poison".to_owned(),
                                |one| self.typed(function, slots, one).to_string()
                            ),
                            address_expression.0,
                            record.location.map_or(0, |one| one.0)
                        ),
                    }?;
                }
                out.push_str("  ");
                self.instruction(out, function, slots, inst)?;
                out.push('\n');
            }
        }
        Ok(())
    }

    fn signature(
        &self,
        function_type: TypeId,
    ) -> (TypeId, &[TypeId], bool) {
        match self.context.types.get(function_type) {
            Type::Function { returns, parameters, variadic } => (*returns, parameters, *variadic),
            other => panic!("{other:?} is not a function type"),
        }
    }

    fn operand<'s>(
        &'s self,
        slots: &'s Slots,
        operand: Operand,
    ) -> impl fmt::Display + 's {
        written(move |out| match operand {
            Operand::Value(id) => write!(out, "%{}", slots.values[&id]),
            Operand::Constant(id) => match &self.context.get(id).kind {
                // The block is a label of the function it names, which may not
                // be the one printed: `constant` asks the module.
                ConstantKind::Expr(ConstantExpr::BlockAddress { function, block }) if self.module.is_none() => {
                    match slots.blocks.get(block) {
                        Some(label) => write!(out, "blockaddress({}, %{label})", self.global_name(*function)),
                        // Erased with nothing to take its address: LLVM's own
                        // stand-in, a pointer no `indirectbr` lists.
                        None => out.write_str("inttoptr (i32 1 to ptr)"),
                    }
                }
                _ => self.write_constant(out, id),
            },
            Operand::Block(id) => write!(out, "%{}", slots.blocks[&id]),
        })
    }

    fn typed<'s>(
        &'s self,
        function: &'s Function,
        slots: &'s Slots,
        operand: Operand,
    ) -> impl fmt::Display + 's {
        written(move |out| match operand {
            Operand::Block(_) => write!(out, "label {}", self.operand(slots, operand)),
            _ => write!(
                out,
                "{} {}",
                self.ty(function.operand_type(self.context, operand).expect("a value")),
                self.operand(slots, operand)
            ),
        })
    }

    fn instruction(
        &self,
        out: &mut String,
        function: &Function,
        slots: &Slots,
        id: InstId,
    ) -> fmt::Result {
        let inst = function.instruction(id);
        let ops = &inst.operands;
        let typed = |at: usize| self.typed(function, slots, ops[at]);
        let bare = |at: usize| self.operand(slots, ops[at]);
        let flags = written(|out| inst.flags.words().try_for_each(|word| write!(out, " {word}")));
        let every = |ops| list(ops, |out, &one| write!(out, "{}", self.typed(function, slots, one)));
        if let Some(result) = inst.result {
            write!(out, "%{} = ", slots.values[&result])?;
        }
        match &inst.opcode {
            Opcode::Ret if ops.is_empty() => out.write_str("ret void")?,
            Opcode::Ret | Opcode::Resume => write!(out, "{} {}", inst.opcode.mnemonic(), typed(0))?,
            Opcode::Br if ops.len() == 1 => write!(out, "br {}", typed(0))?,
            Opcode::Br => write!(out, "br {}, {}, {}", typed(0), typed(1), typed(2))?,
            Opcode::Switch => {
                writeln!(out, "switch{flags} {}, {} [", typed(0), typed(1))?;
                for at in (2..ops.len()).step_by(2) {
                    writeln!(out, "    {}, {}", typed(at), typed(at + 1))?;
                }
                out.push_str("  ]");
            }
            Opcode::IndirectBr => {
                write!(out, "indirectbr {}, [{}]", typed(0), every(&ops[1..]))?;
            }
            Opcode::Unreachable => out.write_str("unreachable")?,
            Opcode::FNeg | Opcode::Freeze => write!(out, "{}{flags} {}", inst.opcode.mnemonic(), typed(0))?,
            Opcode::Binary(_) => write!(out, "{}{flags} {}, {}", inst.opcode.mnemonic(), typed(0), bare(1))?,
            Opcode::Cast(_) => write!(out, "{}{flags} {} to {}", inst.opcode.mnemonic(), typed(0), self.ty(inst.ty))?,
            Opcode::ICmp(predicate) => {
                write!(out, "icmp{flags} {} {}, {}", spelling(&INT_PREDICATE, *predicate), typed(0), bare(1))?
            }
            Opcode::FCmp(predicate) => {
                write!(out, "fcmp{flags} {} {}, {}", spelling(&FLOAT_PREDICATE, *predicate), typed(0), bare(1))?
            }
            Opcode::Select => write!(out, "select{flags} {}, {}, {}", typed(0), typed(1), typed(2))?,
            Opcode::Phi => {
                write!(out, "phi{flags} {} ", self.ty(inst.ty))?;
                for at in (0..ops.len()).step_by(2) {
                    write!(out, "{}[ {}, {} ]", if at > 0 { ", " } else { "" }, bare(at), bare(at + 1))?;
                }
            }
            Opcode::ExtractValue(indices) | Opcode::InsertValue(indices) => {
                let indices = list(indices, |out, one| write!(out, "{one}"));
                write!(out, "{} {}, {indices}", inst.opcode.mnemonic(), every(ops))?;
            }
            Opcode::ExtractElement | Opcode::InsertElement => write!(out, "{} {}", inst.opcode.mnemonic(), every(ops))?,
            Opcode::ShuffleVector(mask) => {
                let lanes = list(
                    mask,
                    |out, &lane| if lane < 0 { out.write_str("i32 poison") } else { write!(out, "i32 {lane}") },
                );
                write!(out, "shufflevector {}, {}, <{} x i32> <{lanes}>", typed(0), typed(1), mask.len())?;
            }
            Opcode::Alloca { allocated, align, address_space } => {
                write!(out, "alloca {}", self.ty(*allocated))?;
                if !ops.is_empty() {
                    write!(out, ", {}", typed(0))?;
                }
                if let Some(align) = align {
                    write!(out, ", align {align}")?;
                }
                if *address_space != 0 {
                    write!(out, ", addrspace({address_space})")?;
                }
            }
            Opcode::VaArg => write!(out, "va_arg {}, {}", typed(0), self.ty(inst.ty))?,
            Opcode::Load { align, volatile } => {
                let align = aligned(*align);
                write!(
                    out,
                    "load {}{}, {}{align}",
                    if *volatile { "volatile " } else { "" },
                    self.ty(inst.ty),
                    typed(0)
                )?
            }
            Opcode::Store { align, volatile } => {
                let align = aligned(*align);
                write!(out, "store {}{}, {}{align}", if *volatile { "volatile " } else { "" }, typed(0), typed(1))?
            }
            Opcode::Atomic(info) => {
                let align = aligned(info.align);
                let volatile = if info.volatile { "volatile " } else { "" };
                let scope = if info.single_thread { " syncscope(\"singlethread\")" } else { "" };
                let order = info.ordering.spelling();
                match info.kind {
                    AtomicKind::Load => {
                        write!(out, "load atomic {volatile}{}, {}{scope} {order}{align}", self.ty(inst.ty), typed(0))?
                    }
                    AtomicKind::Store => {
                        write!(out, "store atomic {volatile}{}, {}{scope} {order}{align}", typed(0), typed(1))?
                    }
                    AtomicKind::Rmw(op) => {
                        let name = RMW_OPS.iter().find(|(one, _)| *one == op).map_or("xchg", |(_, name)| name);
                        write!(out, "atomicrmw {volatile}{name} {}, {}{scope} {order}{align}", typed(0), typed(1))?
                    }
                    AtomicKind::CmpXchg { failure, weak } => write!(
                        out,
                        "cmpxchg {}{volatile}{}, {}, {}{scope} {order} {}{align}",
                        if weak { "weak " } else { "" },
                        typed(0),
                        typed(1),
                        typed(2),
                        failure.spelling()
                    )?,
                    AtomicKind::Fence => write!(out, "fence{scope} {order}")?,
                }
            }
            Opcode::GetElementPtr { source } => {
                write!(out, "getelementptr{flags} {}, {}", self.ty(*source), every(ops))?;
            }
            Opcode::Call(info) | Opcode::Invoke(info) => {
                let invoke = matches!(inst.opcode, Opcode::Invoke(_));
                let arguments = if invoke { &ops[..ops.len() - 3] } else { &ops[..ops.len() - 1] };
                let (returns, _, variadic) = self.signature(info.function_type);
                let callee_ty = self.ty(if variadic { info.function_type } else { returns });
                let tail = match info.tail {
                    Tail::None => "",
                    Tail::Tail => "tail ",
                    Tail::MustTail => "musttail ",
                    Tail::NoTail => "notail ",
                };
                write!(out, "{tail}{}{flags}", inst.opcode.mnemonic())?;
                if let Some(convention) = Self::convention(info.calling_convention) {
                    write!(out, " {convention}")?;
                }
                write!(out, "{}", spaced(self.context, &info.return_attrs))?;
                let callee = *ops.last().expect("a callee");
                if let Some(Type::Pointer(space @ 1..)) =
                    function.operand_type(self.context, callee).map(|ty| self.context.types.get(ty))
                {
                    write!(out, " addrspace({space})")?;
                }
                write!(out, " {callee_ty} {}(", self.operand(slots, callee))?;
                for (at, &one) in arguments.iter().enumerate() {
                    write!(
                        out,
                        "{}{}{} {}",
                        if at > 0 { ", " } else { "" },
                        self.ty(function.operand_type(self.context, one).expect("a value")),
                        spaced(self.context, &info.argument_attrs[at]),
                        self.operand(slots, one)
                    )?;
                }
                // The pin's spelling of a scope declaration: its node is the
                // argument.
                let scope_decl = inst.metadata.iter().find(|(kind, _)| kind == SCOPE_DECL_KIND);
                if let Some((_, node)) = scope_decl.filter(|_| arguments.is_empty()) {
                    write!(out, "metadata !{}", node.0)?;
                }
                write!(out, "){}", spaced(self.context, &info.attrs))?;
                if invoke {
                    write!(out, "\n          to {} unwind {}", typed(ops.len() - 3), typed(ops.len() - 2))?;
                }
            }
            Opcode::LandingPad { cleanup, clauses } => {
                write!(out, "landingpad {}", self.ty(inst.ty))?;
                if *cleanup {
                    out.push_str("\n          cleanup");
                }
                for (at, clause) in clauses.iter().enumerate() {
                    let word = if *clause == Clause::Catch { "catch" } else { "filter" };
                    write!(out, "\n          {word} {}", typed(at))?;
                }
            }
        }
        let spelled_as_argument = matches!(inst.opcode, Opcode::Call(_)) && ops.len() == 1;
        for (kind, node) in &inst.metadata {
            if spelled_as_argument && kind == SCOPE_DECL_KIND {
                continue;
            }
            write!(out, ", !{kind} !{}", node.0)?;
        }
        Ok(())
    }

    fn typed_constant(
        &self,
        id: ConstantId,
    ) -> impl fmt::Display + '_ {
        written(move |out| {
            write!(out, "{} ", self.ty(self.context.get(id).ty))?;
            self.write_constant(out, id)
        })
    }

    fn global_name(
        &self,
        global: GlobalId,
    ) -> impl fmt::Display + '_ {
        written(move |out| match self.globals.get(global.0 as usize) {
            Some(name) => out.write_str(name),
            None => write!(out, "@{}", global.0),
        })
    }

    fn constant(
        &self,
        id: ConstantId,
    ) -> impl fmt::Display + '_ {
        written(move |out| self.write_constant(out, id))
    }

    fn write_constant(
        &self,
        out: &mut fmt::Formatter<'_>,
        id: ConstantId,
    ) -> fmt::Result {
        let Constant { ty, kind } = self.context.get(id);
        let members = |ids| list(ids, |out, &one| write!(out, "{}", self.typed_constant(one)));
        match kind {
            ConstantKind::Int(bits) => match self.types().int_bits(*ty) {
                Some(1) => out.write_str(if *bits == 0 { "false" } else { "true" }),
                Some(width) => write!(out, "{}", signed(*bits, width)),
                None => unreachable!("an integer constant has an integer type"),
            },
            ConstantKind::Float(_) if matches!(self.types().get(*ty), Type::Float(FloatKind::X86Fp80)) => {
                out.write_str(&fp80(&crate::fp80::value(kind).expect("a double widens to x86_fp80")))
            }
            ConstantKind::Float(bits) => match self.types().get(*ty) {
                Type::Float(kind) => out.write_str(&float(*kind, *bits)),
                _ => unreachable!("a floating constant has a floating type"),
            },
            ConstantKind::Float80(_) => {
                out.write_str(&fp80(&crate::fp80::value(kind).expect("a Float80 is an x86_fp80")))
            }
            ConstantKind::Float128(bits) => out.write_str(&wide_float(
                &ApFloat::from_bits(IEEE_QUAD, *bits),
                format!("0xL{:016X}{:016X}", *bits as u64, (*bits >> 64) as u64),
                FP128_TEN_REACH,
            )),
            ConstantKind::Null => out.write_str("null"),
            ConstantKind::Poison => out.write_str("poison"),
            ConstantKind::Undef => out.write_str("undef"),
            ConstantKind::Zero => out.write_str("zeroinitializer"),
            ConstantKind::Bytes(bytes) => write!(out, "c{}", string(bytes)),
            ConstantKind::MetadataString(text) => write!(out, "!{}", string(text.as_bytes())),
            ConstantKind::Global(global) => write!(out, "{}", self.global_name(*global)),
            ConstantKind::Aggregate(ids) => match self.types().get(*ty) {
                Type::Array { .. } => write!(out, "[{}]", members(ids)),
                Type::Vector { .. } => write!(out, "<{}>", members(ids)),
                Type::Struct { packed: true, .. } => write!(out, "<{{ {} }}>", members(ids)),
                Type::Named(name) if self.types().body(name).is_some_and(|body| body.packed) => {
                    write!(out, "<{{ {} }}>", members(ids))
                }
                _ if ids.is_empty() => out.write_str("{}"),
                _ => write!(out, "{{ {} }}", members(ids)),
            },
            ConstantKind::Expr(ConstantExpr::GetElementPtr { source, inbounds, nusw, nuw, operands }) => {
                write!(
                    out,
                    "getelementptr {}({}, {})",
                    gep_flag_words(*inbounds, *nusw, *nuw),
                    self.ty(*source),
                    members(operands)
                )
            }
            ConstantKind::Expr(ConstantExpr::Binary { op, lhs, rhs }) => {
                write!(
                    out,
                    "{} ({}, {})",
                    spelling(&crate::opcode::BINARY, *op),
                    self.typed_constant(*lhs),
                    self.typed_constant(*rhs)
                )
            }
            // A block's label is the function's to say: `operand` prints it.
            ConstantKind::Expr(ConstantExpr::BlockAddress { function, block }) => {
                let mut labels = self.labels.borrow_mut();
                let label = labels
                    .entry(*function)
                    .or_insert_with(|| match self.module.map(|module| &module.global(*function).kind) {
                        Some(GlobalKind::Function(body)) => Slots::new(body)
                            .blocks
                            .into_iter()
                            .map(|(block, label)| (block, label.to_string()))
                            .collect(),
                        _ => crate::dense::IdMap::new(),
                    })
                    .get(block)
                    .cloned();
                match label {
                    Some(label) => write!(out, "blockaddress({}, %{label})", self.global_name(*function)),
                    None => out.write_str("inttoptr (i32 1 to ptr)"),
                }
            }
            ConstantKind::Expr(ConstantExpr::Cast { op, value }) => {
                write!(out, "{} ({} to {})", spelling(&CAST, *op), self.typed_constant(*value), self.ty(*ty))
            }
        }
    }

    fn metadata_operands(
        &self,
        operands: &[MetadataOperand],
    ) -> String {
        operands
            .iter()
            .map(|one| match one {
                MetadataOperand::Null => "null".to_owned(),
                MetadataOperand::Node(node) => format!("!{}", node.0),
                MetadataOperand::String(text) => format!("!{}", string(text.as_bytes())),
                MetadataOperand::Constant(id) => self.typed_constant(*id).to_string(),
                MetadataOperand::Ident(word) => word.clone(),
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// A specialized node's values, each after its field's name: strings and
    /// integers bare, as LLVM writes them in `!DILocation(line: 3)`.
    fn special_operands(
        &self,
        special: &Special,
        operands: &[MetadataOperand],
    ) -> String {
        operands
            .iter()
            .zip(&special.fields)
            .map(|(one, field)| {
                let value = match one {
                    MetadataOperand::Null => "null".to_owned(),
                    MetadataOperand::Node(node) => format!("!{}", node.0),
                    MetadataOperand::String(text) => string(text.as_bytes()),
                    MetadataOperand::Constant(id) => match &self.context.get(*id).kind {
                        ConstantKind::Int(value) => (*value as u64 as i64).to_string(),
                        _ => self.typed_constant(*id).to_string(),
                    },
                    MetadataOperand::Ident(word) => word.clone(),
                };
                if field.is_empty() { value } else { format!("{field}: {value}") }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// The flag words of a constant GEP, each followed by a space.
pub(crate) fn gep_flag_words(
    inbounds: bool,
    nusw: bool,
    nuw: bool,
) -> String {
    let mut words = String::new();
    if inbounds {
        words.push_str("inbounds ");
    } else if nusw {
        words.push_str("nusw ");
    }
    if nuw {
        words.push_str("nuw ");
    }
    words
}
