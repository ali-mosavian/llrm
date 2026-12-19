use std::cell::RefCell;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

pub use facts::{Fact, Known};
use llrm_codegen::abi::nib as rt;

use super::arguments;
use super::arguments::Formal;
use super::conversions;
use super::conversions::Rules;
use super::error::Diagnostic;
use super::hir;
use super::lexer;
use super::parser;
use super::syntax::Abi;
use super::syntax::AssignTarget;
use super::syntax::BinaryOp;
use super::syntax::Clause;
use super::syntax::Expr;
use super::syntax::FOREIGN;
use super::syntax::FUNCTION;
use super::syntax::FixedStorage;
use super::syntax::FixedType;
use super::syntax::Function;
use super::syntax::IterationMode;
use super::syntax::MAX_RANK;
use super::syntax::Module;
use super::syntax::Parameter;
use super::syntax::ParameterType;
use super::syntax::Span;
use super::syntax::Statement;
use super::syntax::Struct;
use super::syntax::StructField;
use super::syntax::TUPLE;
use super::syntax::TypeAnnotation;
use super::syntax::TypeName;
use super::syntax::TypeSpec;
use super::syntax::UnaryOp;
use super::syntax::{FStringPart, Format};

mod array_places;
mod arrays;
mod assembly;
mod basic;
mod bits;
mod borrows;
mod calls;
mod captures;
mod checks;
mod conditional;
mod debug;
mod dictionaries;
mod division;
mod drops;
mod emission;
mod enums;
mod escaping;
mod exhaustive;
mod expressions;
mod facts;
mod failure;
mod foreign;
mod function_values;
mod generators;
mod generics;
mod hints;
mod indexing;
mod instances;
mod iterators;
mod lambdas;
mod liveness;
mod loops;
mod matching;
mod methods;
mod modref;
mod moves;
mod operators;
mod ownership;
mod places;
mod pointers;
mod printing;
mod references;
mod runtime;
mod statements;
mod statics;
mod strings;
mod tuples;
mod vectors;
mod views;
mod writable;
use ownership::Owned;
mod properties;
mod results;
mod sequences;

const VOID: u32 = 1;
const BOOL: u32 = 2;
const CHAR: u32 = 3;
const I8: u32 = 4;
const U8: u32 = 5;
const I16: u32 = 6;
const U16: u32 = 7;
const I32: u32 = 8;
const U32: u32 = 9;
const F32: u32 = 10;
const F64: u32 = 11;
const STRING: u32 = 12;
const ADDR: u32 = 13;
const I64: u32 = 14;
const FIXED_START: u32 = 15;

/// A descriptor's flags byte (section 13).
const STRING_READONLY: u8 = 0x08;

/// The binding of an aggregate result's slot.
const RESULT: &str = "$result";

#[derive(Default)]
struct LiteralPool {
    /// The bytes of a length word: the target's usize.
    word: u32,
    floats: BTreeMap<(TypeName, u64), u32>,
    strings: BTreeMap<Vec<u8>, u32>,
    data: Vec<hir::DataObject>,
}

impl LiteralPool {
    fn float(
        &mut self,
        type_name: TypeName,
        bits: u64,
    ) -> u32 {
        if let Some(symbol) = self.floats.get(&(type_name, bits)) {
            return *symbol;
        }
        let id = self.data.len() as u32 + 1;
        let (name, bytes) = match type_name {
            TypeName::F32 => {
                let bits = bits as u32;
                (format!("$f32_{bits:08x}"), bits.to_le_bytes().to_vec())
            }
            TypeName::F64 => (format!("$f64_{bits:016x}"), bits.to_le_bytes().to_vec()),
            _ => unreachable!("only floats enter the constant pool"),
        };
        self.floats.insert((type_name, bits), id);
        self.data.push(hir::DataObject { id, name, bytes, readonly: true, code: None, segment: None });
        id
    }

    /// Data of its own: a module variable's, huge in `segment` if given.
    fn object(
        &mut self,
        name: &str,
        bytes: Vec<u8>,
        readonly: bool,
        segment: Option<String>,
    ) -> u32 {
        let id = self.data.len() as u32 + 1;
        self.data.push(hir::DataObject { id, name: name.into(), bytes, readonly, code: None, segment });
        id
    }

    fn string(
        &mut self,
        value: &[u8],
    ) -> u32 {
        if let Some(symbol) = self.strings.get(value) {
            return *symbol;
        }
        let id = self.data.len() as u32 + 1;
        let word = self.word as usize;
        let length = (value.len() as u64).to_le_bytes();
        assert!(value.len() >> (8 * word) == 0, "string length checked by semantic analysis");
        let mut bytes = Vec::with_capacity(value.len() + 3 * word + 1);
        // A literal is static and read-only: the first write copies it to the
        // heap. The header is three words: the flags, then the length
        // and the capacity.
        bytes.push(STRING_READONLY);
        bytes.resize(word, 0);
        bytes.extend(&length[..word]);
        bytes.extend(&length[..word]);
        bytes.extend(value);
        bytes.push(0);
        self.strings.insert(value.to_vec(), id);
        self.data.push(hir::DataObject {
            id,
            name: format!("$str{id}"),
            bytes,
            readonly: true,
            code: None,
            segment: None,
        });
        id
    }

    /// Data holding the far address of the callable `callable`, whose
    /// symbol is `name`; the linker writes it.
    fn address(
        &mut self,
        callable: u32,
        name: &str,
    ) -> u32 {
        if let Some(found) = self.data.iter().find(|one| one.code == Some(callable)) {
            return found.id;
        }
        let id = self.data.len() as u32 + 1;
        self.data.push(hir::DataObject {
            id,
            name: format!("$address_{name}"),
            bytes: vec![0; 4],
            readonly: true,
            code: Some(callable),
            segment: None,
        });
        id
    }
}

struct TypeRegistry {
    /// The bytes of a near and of a far pointer on the target.
    sizes: crate::Sizes,
    /// Where `far` or `huge` was written and meant near, once each place;
    /// `None` where not warned.
    warnings: Option<std::rc::Rc<std::cell::RefCell<Vec<crate::Diagnostic>>>>,
    /// The bits of the target's code.
    code_bits: u32,
    /// The target's register file: which registers an inline block may name.
    registers: Vec<llrm_target::registers::Register>,
    /// The convention the language's own functions have here: the target's
    /// first.
    native: Abi,
    /// The names of the conventions the target defines: any other is refused.
    conventions: Vec<String>,
    /// How a convention spells a symbol in the object format asked for: the
    /// description's, where it gives one.
    symbols: BTreeMap<String, String>,
    types: Vec<hir::Type>,
    arrays: BTreeMap<(u32, Shape), u32>,
    /// Each fixed array type, by id: its element and shape.
    array_types: BTreeMap<u32, (ElementType, Shape)>,
    structs: BTreeMap<String, StructLayout>,
    enums: BTreeMap<String, enums::EnumLayout>,
    templates: BTreeMap<String, generics::Template>,
    /// Each instance of a generic type, by its spelling: the applied type it
    /// is.
    applied: BTreeMap<String, TypeSpec>,
    /// Each reference type, by its pointer type: what it refers to.
    referents: BTreeMap<u32, ElementType>,
    fixed_names: BTreeMap<String, TypeName>,
    pointers: BTreeMap<(u32, u32), u32>,
    /// Raw pointers, by name, and what each points to.
    raw_pointers: BTreeMap<String, u32>,
    raw_targets: BTreeMap<u32, ElementType>,
    /// Foreign function pointers, `extern "abi" fn(A) -> R`, by name.
    foreign_functions: BTreeMap<String, u32>,
    /// Each generator instance that escapes, by its name and type arguments.
    generator_states: BTreeMap<String, escaping::GeneratorState>,
    /// Each escaping generator's state, by its struct's id.
    frames: BTreeMap<u32, escaping::Frame>,
    /// Counts down the owners of what generator frames' fields hold.
    next_lent_root: u32,
    /// Structs laid out as a view's descriptor, as a generator's state keeps
    /// a borrowed `&[T]`: by id, the view's element and rank.
    kept_views: BTreeMap<u32, (ElementType, u8)>,
    /// The kept views a `&mut [T]` makes, which write their elements.
    writable_views: BTreeSet<u32>,
    /// Each module variable, by name.
    statics: BTreeMap<String, statics::StaticLayout>,
    /// Structs whose `@repr` fixes their layout for a foreign ABI.
    represented: BTreeSet<u32>,
    /// Structs with a `drop` method, and its name.
    dropped: BTreeMap<u32, String>,
    /// Each `vec[T]` type's element.
    vectors: BTreeMap<u32, ElementType>,
    /// Each dict type's key, value and entry struct.
    dictionaries: BTreeMap<u32, (ElementType, ElementType, u32)>,
    bits: BTreeMap<String, bits::BitsLayout>,
    /// Each function type, by its HIR type.
    function_types: BTreeMap<u32, function_values::FunctionType>,
    /// Each declared field not declared `mut`, by its type's name.
    fixed_fields: BTreeSet<(String, String)>,
    slice_descriptors: BTreeMap<(u32, u8), u32>,
}

#[derive(Clone, Debug)]
struct StructLayout {
    id: u32,
    name: String,
    fields: BTreeMap<String, FieldLayout>,
    /// The source fields in declaration order, for positional patterns.
    order: Vec<String>,
    /// What a copy moves, as runs of (offset, type, count) cells: a
    /// struct's scalar leaves and arrays, an enum's whole words, since its
    /// variants' fields overlap.
    copy: Vec<(u32, TypeName, u32)>,
    /// Whether a copy moves the value's bytes whole: an enum, whose variants
    /// leave different bytes unwritten, or a struct holding one.
    bytes: bool,
}

#[derive(Clone, Copy, Debug)]
struct FieldLayout {
    /// The field's type; an array field's element type.
    type_: ElementType,
    offset: u32,
    /// An array field's dimensions.
    shape: Option<Shape>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ElementType {
    Scalar(TypeName),
    Struct(u32),
}

impl ElementType {
    fn id(self) -> u32 {
        match self {
            Self::Scalar(type_name) => type_id(type_name),
            Self::Struct(id) => id,
        }
    }
}

impl TypeRegistry {
    /// The bytes of a pointer of the language: the target's near or far one.
    pub(super) fn pointer_width(
        &self,
        far: bool,
    ) -> u8 {
        u8::try_from(if far { self.sizes.far } else { self.sizes.near }).expect("a pointer is under 256 bytes")
    }

    /// The field alignment a struct packs to: `@repr("c")` without `pack=` is
    /// the target's, its stack slot.
    fn effective_pack(
        &self,
        pack: Option<u32>,
    ) -> u32 {
        match pack {
            None => 2,
            Some(crate::parser::TARGET_PACK) => self.sizes.slot,
            Some(pack) => pack,
        }
    }

    /// The language's types, its pointers `sizes` bytes wide, its own functions
    /// in the convention `native` and the conventions the target defines
    /// `conventions`.
    fn new(
        sizes: crate::Sizes,
        native: Abi,
        conventions: Vec<String>,
        bits: u32,
    ) -> Self {
        Self {
            sizes,
            code_bits: bits,
            registers: Vec::new(),
            native,
            conventions,
            symbols: BTreeMap::new(),
            warnings: None,
            types: vec![
                plain_type(VOID, "void", "void", 0, None, "none"),
                plain_type(BOOL, "bool", "boolean", 1, Some(false), "none"),
                plain_type(CHAR, "char", "integer", 1, Some(false), "none"),
                plain_type(I8, "i8", "integer", 1, Some(true), "none"),
                plain_type(U8, "u8", "integer", 1, Some(false), "none"),
                plain_type(I16, "i16", "integer", 2, Some(true), "none"),
                plain_type(U16, "u16", "integer", 2, Some(false), "none"),
                plain_type(I32, "i32", "integer", 4, Some(true), "none"),
                plain_type(U32, "u32", "integer", 4, Some(false), "none"),
                plain_type(F32, "f32", "float", 4, None, "extended80"),
                plain_type(F64, "f64", "float", 8, None, "extended80"),
                hir::Type {
                    id: STRING,
                    name: "string".into(),
                    kind: "pointer",
                    width: sizes.near,
                    signed: None,
                    evaluation: "none",
                    element: Some(CHAR),
                    rank: 0,
                    bounds: Vec::new(),
                    address: "near",
                },
                hir::Type {
                    id: ADDR,
                    name: "addr".into(),
                    kind: "pointer",
                    width: sizes.far,
                    signed: None,
                    evaluation: "none",
                    element: Some(U8),
                    rank: 0,
                    bounds: Vec::new(),
                    address: "far",
                },
            ],
            arrays: BTreeMap::new(),
            array_types: BTreeMap::new(),
            structs: BTreeMap::new(),
            enums: BTreeMap::new(),
            templates: BTreeMap::new(),
            applied: BTreeMap::new(),
            referents: BTreeMap::new(),
            fixed_names: BTreeMap::new(),
            pointers: BTreeMap::new(),
            raw_pointers: BTreeMap::new(),
            raw_targets: BTreeMap::new(),
            foreign_functions: BTreeMap::new(),
            generator_states: BTreeMap::new(),
            frames: BTreeMap::new(),
            next_lent_root: u32::MAX / 2,
            kept_views: BTreeMap::new(),
            writable_views: BTreeSet::new(),
            statics: BTreeMap::new(),
            represented: BTreeSet::new(),
            dropped: BTreeMap::new(),
            slice_descriptors: BTreeMap::new(),
            vectors: BTreeMap::new(),
            dictionaries: BTreeMap::new(),
            fixed_fields: BTreeSet::new(),
            function_types: BTreeMap::new(),
            bits: BTreeMap::new(),
        }
    }

    fn register_fixed_types(
        &mut self,
        declarations: &[FixedType],
    ) -> Result<(), Diagnostic> {
        if declarations.is_empty() {
            return Ok(());
        }
        self.types.push(plain_type(I64, "$i64", "integer", 8, Some(true), "none"));
        for declaration in declarations {
            if self.fixed_names.contains_key(&declaration.name) {
                return Err(Diagnostic::new(
                    declaration.span,
                    format!("type {:?} is declared more than once", declaration.name),
                ));
            }
            let TypeName::Fixed { storage, declaration: ordinal, .. } = declaration.type_name else {
                unreachable!("only fixed types are registered here")
            };
            let id = FIXED_START + u32::from(ordinal);
            if id != self.types.len() as u32 + 1 {
                return Err(Diagnostic::new(declaration.span, "fixed-point declarations are out of order"));
            }
            self.types.push(plain_type(
                id,
                &declaration.name,
                "integer",
                match storage {
                    FixedStorage::I16 => 2,
                    FixedStorage::I32 => 4,
                },
                Some(true),
                "none",
            ));
            self.fixed_names.insert(declaration.name.clone(), declaration.type_name);
        }
        Ok(())
    }

    pub(super) fn register_struct(
        &mut self,
        declaration: &Struct,
    ) -> Result<(), Diagnostic> {
        if self.declared(&declaration.name) {
            return Err(Diagnostic::new(
                declaration.span,
                format!("type {:?} is declared more than once", declaration.name),
            ));
        }
        if let Some(backing) = declaration.bits {
            return self.register_bits(declaration, backing);
        }
        let mut fields = BTreeMap::new();
        let mut copy = Vec::new();
        let mut offset = 0;
        let mut alignment = 1;
        for field in &declaration.fields {
            if fields.contains_key(&field.name) {
                return Err(Diagnostic::new(field.span, format!("field {:?} is declared more than once", field.name)));
            }
            let (layout, field_alignment, units) =
                self.place_field(field, offset, self.effective_pack(declaration.pack))?;
            fields.insert(field.name.clone(), layout);
            copy.extend(units);
            offset = layout.offset + self.field_width(layout);
            alignment = alignment.max(field_alignment);
        }
        let width = align_up(offset, alignment);
        let order = declaration.fields.iter().map(|one| one.name.clone()).collect();
        let holds_enum = fields.values().any(|field| self.byte_copy(field.type_.id()).is_some());
        let id = self.aggregate(&declaration.name, width, fields, order, copy);
        if holds_enum {
            self.structs.get_mut(&declaration.name).expect("the layout just made").bytes = true;
        }
        if declaration.pack.is_some() {
            self.represented.insert(id);
        }
        Ok(())
    }

    /// `field` placed at the first offset from `offset` its alignment
    /// allows, no field aligned to more than `pack`: its layout, its
    /// alignment, and the runs a copy of it moves. An array field is
    /// aligned as its element is.
    pub(super) fn place_field(
        &mut self,
        field: &StructField,
        offset: u32,
        pack: u32,
    ) -> Result<(FieldLayout, u32, Vec<(u32, TypeName, u32)>), Diagnostic> {
        let type_ = self.resolve_element(&field.type_spec, field.span)?;
        let shape = (!field.dims.is_empty()).then(|| Shape::new(&field.dims));
        let alignment = self.width(type_.id()).clamp(1, pack);
        let offset = align_up(offset, alignment);
        let units = match shape {
            Some(shape) => {
                self.array(type_, shape);
                let (type_name, count) = self.array_run(type_, shape);
                vec![(offset, type_name, count)]
            }
            None => self.copy_units(type_).into_iter().map(|(at, one, count)| (offset + at, one, count)).collect(),
        };
        Ok((FieldLayout { type_, offset, shape }, alignment, units))
    }

    /// The bytes `field` takes.
    pub(super) fn field_width(
        &self,
        field: FieldLayout,
    ) -> u32 {
        self.width(field.type_.id()) * field.shape.map_or(1, |one| one.len())
    }

    /// Registers a struct-like layout and returns its type.
    fn aggregate(
        &mut self,
        name: &str,
        width: u32,
        fields: BTreeMap<String, FieldLayout>,
        order: Vec<String>,
        copy: Vec<(u32, TypeName, u32)>,
    ) -> u32 {
        let id = self.types.len() as u32 + 1;
        self.types.push(hir::Type {
            id,
            name: name.into(),
            kind: "opaque",
            width,
            signed: None,
            evaluation: "none",
            element: None,
            rank: 0,
            bounds: Vec::new(),
            address: "none",
        });
        self.structs.insert(name.into(), StructLayout { id, name: name.into(), fields, order, copy, bytes: false });
        id
    }

    /// The bytes a copy of `id` moves whole, if it moves them so.
    fn byte_copy(
        &self,
        id: u32,
    ) -> Option<u32> {
        self.structure(id).filter(|layout| layout.bytes).map(|_| self.width(id))
    }

    fn copy_units(
        &self,
        element: ElementType,
    ) -> Vec<(u32, TypeName, u32)> {
        match element {
            ElementType::Scalar(type_name) => vec![(0, type_name, 1)],
            ElementType::Struct(id) => match self.array_of(id) {
                Some((element, shape)) => {
                    let (type_name, count) = self.array_run(element, shape);
                    vec![(0, type_name, count)]
                }
                None => self.structure(id).expect("registered layout").copy.clone(),
            },
        }
    }

    /// The run of cells a copy of an array of `element` and `shape` moves:
    /// its numbers, or any other element's bytes, as words where they pair,
    /// so the copy is of bits and never of ownership.
    fn array_run(
        &self,
        element: ElementType,
        shape: Shape,
    ) -> (TypeName, u32) {
        let bytes = self.width(element.id()) * shape.len();
        match element {
            ElementType::Scalar(type_name)
                if is_integer(type_name)
                    || is_float(type_name)
                    || matches!(type_name, TypeName::Bool | TypeName::Char) =>
            {
                (type_name, shape.len())
            }
            _ if bytes % 2 == 0 => (TypeName::U16, bytes / 2),
            _ => (TypeName::U8, bytes),
        }
    }

    fn declared(
        &self,
        name: &str,
    ) -> bool {
        self.structs.contains_key(name)
            || self.enums.contains_key(name)
            || self.bits.contains_key(name)
            || self.fixed_names.contains_key(name)
    }

    fn resolve_element(
        &mut self,
        spec: &TypeSpec,
        span: Span,
    ) -> Result<ElementType, Diagnostic> {
        match spec {
            TypeSpec::Primitive(type_name) => Ok(ElementType::Scalar(*type_name)),
            TypeSpec::Applied { name, args } if name == "vec" => match args.as_slice() {
                [TypeAnnotation::Value(element)] => {
                    let element = self.resolve_element(element, span)?;
                    Ok(ElementType::Scalar(self.vector(element)))
                }
                _ => Err(Diagnostic::new(span, "vec takes one element type")),
            },
            TypeSpec::Applied { name, args } if name == "dict" => match args.as_slice() {
                [TypeAnnotation::Value(key), TypeAnnotation::Value(value)] => {
                    let (key, value) = (self.resolve_element(key, span)?, self.resolve_element(value, span)?);
                    Ok(ElementType::Scalar(self.dictionary(key, value, span)?))
                }
                _ => Err(Diagnostic::new(span, "dict takes a key type and a value type")),
            },
            TypeSpec::Applied { name, args } if name == TUPLE => {
                let elements = args
                    .iter()
                    .map(|arg| match arg {
                        TypeAnnotation::Value(element) => Ok((self.resolve_element(element, span)?, None)),
                        TypeAnnotation::Array { element, dims } => {
                            Ok((self.resolve_element(element, span)?, Some(Shape::new(dims))))
                        }
                        TypeAnnotation::Slice { .. } => Err(Diagnostic::new(span, "a tuple element cannot be a view")),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(ElementType::Struct(self.tuple(&elements, span)?))
            }
            TypeSpec::Applied { name, args } if name == FUNCTION => {
                Ok(ElementType::Scalar(self.function_type_spelled(args, span)?))
            }
            TypeSpec::Applied { name, args } if name.starts_with(FOREIGN) => match args.as_slice() {
                [TypeAnnotation::Value(TypeSpec::Applied { name: function, args })] if function == FUNCTION => {
                    let abi =
                        Abi::named(name[FOREIGN.len()..].trim_matches([' ', '"'])).expect("the parser names an ABI");
                    let function = self.function_type_spelled(args, span)?;
                    Ok(ElementType::Scalar(self.foreign_function(abi, function, span)?))
                }
                _ => Err(Diagnostic::new(span, "a foreign function pointer is 'extern \"abi\" fn(A) -> R'")),
            },
            TypeSpec::Applied { name, args } if name.starts_with('&') => match args.as_slice() {
                // A view, `&string` or `&[T]`, kept as the descriptor it is
                // (section 9.1).
                [TypeAnnotation::Value(TypeSpec::Primitive(TypeName::String))] if name == "&" => {
                    let id = self.kept_view(ElementType::Scalar(TypeName::Char), 1, false, span)?;
                    Ok(ElementType::Struct(id))
                }
                [TypeAnnotation::Slice { element, rank }] => {
                    let element = self.resolve_element(element, span)?;
                    let id = self.kept_view(element, *rank, name == "&mut", span)?;
                    Ok(ElementType::Struct(id))
                }
                [TypeAnnotation::Value(target)] => {
                    let target = self.resolve_element(target, span)?;
                    Ok(ElementType::Scalar(self.reference(target, name == "&mut")))
                }
                // `&T[N]`: its referent is the array, an aggregate as a struct
                // is.
                [TypeAnnotation::Array { element, dims }] => {
                    let element = self.resolve_element(element, span)?;
                    let array = self.array(element, Shape::new(dims));
                    Ok(ElementType::Scalar(self.reference(ElementType::Struct(array), name == "&mut")))
                }
                _ => Err(Diagnostic::new(span, "a reference takes one target type")),
            },
            TypeSpec::Applied { name, args } if name.starts_with('*') => match args.as_slice() {
                [TypeAnnotation::Value(target)] => {
                    let target = self.resolve_element(target, span)?;
                    let distance = name[1..].split(' ').next().expect("a distance");
                    self.warn_target_width(distance, span);
                    Ok(ElementType::Scalar(self.raw_pointer(target, distance, name.ends_with(" mut"))))
                }
                _ => Err(Diagnostic::new(span, "a raw pointer takes one target type")),
            },
            TypeSpec::Applied { .. } => self.instantiate(spec, span),
            TypeSpec::Named(name) => self
                .fixed_names
                .get(name)
                .copied()
                .map(ElementType::Scalar)
                .or_else(|| self.structs.get(name).map(|one| ElementType::Struct(one.id)))
                .or_else(|| self.enums.get(name).map(|one| one.element))
                .or_else(|| self.bits.get(name).map(|one| ElementType::Scalar(one.type_name)))
                .ok_or_else(|| Diagnostic::new(span, format!("unknown type {name:?}"))),
        }
    }

    fn array(
        &mut self,
        element: ElementType,
        shape: Shape,
    ) -> u32 {
        let element_id = element.id();
        if let Some(id) = self.arrays.get(&(element_id, shape)) {
            return *id;
        }
        let element_width = self.types[(element_id - 1) as usize].width;
        let id = self.types.len() as u32 + 1;
        let name = self.array_name(element, shape);
        self.types.push(hir::Type {
            id,
            name,
            kind: "array",
            width: element_width * shape.len(),
            signed: None,
            evaluation: "none",
            element: Some(element_id),
            rank: u32::from(shape.rank),
            bounds: shape.dims().iter().map(|one| (0, i32::try_from(one - 1).expect("array length checked"))).collect(),
            address: "near",
        });
        self.arrays.insert((element_id, shape), id);
        self.array_types.insert(id, (element, shape));
        id
    }

    /// The element and shape of the fixed array type `id`, when it is one.
    /// A view's `struct_id` may name one: an array is an aggregate too.
    pub(super) fn array_of(
        &self,
        id: u32,
    ) -> Option<(ElementType, Shape)> {
        self.array_types.get(&id).copied()
    }

    /// How a value of the aggregate `id` is bound: a struct or a fixed array.
    pub(super) fn aggregate_binding(
        &self,
        id: u32,
    ) -> BindingType {
        match self.array_of(id) {
            Some((element, shape)) => BindingType::Array { element, shape },
            None => BindingType::Struct(id),
        }
    }

    /// How a fixed array type is named: `[u8; 2, 3]`.
    fn array_name(
        &self,
        element: ElementType,
        shape: Shape,
    ) -> String {
        let dims: Vec<String> = shape.dims().iter().map(u32::to_string).collect();
        format!("[{}; {}]", self.types[(element.id() - 1) as usize].name, dims.join(", "))
    }

    /// The word of a length, capacity or index: usize, the target's near
    /// pointer wide.
    pub(super) fn word(&self) -> TypeName {
        TypeName::usize(self.sizes.near)
    }

    /// `word`'s type id.
    pub(super) fn word_id(&self) -> u32 {
        if self.sizes.near == 4 { U32 } else { U16 }
    }

    /// The bytes of a word.
    pub(super) fn word_bytes(&self) -> u32 {
        self.sizes.near
    }

    fn width(
        &self,
        id: u32,
    ) -> u32 {
        self.types[(id - 1) as usize].width
    }

    /// The bytes a reference to `target` reaches: all of it, where it is one
    /// value of a known size.
    fn referent_bytes(
        &self,
        target: BindingType,
    ) -> Option<u32> {
        match target {
            BindingType::Scalar(
                TypeName::String
                | TypeName::Vector { .. }
                | TypeName::Dictionary { .. }
                | TypeName::Function { .. }
                | TypeName::Void,
            ) => None,
            BindingType::Scalar(type_name) => Some(width(self.sizes, type_name)),
            BindingType::Struct(id) => Some(self.width(id)),
            BindingType::Array { element, shape } => Some(shape.len() * self.width(element.id())),
            BindingType::Slice { .. } => None,
        }
    }

    fn pointer(
        &mut self,
        target: u32,
        rank: u32,
    ) -> u32 {
        if let Some(id) = self.pointers.get(&(target, rank)) {
            return *id;
        }
        let name = format!("&{}", self.types[(target - 1) as usize].name);
        let id = self.pointer_type(name, target, rank, true);
        self.pointers.insert((target, rank), id);
        id
    }

    /// A new pointer type to `target`, far or near.
    fn pointer_type(
        &mut self,
        name: String,
        target: u32,
        rank: u32,
        far: bool,
    ) -> u32 {
        let id = self.types.len() as u32 + 1;
        self.types.push(hir::Type {
            id,
            name,
            kind: "pointer",
            width: if far { self.sizes.far } else { self.sizes.near },
            signed: None,
            evaluation: "none",
            element: Some(target),
            rank,
            bounds: Vec::new(),
            address: if far { "far" } else { "near" },
        });
        id
    }

    fn slice_descriptor(
        &mut self,
        element: ElementType,
        rank: u8,
    ) -> u32 {
        let element_id = element.id();
        if let Some(id) = self.slice_descriptors.get(&(element_id, rank)) {
            return *id;
        }
        let id = self.types.len() as u32 + 1;
        let element_name = self.types[(element_id - 1) as usize].name.clone();
        let name =
            if rank == 1 { format!("$slice[{element_name}]") } else { format!("$slice[{element_name}, {rank}]") };
        self.types.push(hir::Type {
            id,
            name,
            kind: "opaque",
            width: descriptor::size(rank, self.word_bytes()) + 4,
            signed: None,
            evaluation: "none",
            element: Some(element_id),
            rank: 0,
            bounds: Vec::new(),
            address: "none",
        });
        self.slice_descriptors.insert((element_id, rank), id);
        id
    }

    /// A struct laid out as the descriptor of a view of `element` at `rank`:
    /// its dimensions, capacity and far data pointer.
    pub(super) fn kept_view(
        &mut self,
        element: ElementType,
        rank: u8,
        mutable: bool,
        span: Span,
    ) -> Result<u32, Diagnostic> {
        let found = self
            .kept_views
            .iter()
            .find(|(id, kept)| **kept == (element, rank) && self.writable_views.contains(*id) == mutable);
        if let Some((&id, _)) = found {
            return Ok(id);
        }
        let word = TypeSpec::Primitive(self.word());
        let data = TypeSpec::Applied { name: "&".into(), args: vec![TypeAnnotation::Value(self.spec_of(element))] };
        let field =
            |name: String, type_spec: TypeSpec| StructField { name, mutable: false, type_spec, dims: Vec::new(), span };
        let declared = Struct {
            name: format!(
                "$view{}[{}, {rank}]",
                if mutable { "_mut" } else { "" },
                self.types[(element.id() - 1) as usize].name
            ),
            generics: Vec::new(),
            bits: None,
            pack: None,
            fields: (0..rank)
                .map(|axis| field(format!("$dim{axis}"), word.clone()))
                .chain([field("$capacity".into(), word.clone()), field("$data".into(), data)])
                .collect(),
            span,
        };
        self.register_struct(&declared)?;
        let id = self.structs[&declared.name].id;
        debug_assert_eq!(self.width(id), descriptor::size(rank, self.word_bytes()) + 4);
        self.kept_views.insert(id, (element, rank));
        if mutable {
            self.writable_views.insert(id);
        }
        Ok(id)
    }

    fn slice_pointer(
        &mut self,
        element: ElementType,
        rank: u8,
    ) -> u32 {
        let descriptor = self.slice_descriptor(element, rank);
        self.pointer(descriptor, 1)
    }

    fn parameter_target(
        &mut self,
        annotation: &TypeAnnotation,
        span: Span,
    ) -> Result<(BindingType, u32), Diagnostic> {
        match annotation {
            TypeAnnotation::Value(spec) => {
                let element = self.resolve_element(spec, span)?;
                Ok((
                    match element {
                        ElementType::Scalar(type_name) => BindingType::Scalar(type_name),
                        ElementType::Struct(id) => BindingType::Struct(id),
                    },
                    element.id(),
                ))
            }
            TypeAnnotation::Slice { element, rank } => {
                let element = self.resolve_element(element, span)?;
                Ok((BindingType::Slice { element, rank: *rank }, element.id()))
            }
            TypeAnnotation::Array { element, dims } => {
                let element = self.resolve_element(element, span)?;
                let shape = Shape::new(dims);
                let id = self.array(element, shape);
                Ok((BindingType::Array { element, shape }, id))
            }
        }
    }

    fn structure(
        &self,
        id: u32,
    ) -> Option<&StructLayout> {
        self.structs.values().find(|one| one.id == id)
    }
}

fn align_up(
    value: u32,
    alignment: u32,
) -> u32 {
    value.div_ceil(alignment) * alignment
}

fn plain_type(
    id: u32,
    name: &str,
    kind: &'static str,
    width: u32,
    signed: Option<bool>,
    evaluation: &'static str,
) -> hir::Type {
    hir::Type {
        id,
        name: name.into(),
        kind,
        width,
        signed,
        evaluation,
        element: None,
        rank: 0,
        bounds: Vec::new(),
        address: "none",
    }
}

impl Signature {
    /// The bytes its arguments take on the stack, each at least a word.
    fn argument_bytes(
        &self,
        types: &TypeRegistry,
    ) -> u32 {
        let hidden = self.result_pointer.map_or(0, |one| types.width(type_id(one)));
        self.parameters
            .iter()
            .flat_map(|one| one.wire_types(types.word_id()))
            .map(|id| types.width(id).max(types.sizes.slot))
            .sum::<u32>()
            + hidden
    }

    /// Passes each slice as its descriptor's address, as a caller outside
    /// this program (a foreign or exported function's) expects.
    fn unsplit(&mut self) {
        for parameter in &mut self.parameters {
            if let SignatureParameter::Borrowed { data, .. } = parameter {
                *data = None;
            }
        }
    }

    /// Whether it takes and gives what `other` does, a value matching a
    /// borrow of it (section 11).
    fn matches(
        &self,
        other: &Signature,
    ) -> bool {
        self.result == other.result
            && self.slot == other.slot
            && self.view == other.view
            && self.parameters.len() == other.parameters.len()
            && self.parameters.iter().zip(&other.parameters).all(|(one, another)| one.passed() == another.passed())
    }

    fn callable(
        &self,
        types: &mut TypeRegistry,
    ) -> hir::Callable {
        let word = types.word_id();
        hir::Callable {
            id: self.id,
            name: self.name.clone(),
            result_type: Some(self.returned(types)).filter(|one| *one != TypeName::Void).map(type_id),
            parameter_types: self
                .slot_pointer(types)
                .into_iter()
                .chain(self.parameters.iter().flat_map(|one| one.wire_types(word)))
                .chain(self.result_pointer.map(type_id))
                .collect(),
            defined: !self.foreign,
        }
    }
}

#[derive(Clone, Debug)]
struct Signature {
    id: u32,
    name: String,
    parameters: Vec<SignatureParameter>,
    /// Each parameter's name and default, for binding named arguments.
    formals: Vec<(String, Option<Expr>)>,
    /// `void` when the result goes to the slot.
    result: TypeName,
    /// An aggregate result's layout, written through a hidden first parameter
    /// that points at storage the caller provides.
    slot: Option<u32>,
    /// Defined by another object, called through a foreign ABI.
    foreign: bool,
    /// Defined here and callable from other objects.
    exported: bool,
    abi: Abi,
    /// A view result's element and rank: its descriptor goes to the slot.
    view: Option<(ElementType, u8)>,
    method: bool,
    /// A BASIC float result's near pointer, a hidden last parameter the
    /// result is stored through and which comes back in `ax`.
    result_pointer: Option<TypeName>,
    /// A BASIC string function's result: the near descriptor pointer it
    /// returns, of the copy BASIC takes.
    string_result: Option<TypeName>,
}

#[derive(Clone, Copy, Debug)]
enum SignatureParameter {
    Scalar(TypeName),
    /// An owned aggregate, passed as a far pointer to the caller's copy.
    Owned {
        struct_id: u32,
        pointer: u32,
    },
    Borrowed {
        mutable: bool,
        target: BindingType,
        pointer: u32,
        /// A slice passed by value: the far data pointer's type, after the
        /// `rank + 1` descriptor words. `None` passes the descriptor's address.
        data: Option<u32>,
    },
    /// A BASIC argument passed by reference: the near pointer `pointer`,
    /// through which the callee borrows `target`.
    Adapter {
        basic: super::syntax::Basic,
        adapter: super::syntax::Adapter,
        target: BindingType,
        pointer: TypeName,
    },
}

impl SignatureParameter {
    /// What it passes, by value or by borrow.
    fn passed(self) -> BindingType {
        match self {
            Self::Scalar(type_name) => BindingType::Scalar(type_name),
            Self::Owned { struct_id, .. } => BindingType::Struct(struct_id),
            Self::Borrowed { target, .. } | Self::Adapter { target, .. } => target,
        }
    }

    /// The values it passes: a slice split into parts is its descriptor
    /// words, then its data pointer.
    fn wire_types(
        self,
        word: u32,
    ) -> Vec<u32> {
        match self {
            Self::Borrowed { target: BindingType::Slice { rank, .. }, data: Some(data), .. } => {
                let mut wire = vec![word; usize::from(rank) + 1];
                wire.push(data);
                wire
            }
            _ => vec![self.hir_type()],
        }
    }

    fn hir_type(self) -> u32 {
        match self {
            Self::Scalar(type_name) | Self::Adapter { pointer: type_name, .. } => type_id(type_name),
            Self::Owned { pointer, .. } | Self::Borrowed { pointer, .. } => pointer,
        }
    }
}

#[derive(Clone, Debug)]
enum Storage {
    Parameter(u32),
    Reference(u32),
    Slice(u32),
    Place(u32),
    ArrayView {
        place: u32,
        index: hir::Operand,
    },
    /// A lambda, compiled where it is called: its index in `lambdas`.
    Lambda(u32),
}

/// Where `break` and `continue` go, and the scopes each leaves.
#[derive(Clone, Copy, Debug)]
struct Loop {
    exit: u32,
    exit_depth: usize,
    next: u32,
    next_depth: usize,
}

impl Loop {
    fn new(
        exit: u32,
        next: u32,
        depth: usize,
    ) -> Self {
        Self { exit, exit_depth: depth, next, next_depth: depth }
    }
}

/// Where a struct binding's bytes are; a by-value parameter has none.
fn binding_view(
    struct_id: u32,
    storage: &Storage,
    mutable: bool,
    owner: &str,
) -> Option<StructView> {
    let (place, pointer, indices) = match storage {
        Storage::Place(place) => (*place, None, Vec::new()),
        Storage::ArrayView { place, index } => (*place, None, vec![index.clone()]),
        Storage::Reference(pointer) => (0, Some(*pointer), Vec::new()),
        Storage::Parameter(_) => return None,
        Storage::Slice(_) | Storage::Lambda(_) => {
            unreachable!("a struct binding is a place or a reference")
        }
    };
    Some(StructView { struct_id, place, pointer, indices, offset: 0, mutable, owner: owner.into() })
}

#[derive(Clone, Debug)]
struct Binding {
    type_: BindingType,
    mutable: bool,
    storage: Storage,
}

#[derive(Clone, Debug)]
struct StructView {
    /// The struct's type; in a fixed array's view, the array's.
    struct_id: u32,
    place: u32,
    pointer: Option<u32>,
    indices: Vec<hir::Operand>,
    offset: u32,
    mutable: bool,
    owner: String,
}

/// A store prepared before any is made, so every value is read first: one
/// value to one place, or a run of `count` cells of `element` from
/// `destination` on, stored as one counted loop the optimizer prices.
#[derive(Clone, Debug)]
enum Store {
    One(hir::Operand, hir::Operand),
    /// `count` bytes of `source`, copied byte for byte.
    Bytes {
        destination: StructView,
        source: StructView,
        count: u32,
    },
    Run {
        destination: StructView,
        element: ElementType,
        count: u32,
        source: RunSource,
    },
}

/// What a run of cells gets.
#[derive(Clone, Debug)]
enum RunSource {
    /// This value in every cell.
    Value(hir::Operand),
    /// This struct in every cell.
    Struct(StructView),
    /// The cells of another run, read as the run is stored.
    Cells(StructView),
}

#[derive(Clone, Debug)]
enum AssignmentPlace {
    Scalar(hir::Operand, TypeName),
    Struct(StructView),
    /// A whole fixed array: its view, element and shape.
    Array(StructView, ElementType, Shape),
    /// A field of the bits value of type `packed` kept at `place`.
    Bits {
        place: hir::Operand,
        packed: TypeName,
        field: bits::BitField,
    },
}

/// Where an indexed element lives.
enum ElementAt {
    Element(u32, Vec<hir::Operand>),
    Pointer(u32),
}

impl ElementAt {
    fn operand(
        self,
        type_id: u32,
    ) -> hir::Operand {
        match self {
            Self::Element(place, indices) => hir::Operand::ArrayElement(place, indices),
            Self::Pointer(base) => {
                hir::Operand::IndirectPlace { base, offset: 0, type_id, inbounds: true, member: None }
            }
        }
    }

    /// A struct view's place, pointer, and indices.
    fn parts(self) -> (u32, Option<u32>, Vec<hir::Operand>) {
        match self {
            Self::Element(place, indices) => (place, None, indices),
            Self::Pointer(pointer) => (0, Some(pointer), Vec::new()),
        }
    }
}

/// A fixed array's dimensions, row-major: the last index is contiguous.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Shape {
    rank: u8,
    dims: [u32; MAX_RANK],
}

impl Shape {
    fn new(dims: &[u32]) -> Self {
        let mut all = [1; MAX_RANK];
        all[..dims.len()].copy_from_slice(dims);
        Self { rank: dims.len() as u8, dims: all }
    }

    fn dims(&self) -> &[u32] {
        &self.dims[..self.rank as usize]
    }

    fn len(&self) -> u32 {
        self.dims().iter().product()
    }

    /// Each dimension's stride in elements; the last one is 1.
    fn strides(&self) -> Vec<u32> {
        let dims = self.dims();
        (0..dims.len()).map(|axis| dims[axis + 1..].iter().product()).collect()
    }

    /// The descriptor's words, in order, with their names.
    fn descriptor(&self) -> Vec<(String, u32)> {
        let mut words = Vec::new();
        for (axis, length) in self.dims().iter().enumerate() {
            let name = if self.rank == 1 { "length".into() } else { format!("dim{axis}") };
            words.push((name, *length));
        }
        words.push(("capacity".into(), self.len()));
        words
    }
}

/// The descriptor before an array's data, or in a view before its data
/// pointer: the dimensions, then the capacity, each a usize word. Storage is
/// row-major and contiguous, so the strides follow from the dimensions.
mod descriptor {
    /// The descriptor of a program's own arrays and views: each word `word`
    /// bytes, the target's usize.
    pub fn dim(
        axis: u8,
        word: u32,
    ) -> u32 {
        word * u32::from(axis)
    }

    pub fn capacity(
        rank: u8,
        word: u32,
    ) -> u32 {
        dim(rank, word)
    }

    /// The descriptor's size, and so a view's data pointer offset.
    pub fn size(
        rank: u8,
        word: u32,
    ) -> u32 {
        capacity(rank, word) + word
    }

    /// A BASIC array's descriptor: its words are 16 bits whatever the target.
    pub mod basic {
        pub fn dim(axis: u8) -> u32 {
            super::dim(axis, 2)
        }

        pub fn capacity(rank: u8) -> u32 {
            super::capacity(rank, 2)
        }

        pub fn size(rank: u8) -> u32 {
            super::size(rank, 2)
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BindingType {
    Scalar(TypeName),
    Slice { element: ElementType, rank: u8 },
    Array { element: ElementType, shape: Shape },
    Struct(u32),
}

impl BindingType {
    /// A one-dimensional sequence's element and, when fixed, its length.
    fn array(self) -> Option<(ElementType, Option<u32>)> {
        match self {
            Self::Slice { element, rank: 1 } => Some((element, None)),
            Self::Array { element, shape } if shape.rank == 1 => Some((element, Some(shape.len()))),
            _ => None,
        }
    }

    /// Any array's element, rank, and shape when fixed.
    fn ranked(self) -> Option<(ElementType, u8, Option<Shape>)> {
        match self {
            Self::Slice { element, rank } => Some((element, rank, None)),
            Self::Array { element, shape } => Some((element, shape.rank, Some(shape))),
            Self::Scalar(_) | Self::Struct(_) => None,
        }
    }
}

#[derive(Clone, Debug)]
struct TypedOperand {
    operand: Option<hir::Operand>,
    type_name: TypeName,
}

#[derive(Clone, Debug)]
/// A function's HIR, and what the whole program's checks need of it.
struct Compiled {
    function: hir::Function,
    /// The module variables it lends to the calls it makes.
    lends: Vec<modref::Lend>,
    /// Its `&` and `&mut` parameters.
    references: Vec<llrm_codegen::hir::facts::Subject>,
    /// Its borrowed parameters, views too, by ordinal.
    borrowed: Vec<(usize, llrm_codegen::hir::facts::Subject)>,
    /// Where those parameters may go.
    escapes: Vec<captures::Escape>,
}

struct BlockBuilder {
    id: u32,
    instructions: Vec<hir::Instruction>,
    terminator: Option<hir::Terminator>,
}

/// A concrete function's parameters and result, as its callers see them.
fn signature(
    types: &mut TypeRegistry,
    function: &Function,
    id: u32,
) -> Result<Signature, Diagnostic> {
    let mut parameters = BTreeMap::new();
    for parameter in &function.parameters {
        if parameters.insert(&parameter.name, parameter.span).is_some() {
            return Err(Diagnostic::new(
                parameter.span,
                format!("parameter {:?} is declared more than once", parameter.name),
            ));
        }
        // A default is evaluated at each call site, in the caller's scope.
        if let Some(default) = parameter.default.as_ref().filter(|one| !is_constant(one)) {
            return Err(Diagnostic::new(default.span(), "a default must be a literal"));
        }
    }
    let resolved_parameters = function
        .parameters
        .iter()
        .map(|parameter| parameter_kind(types, parameter))
        .collect::<Result<Vec<_>, Diagnostic>>()?;
    // A function only this program calls takes each slice as its parts;
    // `unsplit` restores the descriptor where another compiler calls it.
    let resolved_parameters = resolved_parameters
        .into_iter()
        .map(|parameter| match parameter {
            SignatureParameter::Borrowed {
                mutable,
                target: target @ BindingType::Slice { element, .. },
                pointer,
                ..
            } => SignatureParameter::Borrowed { mutable, target, pointer, data: Some(types.pointer(element.id(), 0)) },
            other => other,
        })
        .collect::<Vec<_>>();
    let mut view = None;
    let (result, slot) = match types.parameter_target(&function.result, function.span)? {
        (BindingType::Scalar(type_name), _) => (type_name, None),
        (BindingType::Struct(struct_id), _) => (TypeName::Void, Some(struct_id)),
        (BindingType::Slice { element, rank }, _) => {
            view = Some((element, rank));
            (TypeName::Void, None)
        }
        (BindingType::Array { .. }, array) => (TypeName::Void, Some(array)),
    };
    Ok(Signature {
        id,
        name: function.name.clone(),
        parameters: resolved_parameters,
        formals: function.parameters.iter().map(|one| (one.name.clone(), one.default.clone())).collect(),
        result,
        slot,
        foreign: false,
        exported: false,
        abi: types.native,
        view,
        method: function.is_method(),
        result_pointer: None,
        string_result: None,
    })
}

fn parameter_kind(
    types: &mut TypeRegistry,
    parameter: &Parameter,
) -> Result<SignatureParameter, Diagnostic> {
    match &parameter.type_ {
        ParameterType::Owned(TypeAnnotation::Value(spec)) if super::syntax::Adapter::of(spec).is_some() => {
            Ok(types.adapter_parameter(spec, parameter.span)?.expect("an adapter"))
        }
        ParameterType::Owned(annotation) => match types.parameter_target(annotation, parameter.span)? {
            (BindingType::Scalar(type_name), _) => Ok(SignatureParameter::Scalar(type_name)),
            (BindingType::Struct(struct_id), _) => {
                Ok(SignatureParameter::Owned { struct_id, pointer: types.pointer(struct_id, 0) })
            }
            _ => Err(Diagnostic::new(parameter.span, "an array parameter is borrowed: '&T[N]' or '&[T]'")),
        },
        ParameterType::Borrowed { mutable, target } => {
            let (mut target, target_id) = types.parameter_target(target, parameter.span)?;
            // `&string` is a view, the descriptor `&[char]` is; `&mut string`
            // borrows the owned string, which may grow.
            if target == BindingType::Scalar(TypeName::String) && !mutable {
                target = BindingType::Slice { element: ElementType::Scalar(TypeName::Char), rank: 1 };
            }
            let pointer = match target {
                BindingType::Slice { element, rank } => types.slice_pointer(element, rank),
                _ => types.pointer(target_id, 0),
            };
            Ok(SignatureParameter::Borrowed { mutable: *mutable, target, pointer, data: None })
        }
    }
}

pub fn compile(
    module: &Module,
    module_name: &str,
    frontend: &super::Frontend,
) -> Result<String, Diagnostic> {
    Ok(program(module, module_name, None, frontend)?.json())
}

/// Type-checks `module` as `compile` does: what the checker learned of the
/// names it spells, and the first error.
pub fn check(
    module: &Module,
    frontend: &super::Frontend,
) -> (Vec<Fact>, Result<(), Diagnostic>) {
    let facts = RefCell::new(Vec::new());
    let checked = program(module, "", Some(&facts), frontend).map(drop);
    (facts.into_inner(), checked)
}

fn program(
    module: &Module,
    module_name: &str,
    facts: Option<&RefCell<Vec<Fact>>>,
    frontend: &super::Frontend,
) -> Result<hir::Program, Diagnostic> {
    let mut types = TypeRegistry::new(frontend.sizes(), frontend.native(), frontend.conventions.clone(), frontend.bits);
    types.symbols = frontend.symbols.clone();
    types.warnings = frontend.warn_target_width.then(|| frontend.warnings.clone());
    types.registers = frontend.registers.clone();
    types.register_fixed_types(&module.fixed_types)?;
    types.register_aggregates(&module.structs, &module.enums)?;
    types.register_drops(&module.functions.iter().collect::<Vec<_>>())?;
    let mut literals = LiteralPool { word: frontend.sizes().near, ..Default::default() };
    types.register_statics(&module.statics, &statics::shared(module), module_name, &mut literals)?;
    let declared: Vec<Function> = module.functions.iter().map(|one| types.with_owner_generics(one)).collect();
    let (generators, functions): (Vec<&Function>, Vec<&Function>) =
        declared.iter().partition(|one| generators::is_generator(one));
    let (templates, concrete): (Vec<&Function>, Vec<&Function>) =
        functions.into_iter().partition(|one| !one.generics.is_empty());
    for function in &module.functions {
        let owner = function.name.split_once('.').map(|(owner, _)| owner);
        if owner.and_then(lexer::keyword).as_ref().and_then(parser::primitive).is_some() {
            return Err(Diagnostic::new(
                function.span,
                format!("only the language defines {}'s methods", owner.expect("a method")),
            ));
        }
    }
    let mut signatures = BTreeMap::new();
    for (index, function) in concrete.iter().enumerate() {
        if signatures.contains_key(&function.name) {
            return Err(Diagnostic::new(
                function.span,
                format!("function {:?} is declared more than once", function.name),
            ));
        }
        let mut signature = signature(&mut types, function, index as u32 + 1)?;
        if let Some(export) = module.exports.get(&function.name) {
            let abi = export.abi.map(|abi| abi.resolved(types.native));
            if let Some(abi) = abi {
                signature.abi = abi;
                foreign::check_foreign(&mut types, &mut signature, &function.name, function.span)?;
            }
            signature.exported = true;
            signature.unsplit();
            signature.name = export
                .symbol
                .clone()
                .unwrap_or_else(|| abi.map_or_else(|| function.name.clone(), |abi| types.symbol(abi, &function.name)));
        } else {
            foreign::check_adapters(&signature, &function.name, function.span)?;
        }
        signatures.insert(function.name.clone(), signature);
    }
    for declared in &module.externs {
        let id = signatures.len() as u32 + 1;
        let name = declared.function.name.clone();
        if signatures.contains_key(&name) {
            return Err(Diagnostic::new(
                declared.function.span,
                format!("function {name:?} is declared more than once"),
            ));
        }
        signatures.insert(name, foreign::foreign_signature(&mut types, declared, id)?);
    }

    let mut callables: Vec<_> = signatures.values().map(|signature| signature.callable(&mut types)).collect();
    // `@noipa`: the callables no interprocedural pass may use or change.
    let no_ipa: Vec<u32> =
        module.noipa.iter().filter_map(|name| signatures.get(name)).map(|signature| signature.id).collect();
    let mut builtin_ids = BTreeMap::new();
    let routines: Vec<_> = print_builtins(&mut types)
        .into_iter()
        .map(|(name, parameters)| (name, parameters, TypeName::Void))
        .chain(runtime::routines(&mut types))
        .collect();
    // The runtime defines the routines it exports, and its own code calls
    // those.
    let defined: BTreeMap<String, u32> = signatures.values().map(|one| (one.name.clone(), one.id)).collect();
    for (name, parameters, result) in routines {
        if let Some(&id) = defined.get(name) {
            builtin_ids.insert(name, (id, result));
            continue;
        }
        let id = callables.len() as u32 + 1;
        builtin_ids.insert(name, (id, result));
        callables.push(hir::Callable {
            id,
            name: name.into(),
            result_type: (result != TypeName::Void).then(|| type_id(result)),
            parameter_types: parameters,
            defined: false,
        });
    }
    let templates = RefCell::new(instances::Templates::new(
        templates,
        generators,
        &module.protocols,
        &module.library,
        callables.len() as u32 + 1,
    ));
    let mut compiled = Vec::new();
    for function in concrete {
        let signature = signatures.get(&function.name).expect("collected function");
        compiled.push(
            FunctionCompiler::new(
                function,
                signature,
                &signatures,
                &templates,
                &builtin_ids,
                &module.private_methods,
                &mut literals,
                &mut types,
                facts,
                frontend.unchecked_bounds,
                frontend.debug,
                frontend.float_store,
            )?
            .compile(function)?,
        );
    }
    // Each instance a call asked for, and those its own calls ask for; then
    // each dispatcher a call through a function value needs, once every
    // function converted to its type is known.
    let mut dispatchers = Vec::new();
    loop {
        let pending = templates.borrow_mut().next_pending();
        if pending.is_none() && dispatchers.is_empty() {
            dispatchers = types.dispatcher_bodies(Span::new(0, 0, 0));
        }
        let Some((function, signature)) = pending.or_else(|| {
            let dispatcher = dispatchers.pop()?;
            let signature = templates.borrow().instance(&dispatcher.name).expect("declared");
            Some((dispatcher, signature))
        }) else {
            break;
        };
        compiled.push(
            FunctionCompiler::new(
                &function,
                &signature,
                &signatures,
                &templates,
                &builtin_ids,
                &module.private_methods,
                &mut literals,
                &mut types,
                facts,
                frontend.unchecked_bounds,
                frontend.debug,
                frontend.float_store,
            )?
            .compile(&function)?,
        );
    }
    callables.extend(templates.borrow().callables(&mut types));
    let functions = checked(compiled, &builtin_ids, &literals)?;
    // A module variable sits where its type's accesses are aligned.
    let mut stated = llrm_codegen::hir::facts::Builder::new("nib");
    for (subject, fact) in types.tag_ranges() {
        stated.state(subject, fact);
    }
    for layout in types.statics.values().filter(|one| one.align > 1) {
        stated.state(
            llrm_codegen::hir::facts::Subject::Object(i64::from(layout.symbol)),
            llrm_mir::facts::Fact::Align(u64::from(layout.align)),
        );
    }
    // What the runtime's routines do, which no body shows: one that ends the
    // program touches nothing a caller's loop reads back, and one that prints
    // a value touches only the runtime's own state.
    for callable in callables.iter().filter(|one| !one.defined) {
        use llrm_codegen::abi::nib as routines;
        let subject = llrm_codegen::hir::facts::Subject::Callable(i64::from(callable.id));
        let name = callable.name.as_str();
        if routines::TERMINATING.contains(&name) {
            stated.state(subject, llrm_mir::facts::Fact::NoReturn);
        }
        if routines::RUNTIME_STATE_ONLY.contains(&name) || routines::TERMINATING.contains(&name) {
            stated.state(subject, llrm_mir::facts::Fact::Memory(llrm_mir::facts::Effect::Inaccessible));
        } else if routines::READ_ONLY.contains(&name) {
            stated.state(subject, llrm_mir::facts::Fact::Memory(llrm_mir::facts::Effect::Read));
        }
    }
    for id in no_ipa {
        stated.state(llrm_codegen::hir::facts::Subject::Callable(i64::from(id)), llrm_mir::facts::Fact::NoIpa);
    }
    let debug = frontend.debug.then(|| debug::described(&functions, &types));
    let program = hir::Program {
        module_name: module_name.into(),
        types: types.types,
        functions,
        callables,
        facts: stated.finish(),
        data: literals.data,
        debug,
        descriptor_word: frontend.sizes().near,
    };
    Ok(program)
}

/// The functions, once every lend in them is checked. A `&` or `&mut`
/// parameter of a function only this module calls is then stated noalias:
/// no other argument reaches what it does (calls.rs), and no callee writes
/// a module variable lent to it (modref.rs). Other objects call an entry,
/// exported or with its address taken, unchecked.
fn checked(
    compiled: Vec<Compiled>,
    builtin_ids: &BTreeMap<&'static str, (u32, TypeName)>,
    literals: &LiteralPool,
) -> Result<Vec<hir::Function>, Diagnostic> {
    let lends: Vec<modref::Lend> = compiled.iter().flat_map(|one| one.lends.iter().cloned()).collect();
    let addressed: BTreeSet<u32> = literals.data.iter().filter_map(|one| one.code).collect();
    let entry = |function: &hir::Function| function.exported || addressed.contains(&function.id);
    let kept = captures::kept(&compiled);
    let mut functions = Vec::new();
    for Compiled { mut function, references, borrowed, .. } in compiled {
        let mut stated = llrm_codegen::hir::facts::Builder::new("nib");
        if !entry(&function) {
            for subject in references {
                stated.state(subject, llrm_mir::facts::Fact::NoAlias);
            }
        }
        // A borrow cannot outlive its call unless the function keeps it.
        for (ordinal, subject) in borrowed {
            if !kept.contains(&(function.name.clone(), ordinal)) {
                stated.state(subject, llrm_mir::facts::Fact::NoCapture);
            }
        }
        function.facts.extend(stated.finish());
        functions.push(function);
    }
    let runtime: BTreeSet<&str> = builtin_ids.keys().copied().collect();
    let entries: BTreeSet<&str> = functions.iter().filter(|one| entry(one)).map(|one| one.name.as_str()).collect();
    modref::check_lends(&functions, &lends, &runtime, &entries)?;
    Ok(functions)
}

fn print_builtins(types: &mut TypeRegistry) -> Vec<(&'static str, Vec<u32>)> {
    let mut out =
        vec![(rt::PRINT_NEWLINE, Vec::new()), (print_name(TypeName::String), runtime::scalars(&[TypeName::String]))];
    for type_name in [
        TypeName::Bool,
        TypeName::Char,
        TypeName::I8,
        TypeName::U8,
        TypeName::I16,
        TypeName::U16,
        TypeName::I32,
        TypeName::U32,
        TypeName::F32,
        TypeName::F64,
    ] {
        out.push((print_name(type_name), runtime::scalars(&[type_name])));
    }
    // These are formatting boundaries, not arithmetic helpers. They receive
    // the signed raw storage value followed by its fractional-bit count and
    // write canonical base-10 integer.fraction text. The formatter keeps one
    // digit after the point and trims any further trailing zeroes.
    out.push((rt::PRINT_Q2, runtime::scalars(&[TypeName::I16, TypeName::U8])));
    out.push((rt::PRINT_Q4, runtime::scalars(&[TypeName::I32, TypeName::U8])));
    out.push((rt::PRINT_VIEW, vec![runtime::text_view(types)]));
    out
}

/// What a type is called where it has no default formatter (`print` and an
/// f-string take a number, a bool, a char, a string, an enum or a fixed-point
/// value; the rest is a program's own `display`), and none where it has one.
pub(super) fn unformatted(type_name: TypeName) -> Option<&'static str> {
    match type_name.plain() {
        TypeName::Vector { .. } => Some("vec"),
        TypeName::Dictionary { .. } => Some("dict"),
        TypeName::Function { .. } => Some("function"),
        TypeName::Bits { .. } => Some("bits value"),
        TypeName::Pointer { .. } => Some("pointer"),
        TypeName::Addr => Some("address"),
        _ => None,
    }
}

fn print_name(type_name: TypeName) -> &'static str {
    match type_name.plain() {
        TypeName::Word { .. } => unreachable!("plain() is never a word"),
        TypeName::String => rt::PRINT_STRING,
        TypeName::Addr => unreachable!("addresses have no default formatter"),
        TypeName::Enum { .. }
        | TypeName::Vector { .. }
        | TypeName::Dictionary { .. }
        | TypeName::Function { .. }
        | TypeName::Bits { .. }
        | TypeName::Pointer { .. } => {
            unreachable!("no default formatter")
        }
        TypeName::Bool => rt::PRINT_BOOL,
        TypeName::Char => rt::PRINT_CHAR,
        TypeName::I8 => rt::PRINT_I1,
        TypeName::U8 => rt::PRINT_U1,
        TypeName::I16 => rt::PRINT_I2,
        TypeName::U16 => rt::PRINT_U2,
        TypeName::I32 => rt::PRINT_I4,
        TypeName::U32 => rt::PRINT_U4,
        TypeName::F32 => rt::PRINT_R4,
        TypeName::F64 => rt::PRINT_R8,
        TypeName::Fixed { storage: FixedStorage::I16, .. } => rt::PRINT_Q2,
        TypeName::Fixed { storage: FixedStorage::I32, .. } => rt::PRINT_Q4,
        TypeName::Void | TypeName::I64 => unreachable!(),
    }
}

struct FunctionCompiler<'a> {
    signature: &'a Signature,
    signatures: &'a BTreeMap<String, Signature>,
    templates: &'a RefCell<instances::Templates>,
    /// Each runtime routine's callable and result.
    builtin_ids: &'a BTreeMap<&'static str, (u32, TypeName)>,
    /// The linker's methods without `pub`, each with its module (section 14).
    private_methods: &'a BTreeMap<String, u16>,
    values: Vec<hir::Value>,
    places: Vec<hir::Place>,
    blocks: Vec<BlockBuilder>,
    /// The block of each panic routine's call in this function, which every
    /// check of it shares.
    panic_blocks: BTreeMap<&'static str, u32>,
    current: u32,
    parameters: Vec<u32>,
    stated: llrm_codegen::hir::facts::Builder,
    calls: Vec<hir::CallSite>,
    scopes: Vec<BTreeMap<String, Binding>>,
    /// The scopes of the code a lambda is inlined into, innermost last: its
    /// bindings still hold their borrows while the lambda runs.
    enclosing: Vec<Vec<BTreeMap<String, Binding>>>,
    loops: Vec<Loop>,
    /// The generators being inlined, innermost last, whose `yield`s run a loop
    /// body.
    consumers: Vec<generators::Consumer>,
    /// Scopes a name cannot be found in: a generator's, from the loop body it
    /// runs.
    hidden: Vec<std::ops::Range<usize>>,
    /// How many `unsafe:` blocks enclose the statement compiled.
    unsafe_depth: u32,
    unchecked_bounds: bool,
    /// `-g`: the source line of the statement being compiled, 0 for none;
    /// and each source parameter's value and name.
    debug: bool,
    float_store: bool,
    line: u32,
    named_parameters: Vec<(u32, String)>,
    next_value: u32,
    next_place: u32,
    /// Counts down the ids of bindings that only type a generator's body.
    next_unbound: u32,
    /// Numbers the hidden names the compiler binds.
    next_hidden: u32,
    /// The generator calls in the statement being compiled that a loop
    /// consumes.
    consumed: Vec<Span>,
    next_instruction: u32,
    next_frame_offset: i32,
    literals: &'a mut LiteralPool,
    types: &'a mut TypeRegistry,
    /// Where to keep what the checker learns, when a caller asked.
    facts: Option<&'a RefCell<Vec<Fact>>>,
    constant_places: BTreeMap<u32, u32>,
    rules: &'static Rules,
    /// Places whose bindings own and drop what they hold.
    owned_places: BTreeSet<u32>,
    /// Immutable owning locals bound to a literal: static data, which no drop
    /// frees.
    static_places: BTreeSet<u32>,
    /// Owned aggregate parameters, by their pointer value.
    owned_references: BTreeSet<u32>,
    moves: moves::Moves,
    /// Each owning local's live flag, when its type holds a `drop`.
    drop_flags: BTreeMap<moves::Owner, u32>,
    /// The flag of each field with a `drop` that moved on some paths only.
    field_flags: BTreeMap<moves::Moved, u32>,
    /// Where each field with a `drop` moved: block, instruction.
    field_moves: Vec<(moves::Moved, u32, usize)>,
    /// Where an owner, or a field of it, was given a value again.
    field_refills: Vec<(moves::Moved, u32, usize)>,
    /// What each owning value read by name came from.
    origins: BTreeMap<u32, ownership::Origin>,
    /// Owned values the current statement made and has not moved.
    temporaries: Vec<(hir::Operand, TypeName)>,
    /// Call results read in place, whose owned fields drop with the statement.
    aggregate_temporaries: Vec<StructView>,
    lambdas: Vec<lambdas::Lambda>,
    /// The owners each reference or view binding borrows, by its value.
    borrowed_from: BTreeMap<borrows::BorrowKey, BTreeSet<borrows::Root>>,
    /// The borrows each owner holds in its value, stored there.
    held: BTreeMap<borrows::BorrowKey, BTreeSet<borrows::Root>>,
    /// How long each parameter's binding lives, as a root.
    parameter_lives: BTreeMap<borrows::BorrowKey, borrows::Life>,
    /// Views bound with `let mut`, which an assignment reseats.
    reseatable: BTreeSet<u32>,
    /// The module variables this function lends to the calls it makes.
    lends: Vec<modref::Lend>,
    /// The statement being compiled, where a scope it ends drops its owners.
    statement_span: Span,
    /// Whether the statement takes an address in a huge module variable.
    huge_address: bool,
    /// The values loaded from a length or capacity word: usize, which an
    /// implicit conversion may narrow.
    lengths: std::collections::BTreeSet<u32>,
    /// Changes to borrowed owners, refused if a holder is used after one.
    conflicts: Vec<liveness::Conflict>,
    /// The stores that give a reseated view a new descriptor, by block and
    /// instruction: each redefines the view, as an assignment does a name.
    reseats: BTreeSet<(u32, usize)>,
    /// The `let mut` references, whose pointers live in a place each.
    reference_cells: Vec<references::ReferenceCell>,
    /// Module variables borrowed across a call, lent to it if the holder is
    /// used after it.
    across: Vec<liveness::Across>,
    /// Its `&` and `&mut` parameters.
    references: Vec<llrm_codegen::hir::facts::Subject>,
    /// Its borrowed parameters, views too, by ordinal, with their subjects.
    borrowed: Vec<(usize, llrm_codegen::hir::facts::Subject)>,
    /// The ordinal of each borrowed parameter, by its binding's identity.
    borrowed_ordinals: BTreeMap<borrows::BorrowKey, usize>,
    /// Where its borrowed parameters may go.
    escapes: Vec<captures::Escape>,
    /// The named sequences `for` loops are walking, outermost first.
    iterated: Vec<borrows::Root>,
    /// The elements a loop walks, as references: written through, they
    /// change the elements, not the sequence the walk borrows.
    walking: BTreeSet<borrows::BorrowKey>,
}

impl<'a> FunctionCompiler<'a> {
    /// The word of a length, capacity or index: usize.
    fn word(&self) -> TypeName {
        self.types.word()
    }

    /// `word`'s type id.
    fn word_id(&self) -> u32 {
        self.types.word_id()
    }

    /// The bytes of a word.
    fn word_bytes(&self) -> u32 {
        self.types.word_bytes()
    }

    fn new(
        function: &Function,
        signature: &'a Signature,
        signatures: &'a BTreeMap<String, Signature>,
        templates: &'a RefCell<instances::Templates>,
        builtin_ids: &'a BTreeMap<&'static str, (u32, TypeName)>,
        private_methods: &'a BTreeMap<String, u16>,
        literals: &'a mut LiteralPool,
        types: &'a mut TypeRegistry,
        facts: Option<&'a RefCell<Vec<Fact>>>,
        unchecked_bounds: bool,
        debug: bool,
        float_store: bool,
    ) -> Result<Self, Diagnostic> {
        let mut compiler = Self {
            signature,
            signatures,
            templates,
            builtin_ids,
            private_methods,
            values: Vec::new(),
            places: Vec::new(),
            blocks: vec![BlockBuilder { id: 1, instructions: Vec::new(), terminator: None }],
            panic_blocks: BTreeMap::new(),
            current: 1,
            parameters: Vec::new(),
            stated: llrm_codegen::hir::facts::Builder::new("nib"),
            calls: Vec::new(),
            scopes: vec![BTreeMap::new()],
            enclosing: Vec::new(),
            loops: Vec::new(),
            consumers: Vec::new(),
            hidden: Vec::new(),
            unsafe_depth: 0,
            unchecked_bounds,
            debug,
            float_store,
            line: 0,
            named_parameters: Vec::new(),
            next_value: 1,
            next_place: 1,
            next_hidden: 1,
            next_unbound: u32::MAX,
            consumed: Vec::new(),
            next_instruction: 1,
            next_frame_offset: 0,
            literals,
            types,
            facts,
            constant_places: BTreeMap::new(),
            rules: &conversions::I386_REAL_MODE,
            owned_places: BTreeSet::new(),
            static_places: BTreeSet::new(),
            owned_references: BTreeSet::new(),
            moves: moves::Moves::default(),
            drop_flags: BTreeMap::new(),
            field_flags: BTreeMap::new(),
            field_moves: Vec::new(),
            field_refills: Vec::new(),
            origins: BTreeMap::new(),
            temporaries: Vec::new(),
            aggregate_temporaries: Vec::new(),
            lambdas: Vec::new(),
            borrowed_from: BTreeMap::new(),
            held: BTreeMap::new(),
            parameter_lives: BTreeMap::new(),
            reseatable: BTreeSet::new(),
            lends: Vec::new(),
            statement_span: Span::new(0, 0, 0),
            huge_address: false,
            lengths: Default::default(),
            conflicts: Vec::new(),
            reseats: BTreeSet::new(),
            reference_cells: Vec::new(),
            across: Vec::new(),
            references: Vec::new(),
            borrowed: Vec::new(),
            borrowed_ordinals: BTreeMap::new(),
            escapes: Vec::new(),
            iterated: Vec::new(),
            walking: BTreeSet::new(),
        };
        // Module variables are the outermost scope; parameters and the body
        // share the next, and hide them.
        compiler.bind_statics();
        compiler.scopes.push(BTreeMap::new());
        if let (Some(struct_id), Some(_)) = (signature.slot, signature.in_registers(compiler.types)) {
            let width = compiler.types.width(struct_id);
            let place = compiler.local_place(RESULT, struct_id, width, true);
            let binding = Binding {
                type_: compiler.types.aggregate_binding(struct_id),
                mutable: true,
                storage: Storage::Place(place),
            };
            compiler.scopes.last_mut().expect("scope").insert(RESULT.into(), binding);
        } else if signature.string_result.is_some() {
            // The view is returned here, in this frame, and copied before the
            // return.
            let view = compiler.view_slot(ElementType::Scalar(TypeName::Char), 1);
            let binding = Binding {
                type_: BindingType::Slice { element: ElementType::Scalar(TypeName::Char), rank: 1 },
                mutable: true,
                storage: Storage::Slice(view),
            };
            compiler.scopes.last_mut().expect("scope").insert(RESULT.into(), binding);
        } else if let Some(pointer) = signature.slot_pointer(compiler.types) {
            let value = compiler.value_type(pointer);
            compiler.parameters.push(value);
            let (type_, storage) = match (signature.slot, signature.view) {
                (Some(struct_id), _) => (compiler.types.aggregate_binding(struct_id), Storage::Reference(value)),
                (None, Some((element, rank))) => (BindingType::Slice { element, rank }, Storage::Slice(value)),
                (None, None) => unreachable!("a slot holds an aggregate or a view"),
            };
            compiler.scopes.last_mut().expect("scope").insert(RESULT.into(), Binding { type_, mutable: true, storage });
        }
        for (ordinal, (parameter, resolved)) in function.parameters.iter().zip(&signature.parameters).enumerate() {
            let word = compiler.types.word_id();
            let values: Vec<u32> = resolved.wire_types(word).into_iter().map(|one| compiler.value_type(one)).collect();
            compiler.parameters.extend(values.iter().copied());
            // The parameter itself, or a slice's data pointer, the last part.
            let value = *values.last().expect("a parameter is at least one value");
            let subject = llrm_codegen::hir::facts::Subject::Param {
                function: i64::from(signature.id),
                index: compiler.parameters.len() as i64 - 1,
            };
            if matches!(resolved, SignatureParameter::Borrowed { .. }) {
                compiler.borrowed.push((ordinal, subject));
            }
            match *resolved {
                // A borrowed view's descriptor is the caller's, and only
                // reseating a binding writes one: no parameter is reseated.
                // A slice passed in parts holds the caller's data, read only
                // where the borrow is shared.
                SignatureParameter::Borrowed { mutable, target: BindingType::Slice { .. }, data: Some(_), .. } => {
                    // The checker keeps a mutable lend apart from every other
                    // argument of the call, so nothing else reaches the data.
                    compiler.stated.state(subject, llrm_mir::facts::Fact::NoAlias);
                    if !mutable {
                        compiler.stated.state(subject, llrm_mir::facts::Fact::ReadOnly);
                    }
                }
                SignatureParameter::Borrowed { target: BindingType::Slice { rank, .. }, .. } => {
                    let view_bytes = descriptor::size(rank, compiler.word_bytes()) + 4;
                    compiler
                        .stated
                        .state(subject, llrm_mir::facts::Fact::NoAlias)
                        .state(subject, llrm_mir::facts::Fact::ReadOnly)
                        .state(subject, llrm_mir::facts::Fact::Dereferenceable(u64::from(view_bytes)));
                }
                // A reference is made from a place, so it is not null and
                // points at the whole of what it borrows; a shared one cannot
                // write it. Whether nothing else reaches it depends on its
                // callers (`unaliased`). An owned aggregate is the caller's
                // private copy, made for this call: nothing else reaches it, so
                // it is as unaliased as a borrow proven so, and by
                // construction.
                SignatureParameter::Owned { .. } => compiler.references.push(subject),
                SignatureParameter::Borrowed { mutable, target, .. } => {
                    if let Some(bytes) = compiler.types.referent_bytes(target) {
                        compiler
                            .stated
                            .state(subject, llrm_mir::facts::Fact::NonNull)
                            .state(subject, llrm_mir::facts::Fact::Dereferenceable(u64::from(bytes)));
                        if !mutable {
                            compiler.stated.state(subject, llrm_mir::facts::Fact::ReadOnly);
                        }
                        compiler.references.push(subject);
                    }
                }
                _ => {}
            }
            let binding = match *resolved {
                SignatureParameter::Adapter { basic, adapter, target, pointer } => {
                    compiler.adapter_binding(basic, adapter, target, pointer, value, parameter.span)?
                }
                // The parts become a descriptor on this frame, so every use of
                // the slice is as before; promotion folds the stores and loads.
                SignatureParameter::Borrowed {
                    mutable,
                    target: target @ BindingType::Slice { .. },
                    pointer,
                    data: Some(_),
                } => {
                    compiler.named_parameters.push((value, parameter.name.clone()));
                    let words = values[..values.len() - 1].iter().map(|one| hir::Operand::Value(*one)).collect();
                    let hir::Operand::Value(descriptor) =
                        compiler.view_descriptor(&parameter.name, pointer, words, value)
                    else {
                        unreachable!("a descriptor's address is a value")
                    };
                    Binding { type_: target, mutable, storage: Storage::Slice(descriptor) }
                }
                _ => compiler.parameter_binding(&parameter.name, resolved, value),
            };
            let life = match resolved {
                SignatureParameter::Borrowed { .. } | SignatureParameter::Adapter { .. } => borrows::Life::Lent,
                _ => borrows::Life::Frame,
            };
            if let Some(owner) = borrows::identity(&binding.storage) {
                compiler.parameter_lives.insert(owner, life);
                if matches!(resolved, SignatureParameter::Borrowed { .. }) {
                    compiler.note_borrowed_parameter(owner, ordinal);
                }
                // A value passed in, or one a borrow reaches, holds only what
                // the caller lent: an owner of its own, below
                // none of this parameter's.
                let passed = match binding.type_ {
                    BindingType::Scalar(type_name) => Some(ElementType::Scalar(type_name)),
                    BindingType::Struct(id) => Some(ElementType::Struct(id)),
                    _ => None,
                };
                if passed.is_some_and(|one| compiler.holds_reference(one)) {
                    let held = borrows::BorrowKey::Place(compiler.types.lent_root());
                    let root = borrows::Root {
                        exact: false,
                        ..borrows::Root::new(held, &parameter.name, borrows::Life::Lent)
                    };
                    compiler.held.insert(owner, BTreeSet::from([root]));
                    if matches!(resolved, SignatureParameter::Borrowed { .. }) {
                        compiler.note_borrowed_parameter(held, ordinal);
                    }
                }
            }
            compiler.scopes.last_mut().expect("scope").insert(parameter.name.clone(), binding);
        }
        // physicalize stores the result through it, as the ABI says.
        if let Some(pointer) = signature.result_pointer {
            let value = compiler.value(pointer);
            compiler.parameters.push(value);
        }
        Ok(compiler)
    }

    /// How the callee sees parameter `name`, passed as `value`.
    fn parameter_binding(
        &mut self,
        name: &str,
        resolved: &SignatureParameter,
        value: u32,
    ) -> Binding {
        self.named_parameters.push((value, name.to_owned()));
        let (type_, mutable, storage) = match resolved {
            SignatureParameter::Adapter { .. } => unreachable!("an adapter binds through adapter_binding"),
            SignatureParameter::Scalar(type_name) => {
                (BindingType::Scalar(*type_name), false, Storage::Parameter(value))
            }
            SignatureParameter::Owned { struct_id, .. } => {
                (BindingType::Struct(*struct_id), false, Storage::Reference(value))
            }
            SignatureParameter::Borrowed { mutable, target, .. } => (
                *target,
                *mutable,
                if matches!(target, BindingType::Slice { .. }) {
                    Storage::Slice(value)
                } else {
                    Storage::Reference(value)
                },
            ),
        };
        // An owned string parameter is the callee's to drop: it gets a place to
        // null on a move.
        let storage = match (type_, storage) {
            (BindingType::Scalar(type_name), Storage::Parameter(value)) if ownership::needs_drop(type_name) => {
                let place = self.place(name, type_name, false);
                self.emit("store", Vec::new(), vec![hir::Operand::Place(place), hir::Operand::Value(value)], None);
                self.own(place);
                Storage::Place(place)
            }
            (BindingType::Struct(struct_id), Storage::Reference(pointer))
                if matches!(resolved, SignatureParameter::Owned { .. })
                    && self.element_needs_drop(ElementType::Struct(struct_id)) =>
            {
                self.own_aggregate(&Storage::Reference(pointer), struct_id);
                Storage::Reference(pointer)
            }
            (_, storage) => storage,
        };
        Binding { type_, mutable, storage }
    }

    fn compile(
        mut self,
        function: &Function,
    ) -> Result<Compiled, Diagnostic> {
        self.statements(&function.body)?;
        // After a loop only `break` leaves, the end is reached only if one
        // does.
        if self.open() && self.current != 1 && !self.reached(self.current) {
            self.terminate(hir::Terminator { kind: "unreachable", operands: Vec::new(), targets: Vec::new() });
        }
        if self.open() {
            let since = self.calls.len();
            self.drop_scopes(0);
            self.refuse_runtime(since, function.span)?;
            if self.signature.result == TypeName::Void && self.signature.slot.is_none() {
                self.terminate(hir::Terminator { kind: "return", operands: Vec::new(), targets: Vec::new() });
            } else {
                return Err(Diagnostic::new(
                    function.span,
                    format!("function {:?} can reach its end without returning", function.name),
                ));
            }
        }
        self.check_conflicts()?;
        self.lend_across();
        self.clear_moved();
        self.prune_unreachable();
        let blocks = self
            .blocks
            .into_iter()
            .map(|block| hir::Block {
                id: block.id,
                instructions: block.instructions,
                terminator: block.terminator.expect("every semantic block is terminated"),
            })
            .collect();
        let lends = std::mem::take(&mut self.lends);
        let references = std::mem::take(&mut self.references);
        let borrowed = std::mem::take(&mut self.borrowed);
        let escapes = std::mem::take(&mut self.escapes);
        let function = hir::Function {
            id: self.signature.id,
            name: self.signature.name.clone(),
            result_type: type_id(self.signature.returned(self.types)),
            values: self.values,
            places: self.places,
            blocks,
            entry: 1,
            parameters: self.parameters,
            facts: self.stated.finish(),
            calls: self.calls,
            exported: self.signature.exported,
            abi: hir::ProcedureAbi::of(
                self.signature.abi,
                self.signature.argument_bytes(&self.types),
                self.signature.exported,
            ),
            named_parameters: self.named_parameters,
        };
        Ok(Compiled { function, lends, references, borrowed, escapes })
    }

    fn prune_unreachable(&mut self) {
        let mut reachable = BTreeSet::new();
        let mut pending = vec![1_u32];
        while let Some(id) = pending.pop() {
            if !reachable.insert(id) {
                continue;
            }
            let block = &self.blocks[(id - 1) as usize];
            if let Some(terminator) = &block.terminator {
                pending.extend(terminator.targets.iter().copied());
            }
        }

        self.blocks.retain(|block| reachable.contains(&block.id));
        let instructions = self
            .blocks
            .iter()
            .flat_map(|block| block.instructions.iter().map(|instruction| instruction.id))
            .collect::<BTreeSet<_>>();
        self.calls.retain(|call| instructions.contains(&call.instruction));
        let function = i64::from(self.signature.id);
        self.stated.retain(|one| !matches!(
            one.subject,
            llrm_codegen::hir::facts::Subject::Instruction { function: owner, id } if owner == function && !instructions.contains(&(id as u32))
        ));

        let mut defined = self.parameters.iter().copied().collect::<BTreeSet<_>>();
        defined.extend(
            self.blocks
                .iter()
                .flat_map(|block| block.instructions.iter())
                .flat_map(|instruction| instruction.results.iter().copied()),
        );
        self.values.retain(|value| defined.contains(&value.id));
    }
}

fn required(
    value: TypedOperand,
    span: Span,
) -> Result<hir::Operand, Diagnostic> {
    value.operand.ok_or_else(|| Diagnostic::new(span, "void expression has no value"))
}

fn jump(target: u32) -> hir::Terminator {
    hir::Terminator { kind: "jump", operands: Vec::new(), targets: vec![target] }
}

fn scaled_decimal(
    spelling: &str,
    fraction: u8,
    span: Span,
) -> Result<i128, Diagnostic> {
    let (mantissa, exponent) =
        spelling.find(['e', 'E']).map(|at| (&spelling[..at], &spelling[at + 1..])).unwrap_or((spelling, "0"));
    let exponent =
        exponent.parse::<i32>().map_err(|_| Diagnostic::new(span, "invalid fixed-point literal exponent"))?;
    let (whole, fractional) =
        mantissa.split_once('.').map_or((mantissa, ""), |(whole, fractional)| (whole, fractional));
    let digits = format!("{whole}{fractional}");
    let significand = digits.parse::<i128>().map_err(|_| Diagnostic::new(span, "fixed-point literal is too large"))?;
    let fractional_digits =
        i32::try_from(fractional.len()).map_err(|_| Diagnostic::new(span, "fixed-point literal is too long"))?;
    let decimal_power = exponent
        .checked_sub(fractional_digits)
        .ok_or_else(|| Diagnostic::new(span, "fixed-point literal exponent is too large"))?;
    let binary_scale = 1_i128
        .checked_shl(u32::from(fraction))
        .ok_or_else(|| Diagnostic::new(span, "fixed-point fraction is too large"))?;
    let mut numerator = significand
        .checked_mul(binary_scale)
        .ok_or_else(|| Diagnostic::new(span, "fixed-point literal is too large"))?;
    let denominator = if decimal_power >= 0 {
        let decimal_scale = checked_power_of_ten(decimal_power as u32, span)?;
        numerator = numerator
            .checked_mul(decimal_scale)
            .ok_or_else(|| Diagnostic::new(span, "fixed-point literal is too large"))?;
        1
    } else {
        checked_power_of_ten(decimal_power.unsigned_abs(), span)?
    };
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    Ok(if remainder != 0 && remainder >= denominator / 2 { quotient + 1 } else { quotient })
}

fn checked_power_of_ten(
    power: u32,
    span: Span,
) -> Result<i128, Diagnostic> {
    (0..power).try_fold(1_i128, |value, _| {
        value.checked_mul(10).ok_or_else(|| Diagnostic::new(span, "fixed-point literal exponent is too large"))
    })
}

fn fixed_storage_value(
    value: i128,
    type_name: TypeName,
    span: Span,
) -> Result<i64, Diagnostic> {
    let TypeName::Fixed { storage, .. } = type_name else { unreachable!("fixed storage check requires a fixed type") };
    let value = match storage {
        FixedStorage::I16 => i16::try_from(value).map(i64::from),
        FixedStorage::I32 => i32::try_from(value).map(i64::from),
    }
    .map_err(|_| Diagnostic::new(span, format!("literal does not fit {}", type_name_text(type_name))))?;
    Ok(value)
}

pub(crate) fn is_integer(type_name: TypeName) -> bool {
    matches!(
        type_name.plain(),
        TypeName::I8 | TypeName::U8 | TypeName::I16 | TypeName::U16 | TypeName::I32 | TypeName::U32
    )
}

pub(crate) fn is_signed(type_name: TypeName) -> bool {
    matches!(
        type_name.plain(),
        TypeName::I8 | TypeName::I16 | TypeName::I32 | TypeName::I64 | TypeName::Fixed { .. }
    )
}

fn is_unsigned(type_name: TypeName) -> bool {
    matches!(
        type_name.plain(),
        TypeName::Char | TypeName::U8 | TypeName::U16 | TypeName::U32
    )
}

pub(crate) fn is_float(type_name: TypeName) -> bool {
    matches!(type_name, TypeName::F32 | TypeName::F64)
}

fn is_numeric(type_name: TypeName) -> bool {
    is_integer(type_name) || is_float(type_name) || is_fixed(type_name)
}

fn is_ordered(type_name: TypeName) -> bool {
    is_numeric(type_name) || type_name == TypeName::Char
}

/// A repeat literal's counts, which are compile-time integers.
/// The scope a function's parameters and its body's top level share; the
/// one before holds the module variables.
const BODY: usize = 1;

fn repeat_counts(counts: &[Expr]) -> Result<Vec<u32>, Diagnostic> {
    counts
        .iter()
        .map(|count| match super::consts::integer(count) {
            Some(value) => {
                u32::try_from(value).map_err(|_| Diagnostic::new(count.span(), "a repeat count must be non-negative"))
            }
            None => Err(Diagnostic::new(count.span(), "a repeat count must be a compile-time integer")),
        })
        .collect()
}

/// A nested array literal's elements with their indices, checked against
/// `dims`.
fn literal_elements<'e>(
    literal: &'e Expr,
    dims: &[u32],
    span: Span,
) -> Result<Vec<(Vec<u32>, &'e Expr)>, Diagnostic> {
    let Some((&length, inner)) = dims.split_first() else {
        return Ok(vec![(Vec::new(), literal)]);
    };
    let Expr::Array(items, at) = literal else {
        return Err(Diagnostic::new(literal.span(), format!("expected a nested array literal of {length} elements")));
    };
    if items.len() != length as usize {
        return Err(Diagnostic::new(
            if inner.len() + 1 == dims.len() { span } else { *at },
            format!("array expects {length} elements, got {}", items.len()),
        ));
    }
    let mut out = Vec::new();
    for (index, item) in items.iter().enumerate() {
        for (mut at, element) in literal_elements(item, inner, span)? {
            at.insert(0, index as u32);
            out.push((at, element));
        }
    }
    Ok(out)
}

/// `[v, v, ...]` of one scalar literal as the `[v; dims]` it means, so it fills
/// rather than storing each element.
fn repeated_literal(
    literal: &Expr,
    dims: &[u32],
) -> Option<Expr> {
    let items = literal_elements(literal, dims, literal.span()).ok()?;
    let (_, first) = items.first()?;
    let key = scalar_literal(first)?;
    if items.len() < 2 || items.iter().any(|(_, item)| scalar_literal(item) != Some(key.clone())) {
        return None;
    }
    let span = literal.span();
    Some(Expr::Repeat {
        value: Box::new((*first).clone()),
        counts: dims.iter().map(|count| Expr::Integer(i64::from(*count), span)).collect(),
        span,
    })
}

/// A number, character or boolean literal's value, whatever its spelling's
/// position.
fn scalar_literal(expression: &Expr) -> Option<String> {
    match expression {
        Expr::Integer(value, _) => Some(format!("i{value}")),
        Expr::Float(text, _) => Some(format!("f{text}")),
        Expr::Character(value, _) => Some(format!("c{value}")),
        Expr::Boolean(value, _) => Some(format!("b{value}")),
        Expr::Unary { op: UnaryOp::Negative, operand, .. } => {
            scalar_literal(operand).filter(|inner| !inner.starts_with(['c', 'b'])).map(|inner| format!("-{inner}"))
        }
        _ => None,
    }
}

/// An expression whose type comes from its context.
fn is_literal(expression: &Expr) -> bool {
    is_integer_literal(expression)
        || is_float_literal(expression)
        || matches!(
            expression,
            Expr::Character(..) | Expr::Boolean(..) | Expr::String(..) | Expr::Zero(..)
        )
}

/// A literal, or a constant's typed one.
fn is_constant(expression: &Expr) -> bool {
    match expression {
        Expr::Conversion { value, .. } => is_literal(value),
        _ => is_literal(expression),
    }
}

fn storage_type(storage: FixedStorage) -> TypeName {
    match storage {
        FixedStorage::I16 => TypeName::I16,
        FixedStorage::I32 => TypeName::I32,
    }
}

fn is_integer_literal(expression: &Expr) -> bool {
    match expression {
        Expr::Integer(..) => true,
        Expr::Unary { op: UnaryOp::Negative, operand, .. } => matches!(operand.as_ref(), Expr::Integer(..)),
        _ => false,
    }
}

fn is_float_literal(expression: &Expr) -> bool {
    match expression {
        Expr::Float(..) => true,
        Expr::Unary { op: UnaryOp::Negative, operand, .. } => matches!(operand.as_ref(), Expr::Float(..)),
        _ => false,
    }
}

/// `value`'s low bits as `target` reads them.
fn wrapped(
    value: i64,
    target: TypeName,
) -> i64 {
    let bits = 8 * scalar_width(target);
    let low = value & ((1_i64 << bits) - 1);
    if is_signed(target) && low >> (bits - 1) != 0 { low - (1_i64 << bits) } else { low }
}

fn is_comparison(operation: BinaryOp) -> bool {
    matches!(
        operation,
        BinaryOp::Equal
            | BinaryOp::NotEqual
            | BinaryOp::Less
            | BinaryOp::LessEqual
            | BinaryOp::Greater
            | BinaryOp::GreaterEqual
    )
}

fn is_shift(operation: BinaryOp) -> bool {
    matches!(operation, BinaryOp::ShiftLeft | BinaryOp::ShiftRight)
}

fn is_bitwise(operation: BinaryOp) -> bool {
    is_shift(operation) || matches!(
        operation,
        BinaryOp::BitAnd | BinaryOp::BitOr | BinaryOp::BitXor
    )
}

/// What the left operand of a numeric binary operator may be.
fn operand_rule(
    operation: BinaryOp,
    type_name: TypeName,
    span: Span,
) -> Result<(), Diagnostic> {
    if is_comparison(operation) {
        let equality = matches!(operation, BinaryOp::Equal | BinaryOp::NotEqual);
        if (!equality && !is_ordered(type_name)) || type_name == TypeName::Void {
            return Err(Diagnostic::new(
                span,
                if equality {
                    "equality requires scalar operands"
                } else {
                    "ordering requires numeric or char operands"
                },
            ));
        }
    } else if is_bitwise(operation) {
        if !is_integer(type_name) {
            return Err(Diagnostic::new(span, "bitwise operators require integer operands"));
        }
    } else if !is_numeric(type_name) {
        return Err(Diagnostic::new(span, "arithmetic requires numeric operands"));
    }
    Ok(())
}

fn is_fixed(type_name: TypeName) -> bool {
    matches!(type_name, TypeName::Fixed { .. })
}

/// The integer type a primitive HIR type id names.
fn type_name_of(id: u32) -> TypeName {
    match id {
        I8 => TypeName::I8,
        U8 => TypeName::U8,
        I16 => TypeName::I16,
        U16 => TypeName::U16,
        I32 => TypeName::I32,
        U32 => TypeName::U32,
        I64 => TypeName::I64,
        _ => unreachable!("an index is a primitive integer"),
    }
}

fn type_id(type_name: TypeName) -> u32 {
    match type_name.plain() {
        TypeName::Word { .. } => unreachable!("plain() is never a word"),
        TypeName::Void => VOID,
        TypeName::Bool => BOOL,
        TypeName::Char => CHAR,
        TypeName::I8 => I8,
        TypeName::U8 => U8,
        TypeName::I16 => I16,
        TypeName::U16 => U16,
        TypeName::I32 => I32,
        TypeName::U32 => U32,
        TypeName::F32 => F32,
        TypeName::F64 => F64,
        TypeName::String => STRING,
        TypeName::Addr => ADDR,
        TypeName::I64 => I64,
        TypeName::Fixed { declaration, .. } => FIXED_START + u32::from(declaration),
        TypeName::Enum { type_id, .. }
        | TypeName::Vector { type_id }
        | TypeName::Dictionary { type_id }
        | TypeName::Function { type_id }
        | TypeName::Bits { type_id, .. }
        | TypeName::Pointer { type_id, .. } => type_id,
    }
}

/// What `type_name` takes, a pointer of the target being `sizes` wide.
pub(crate) fn width(
    sizes: crate::Sizes,
    type_name: TypeName,
) -> u32 {
    match type_name {
        TypeName::String | TypeName::Vector { .. } | TypeName::Dictionary { .. } | TypeName::Function { .. } => {
            sizes.near
        }
        TypeName::Addr => sizes.far,
        other => scalar_width(other),
    }
}

/// The width of a type that is no pointer: an integer, a float, a fixed-point,
/// an enum, a bits struct.
pub(crate) fn scalar_width(type_name: TypeName) -> u32 {
    match type_name.plain() {
        TypeName::Word { .. } => unreachable!("plain() is never a word"),
        TypeName::Void => 0,
        TypeName::Bool | TypeName::Char | TypeName::I8 | TypeName::U8 => 1,
        TypeName::I16 | TypeName::U16 => 2,
        TypeName::I32 | TypeName::U32 | TypeName::F32 => 4,
        TypeName::F64 => 8,
        TypeName::String
        | TypeName::Vector { .. }
        | TypeName::Dictionary { .. }
        | TypeName::Function { .. }
        | TypeName::Addr => unreachable!("a pointer's width is the target's"),
        TypeName::I64 => 8,
        TypeName::Fixed { storage, .. } => match storage {
            FixedStorage::I16 => 2,
            FixedStorage::I32 => 4,
        },
        TypeName::Enum { width, .. } | TypeName::Bits { width, .. } | TypeName::Pointer { width, .. } => {
            u32::from(width)
        }
    }
}

fn type_name_text(type_name: TypeName) -> String {
    match type_name {
        TypeName::Word { signed, .. } => if signed { "isize" } else { "usize" }.into(),
        TypeName::Void => "void".into(),
        TypeName::Bool => "bool".into(),
        TypeName::Char => "char".into(),
        TypeName::I8 => "i8".into(),
        TypeName::U8 => "u8".into(),
        TypeName::I16 => "i16".into(),
        TypeName::U16 => "u16".into(),
        TypeName::I32 => "i32".into(),
        TypeName::U32 => "u32".into(),
        TypeName::F32 => "f32".into(),
        TypeName::F64 => "f64".into(),
        TypeName::String => "string".into(),
        TypeName::Addr => "addr".into(),
        TypeName::I64 => "$i64".into(),
        TypeName::Fixed { storage, fraction, .. } => format!(
            "fixed {}, fraction={fraction}",
            match storage {
                FixedStorage::I16 => "i16",
                FixedStorage::I32 => "i32",
            }
        ),
        TypeName::Enum { .. } => "enum".into(),
        TypeName::Vector { .. } => "vec".into(),
        TypeName::Dictionary { .. } => "dict".into(),
        TypeName::Function { .. } => "function".into(),
        TypeName::Bits { .. } => "bits struct".into(),
        TypeName::Pointer { far: true, .. } => "*far pointer".into(),
        TypeName::Pointer { .. } => "*near pointer".into(),
    }
}

fn type_mismatch(
    span: Span,
    expected: TypeName,
    found: TypeName,
) -> Diagnostic {
    if matches!(expected, TypeName::Fixed { .. }) && matches!(found, TypeName::Fixed { .. }) && expected != found {
        return Diagnostic::new(span, "distinct fixed-point types do not match");
    }
    Diagnostic::new(span, format!("expected {}, found {}", type_name_text(expected), type_name_text(found)))
}

#[cfg(test)]
mod tests;
