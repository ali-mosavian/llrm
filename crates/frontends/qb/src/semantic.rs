//! Name/type/storage resolution and direct common-HIR construction.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

mod absolute;
mod allocation;
mod assignment;
mod bounds;
mod cfg;
mod debug;
mod exclusive;
mod format_spec;
mod invariance;
mod merging;
mod near;
mod placement;
pub use placement::Room;
mod shapes;
mod tags;

use tags::{Passing, Shape, Slot, Tag};

use crate::dialect::Dialect;
use crate::front::quickr::{EACH, ON_SELECTOR, STEP_MARK, TUPLE};
use crate::intrinsics::{self, Lowering, ResultClass};
use crate::syntax::{
    Binary, CaseItem, Declaration, ExitTarget, Expr, FileAccess, FileLock, FileMode, Haystack, Literal, Module,
    Parameter, PrintKind, PrintSeparator, Procedure, ProcedureKind, ResumeTarget, Span, Statement, TypeName, Unary,
};

const VOID: u32 = 0;
const INTEGER: u32 = 1;
const LONG: u32 = 2;
const SINGLE: u32 = 3;
const DOUBLE: u32 = 4;
const BOOLEAN: u32 = 5;
const STRING: u32 = 6;
const ANY: u32 = 7;
const BYTE: u32 = 8;
// QuickrBASIC's sized integers. Its signed `BYTE` is SIGNED_BYTE; the
// PEEK/POKE cell BYTE doubles as its UNSIGNED BYTE.
const SIGNED_BYTE: u32 = 9;
const UNSIGNED_INTEGER: u32 = 10;
const UNSIGNED_LONG: u32 = 11;
// PDS and VBDOS's CURRENCY: a 64-bit integer scaled by 10000.
const CURRENCY: u32 = 12;
// The x87's 80-bit format, in which BC scales a float into CURRENCY.
const EXTENDED: u32 = 13;
// BASCOM's declarative scanner reserves eight dimension records for an
// array whose rank is not present in its declaration.  This is an ABI storage
// rule, distinct from the language's 60-index parser ceiling.
const UNSPECIFIED_ARRAY_RANK: usize = 8;
const READ_DATA_OBJECT: &str = "$qb$readData";
const STATEMENT_TABLE_OBJECT: &str = "$qb$statementTable";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SemanticError {
    pub message: String,
}

#[derive(Clone)]
struct Type {
    id: u32,
    name: String,
    kind: &'static str,
    width: usize,
    signed: Option<bool>,
    evaluation: &'static str,
    element: Option<u32>,
    bounds: Vec<(i64, i64)>,
    address: &'static str,
}

#[derive(Clone)]
struct Variable {
    /// A BYREF pointee or a variable declared VOLATILE: another agent may write
    /// it.
    volatile: bool,
    place: u32,
    type_id: u32,
    element: Option<u32>,
    bounds: Vec<(i64, i64)>,
    /// An array's dimension count, where its declaration states it: QB
    /// fixes it at compile time.
    rank: Option<usize>,
    indirect: Option<u32>,
    descriptor: Option<u32>,
    descriptor_place: Option<u32>,
    descriptor_data: &'static str,
}

/// A value kept for a block the statement jumps to (`carried`, `reloaded`).
enum Carried {
    Constant(Operand),
    Cell(u32),
}

#[derive(Clone)]
enum Operand {
    Value(u32),
    Constant(u32, Number),
    Place(u32),
    Element(u32, Vec<Operand>),
    Projection {
        place: u32,
        indices: Vec<Operand>,
        offset: usize,
        type_id: u32,
    },
    Indirect {
        base: u32,
        offset: usize,
        type_id: u32,
        // A BYREF pointee: an interrupt handler may write it while a loop
        // waits on it (VBDOS IN_KEYSTROKE).
        volatile: bool,
        // An array element: QB promises it stays inside its array.
        inbounds: bool,
    },
}

enum ProjectionBase {
    Place(u32, Vec<Operand>),
    // Base, volatile, inbounds.
    Indirect(u32, bool, bool),
}

#[derive(Clone)]
enum Number {
    Integer(i64),
    Real(String),
}

struct Instruction {
    id: u32,
    op: &'static str,
    results: Vec<u32>,
    operands: Vec<Operand>,
    callee: Option<String>,
    tag: Option<Tag>,
    /// The signed result fits its width: FOR raises Overflow, never wraps.
    nowrap: bool,
    /// The expanded source line of the statement it belongs to; 0 for none.
    line: usize,
}

struct CallAbi {
    instruction: u32,
    order: Vec<usize>,
    caller_cleanup: bool,
    callee: Option<u32>,
    /// Operands the callee writes a prefix of before reading any, reading
    /// none and keeping no copy: operand, bytes.
    fills: Vec<(usize, usize)>,
}

#[derive(Clone, Eq, PartialEq)]
struct Signature {
    symbol: u32,
    parameters: Vec<(u32, bool, bool, bool)>,
    result: Option<u32>,
    callee: String,
    cdecl: bool,
}

/// The name BC links a procedure by, where it is not BASIC's own
/// uppercase: an ALIAS as written, and a CDECL name as C spells it,
/// lowercase with an underscore and no type suffix.
fn link_name(procedure: &Procedure) -> Option<String> {
    match (&procedure.alias, procedure.cdecl) {
        (Some(alias), _) => Some(alias.clone()),
        (None, true) => {
            Some(format!("_{}", procedure.name.trim_end_matches(['%', '&', '!', '#', '$', '@']).to_ascii_lowercase()))
        }
        (None, false) => None,
    }
}

fn signatures_compatible(
    left: &Signature,
    right: &Signature,
) -> bool {
    left.result == right.result
        // `f%` and a DEFINT `f` are one FUNCTION; the result type decides.
        && canonical(&left.callee) == canonical(&right.callee)
        && left.cdecl == right.cdecl
        && left.parameters.len() == right.parameters.len()
        && left
            .parameters
            .iter()
            .zip(&right.parameters)
            .all(|(left, right)| {
                left.1 == right.1
                    && left.2 == right.2
                    && left.3 == right.3
                    && (left.0 == right.0 || left.0 == ANY || right.0 == ANY)
            })
}

struct Callable {
    id: u32,
    name: String,
    result_type: Option<u32>,
    parameters: Vec<(u32, bool, bool, bool)>,
    defined: bool,
    /// The name it links by, where BC does not derive it from `name`.
    symbol: Option<String>,
}

#[derive(Clone)]
struct Field {
    type_id: u32,
    offset: usize,
}

#[derive(Clone)]
struct Udt {
    type_id: u32,
    fields: BTreeMap<String, Field>,
}

struct Terminator {
    kind: &'static str,
    operands: Vec<Operand>,
    targets: Vec<u32>,
}

struct Block {
    id: u32,
    instructions: Vec<Instruction>,
    terminator: Option<Terminator>,
    // Expected never to run, such as a path that only raises an error.
    cold: bool,
}

#[derive(Clone)]
struct Place {
    /// Declared VOLATILE: every access is ordered.
    volatile: bool,
    id: u32,
    name: String,
    type_id: u32,
    offset: isize,
    extent: usize,
    storage: &'static str,
    symbol: u32,
}

struct DataRelocation {
    at: usize,
    target: u32,
    addend: isize,
    address: &'static str,
}

struct DataObject {
    id: u32,
    name: String,
    bytes: Vec<u8>,
    /// What its offset is a multiple of: a word array's is 2, what BASIC's
    /// word-aligned data segments can promise.
    align: u32,
    readonly: bool,
    relocations: Vec<DataRelocation>,
    linkage: &'static str,
    address: &'static str,
    /// Declared by a COMMON statement: BC's COMMON segment, which a CHAINed
    /// program reads.
    common: bool,
}

struct Function {
    id: u32,
    name: String,
    result_type: u32,
    values: Vec<(u32, u32)>,
    places: Vec<Place>,
    blocks: Vec<Block>,
    parameters: Vec<u32>,
    caller_cleanup: bool,
    parameter_bytes: usize,
    calls: Vec<CallAbi>,
    error_handler: Option<u32>,
    error_handler_local: bool,
    external_entries: Vec<u32>,
    linkage: &'static str,
    // Each pointer parameter's dereferenceable bytes.
    promises: Vec<(u32, usize)>,
    // Each element pointer whose offset is its array's first byte plus a
    // non-negative in-object offset: the pointer's origin value.
    origins: BTreeMap<u32, u32>,
    // Each element pointer into a far array: the place of the descriptor
    // owning the allocation it stays inside.
    allocations: BTreeMap<u32, u32>,
    // Each element pointer of any array, whichever descriptor it came from.
    elements: BTreeSet<u32>,
    // Each descriptor-word load nothing rewrites: `!invariant.load`.
    invariant: BTreeSet<u32>,
    // Reference parameters (by index) nothing else reaches: `noalias`.
    no_alias: BTreeSet<usize>,
    // Back-edge blocks of loops that reach no far
    // allocation: `NoFarAllocation`.
    quiet_loops: BTreeSet<u32>,
    // Each POKE's far pointer whose DEF SEG is a literal on every path in:
    // the place of the segment cell, which names the memory it addresses.
    absolute: BTreeMap<u32, u32>,
    // The POKE pointers among them whose segment is a literal: memory no
    // variable of the program lives in (`Region::Absolute`).
    unowned: BTreeSet<u32>,
}

struct Compiler {
    dialect: Dialect,
    runtime: String,
    options: Options,
    module_name: String,
    types: Vec<Type>,
    variables: BTreeMap<String, Variable>,
    /// The scalars looked up so far, in source order: a DIM of one of them runs
    /// where it stands.
    seen: BTreeSet<String>,
    constants: BTreeMap<String, (u32, Number)>,
    /// CONST names of string literals, which BC substitutes where they are
    /// used.
    string_constants: BTreeMap<String, String>,
    signatures: BTreeMap<String, Signature>,
    callables: Vec<Callable>,
    udts: BTreeMap<String, Udt>,
    pointer_types: BTreeMap<(u32, &'static str), u32>,
    functions: Vec<Function>,
    // Each static array's descriptor place and its records' bounds: fixed,
    // since REDIM refuses a static array.
    static_shapes: BTreeMap<u32, Vec<(Operand, Operand)>>,
    data: Vec<DataObject>,
    // A variable's or array's element type, by its data object: the HIR types
    // the object as an array of it (`DataObject::element`).
    data_elements: BTreeMap<u32, u32>,
    values: Vec<(u32, u32)>,
    places: Vec<Place>,
    blocks: Vec<Block>,
    calls: Vec<CallAbi>,
    current_block: usize,
    descriptor_bases: BTreeMap<(u32, u32, &'static str), u32>,
    descriptor_fields: BTreeMap<(u32, usize, u32), u32>,
    holdings: bounds::Holdings,
    labels: BTreeMap<String, u32>,
    data_labels: BTreeMap<String, usize>,
    next_read_data_row: usize,
    exits: Vec<(ExitTarget, u32)>,
    /// The innermost loop last, as its BREAK and CONTINUE targets. A FOR's
    /// CONTINUE target is made when first needed, so a loop without one
    /// steps its counter at the end of the body as before.
    loops: Vec<(u32, Option<u32>)>,
    /// Variables a `FOR x AS t IN` declared in this scope, which a later
    /// one may declare again with the same type.
    each_declared: BTreeSet<String>,
    /// Each FUNCTION `AS (…)` or `AS record`, now a SUB, by name: its
    /// result type.
    detached_results: BTreeMap<String, TypeName>,
    return_block: Option<u32>,
    result_place: Option<(u32, u32)>,
    /// The FUNCTION being compiled, without its suffix.
    result_name: Option<String>,
    error_handler: Option<u32>,
    error_handler_local: bool,
    /// The body being compiled has ON ERROR GOTO somewhere: each of its
    /// statements, before that one too, is one RESUME may reach and an
    /// error is located at.
    handles_errors: bool,
    error_handlers: BTreeSet<u32>,
    /// The module body has ON ERROR GOTO, whose handler takes an error any
    /// procedure raises, on that procedure's frame, and RESUMEs there.
    module_handled: bool,
    next_type: u32,
    /// The COMMON items that repeat a DIM: declared once.
    common_repeats: BTreeSet<(usize, usize)>,
    /// The arrays COMMON declared without bounds, which a later DIM dimensions.
    common_arrays: BTreeSet<String>,
    /// Set while a COMMON statement's variables are declared.
    declaring_common: bool,
    next_value: u32,
    next_place: u32,
    next_instruction: u32,
    next_block: u32,
    data_offset: usize,
    implicit_storage: &'static str,
    /// The array names the current procedure REDIMs or ERASEs.
    resized: BTreeSet<String>,
    /// The element pointers of arrays BC keeps in the far heap that are near
    /// here: an element passed by reference is still copied in and out.
    /// The procedure being compiled, as `array_key` spells it.
    procedure_key: String,
    // Every element access and array handed on, for `placement`.
    usage: placement::Usage,
    /// The next array declared lives in the frame.
    frame_next: bool,
    /// Each frame array's descriptor place, and the place of its elements.
    frame_arrays: BTreeMap<u32, u32>,
    /// Some procedure REDIMs or ERASEs an array parameter, which may be any
    /// caller's array.
    resized_formals: bool,
    /// How deep in the procedure body `declarations_in` is.
    declaring_depth: usize,
    next_data: u32,
    next_module_data: u32,
    /// CLEAR on a flat target: the data object listing every module variable
    /// (`clear_row`), once a CLEAR is seen.
    clear_table: Option<u32>,
    /// CLEAR in a procedure: the object whose header says it is not the main
    /// module.
    clear_procedure: Option<u32>,
    def_segment_symbol: Option<u32>,
    def_segment_base_symbol: Option<u32>,
    far_string_segment_symbol: Option<u32>,
    floating_literals: BTreeMap<(u32, Vec<u8>), u32>,
    /// The loaded values that are floating literals, which CURRENCY folds.
    literal_values: BTreeMap<u32, (u32, Number)>,
    // The table each DEFtype leaves, by source position. BC reads the file
    // once: a DEFtype governs every name from it to the next one, across
    // SUB and FUNCTION boundaries, and `c` either side of `DEFINT C` is two
    // variables, C! and C%.
    default_changes: Vec<((usize, usize), [u32; 26])>,
    position: (usize, usize),
    // Every module-level variable, and the keys of those with the SHARED
    // attribute.
    module_variables: BTreeMap<String, Variable>,
    shared_keys: BTreeSet<String>,
    // A dynamic array is declared up front but allocated where its DIM runs.
    pending_allocations: BTreeMap<((usize, usize), String), (Declaration, u32, u32, u32)>,
    option_base: i64,
    statement_entries: Vec<(u32, u32, u16)>,
    data_entries: Vec<u32>,
    pending_numeric_line: Option<u16>,
    current_source_line: usize,
    /// The source lines, and whether to describe it to a debugger.
    source: Option<DebugSource>,
    /// Each resumable statement's expanded line, and its BASIC line number.
    numbered_lines: BTreeMap<usize, u16>,
    debug: llrm_hir::debug::Builder,
    /// Each TYPE's debug type, by its type.
    debug_structures: BTreeMap<u32, i64>,
    /// The source line of each load in the function being built.
    load_lines: BTreeMap<u32, usize>,
    warnings: Vec<String>,
}

pub fn compile(
    module: &Module,
    module_name: &str,
    dialect: Dialect,
    runtime: &str,
) -> Result<String, SemanticError> {
    compile_with_array_order(module, module_name, dialect, runtime, false)
}

pub fn compile_with_array_order(
    module: &Module,
    module_name: &str,
    dialect: Dialect,
    runtime: &str,
    row_major: bool,
) -> Result<String, SemanticError> {
    compile_with_options(module, module_name, dialect, runtime, &Options { row_major, ..Options::default() })
}

/// Where an array descriptor keeps what, byte by byte: QB's AD (inc/array.inc)
/// where a near pointer is two bytes, llrm's flat one, with whole pointers and
/// no selector, where it is a dword.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct AdLayout {
    /// The data pointer, or the data's offset.
    pub data: usize,
    /// The data's selector, where the target has them.
    pub selector: Option<usize>,
    /// The rank byte.
    pub rank: usize,
    /// The features byte.
    pub features: usize,
    /// The element's size, a word.
    pub element: usize,
    /// The data address already less every lower bound's elements.
    pub origin: usize,
    /// The first dimension record: a word of count and a word of lower bound
    /// each.
    pub header: usize,
    /// The bytes of a word: of the element's size, and of each count and lower
    /// bound. 2 in real mode, a pointer's where there is one space.
    pub word: usize,
}

impl AdLayout {
    pub(super) fn of(options: &Options) -> Self {
        if options.one_space() {
            // A C struct of whole words: the pointer, the size in bytes, the
            // rank and features bytes, then the element size, the
            // origin and the dimension records, each a word.
            let word = options.near();
            Self {
                data: 0,
                selector: None,
                rank: 2 * word,
                features: 2 * word + 1,
                element: 3 * word,
                origin: 4 * word,
                header: 5 * word,
                word,
            }
        } else {
            Self { data: 0, selector: Some(2), rank: 8, features: 9, element: 12, origin: 10, header: 14, word: 2 }
        }
    }

    /// The bytes of a dimension record: its count and its lower bound.
    pub(super) fn record(&self) -> usize {
        2 * self.word
    }

    /// Where dimension record `record` keeps its element count, and its lower
    /// bound.
    pub(super) fn count(
        &self,
        record: usize,
    ) -> usize {
        self.header + self.record() * record
    }

    pub(super) fn lower(
        &self,
        record: usize,
    ) -> usize {
        self.count(record) + self.word
    }

    /// The bytes of a descriptor of `rank` dimensions.
    pub(super) fn bytes(
        &self,
        rank: usize,
    ) -> usize {
        self.header + self.record() * rank
    }
}

/// How BC was told to compile the module.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// /R.
    pub row_major: bool,
    /// /Ah.
    pub huge_arrays: bool,
    /// gcc's -fexcess-precision=standard: a value stored to a SINGLE or DOUBLE
    /// variable is rounded to that type (BC stores through memory); off,
    /// x87 may keep a variable wider in a register and a sum can differ from
    /// BC's in the last digits.
    pub float_store: bool,
    /// /D: every subscript checked against its dimension.
    pub checked_arrays: bool,
    /// /D's division check: integer division raises its error 11 in code,
    /// not by the processor's divide trap, whose statement the rich route
    /// cannot name.
    pub checked_division: bool,
    /// /D's overflow check: INTEGER + - * and negation, LONG + - and
    /// negation, and LONG to INTEGER raise error 6.
    pub checked_overflow: bool,
    /// See `Frontend::idiv_overflow_traps`.
    pub idiv_overflow_traps: bool,
    /// /MBF.
    pub mbf: bool,
    /// /FPa.
    pub alternate_math: bool,
    /// Nothing outside the module calls its procedures: they get internal
    /// linkage, and no PUBDEF, so such a call fails to link.
    pub whole_program: bool,
    /// Procedures `whole_program` keeps public: the program's entry points
    /// for whatever links with it (`--export`).
    pub exports: Vec<String>,
    /// Lay out dynamic arrays read together in one allocation.
    pub array_merging: bool,
    /// The most bytes of a procedure's constant-bound array the frame holds,
    /// where the runtime would allocate it (0: none).
    pub frame_array_bytes: usize,
    /// Upper-case names of arrays that stay the runtime's.
    pub keep_far: BTreeSet<String>,
    /// What the target holds, for `placement`: none leaves the model off.
    pub room: placement::Room,
    /// Every array is in DGROUP, so a formal reaches its elements near: set by
    /// the compile itself, where `all_near` holds.
    pub near_arrays: bool,
    /// The procedures (`array_key`) that keep their arrays in the runtime's
    /// heap: set by the compile itself.
    pub frame_deny: BTreeSet<String>,
    pub run_time_module: bool,
    /// Every procedure uses the runtime's frame entry and exit.
    pub runtime_frames: bool,
    /// Errors in code without a landing pad, as a module handler's, report
    /// their BASIC line: a statement-table row, 4 bytes, per line.
    pub error_lines: bool,
    /// The most bytes the target's data segment holds, which the near-data and
    /// frame budgets are: none where there are no segments, and no budget.
    pub segment_bytes: Option<usize>,
    /// The bytes of the target's near and of its far pointer, from its
    /// description; 0 for either is the 16-bit target's (2 and 4). A far
    /// one as wide as the near one is the same space: a flat target.
    pub near_bytes: usize,
    pub far_bytes: usize,
    /// The target has no extended float to run the x87 sequence on: `x ^ y`
    /// that squaring does not reach is a call to the runtime's `pow`
    /// (`B$LPOW`), and a float scaled to CURRENCY a call to `B$LFPC`.
    pub without_extended_float: bool,
    /// `-g` writes BC's own CodeView layout (what its /Zi writes) instead of
    /// standard CodeView 4, which debuggers other than BASIC's read.
    pub bc_codeview: bool,
    /// The module zeroes its own `_BSS`, as the runtime it links does not (the
    /// Microsoft ones').
    pub zero_bss: bool,
}

impl Options {
    /// The bytes of a near pointer.
    pub fn near(&self) -> usize {
        if self.near_bytes == 0 { 2 } else { self.near_bytes }
    }

    /// The bytes of a far pointer.
    pub fn far(&self) -> usize {
        if self.far_bytes == 0 { 4 } else { self.far_bytes }
    }

    /// Whether the procedure `name` is public: BASIC names are case-blind and a
    /// type suffix is no part of one.
    pub fn is_public(
        &self,
        name: &str,
    ) -> bool {
        !self.whole_program || self.exports.iter().any(|one| canonical(one).eq_ignore_ascii_case(canonical(name)))
    }

    /// Whether far pointers are near ones: the target has one address space.
    pub fn one_space(&self) -> bool {
        self.far() == self.near()
    }
}

#[allow(clippy::too_many_arguments)]
pub fn compile_with_options(
    module: &Module,
    module_name: &str,
    dialect: Dialect,
    runtime: &str,
    options: &Options,
) -> Result<String, SemanticError> {
    compile_with_warnings(module, module_name, dialect, runtime, options).map(|(hir, _)| hir)
}

/// [`compile_with_options`], plus the warnings the program earns.
pub fn compile_with_warnings(
    module: &Module,
    module_name: &str,
    dialect: Dialect,
    runtime: &str,
    options: &Options,
) -> Result<(String, Vec<String>), SemanticError> {
    compile_debugged(module, module_name, dialect, runtime, options, None)
}

/// The source `-g` describes: each expanded line's text, and its line in
/// the main file.
#[derive(Clone)]
pub struct DebugSource {
    /// Each expanded line's text, for names' spelling; empty unless `debug`.
    pub text: Vec<String>,
    /// Each expanded line's main-file line.
    pub lines: Vec<usize>,
    /// `-g`: debug information too, beyond the lines an error handler's
    /// statement table needs.
    pub debug: bool,
}

/// [`compile_with_warnings`], with debug information of `source`.
pub fn compile_debugged(
    module: &Module,
    module_name: &str,
    dialect: Dialect,
    runtime: &str,
    options: &Options,
    source: Option<DebugSource>,
) -> Result<(String, Vec<String>), SemanticError> {
    let mut compiler = built_from(module, module_name, dialect, runtime, options, source.clone())?;
    if options.frame_array_bytes > 0 {
        let mut options = options.clone();
        let denied = near::denied(&compiler);
        let far = placement::kept_far(&compiler);
        if !denied.is_empty() || !far.is_empty() {
            options.frame_deny = denied;
            options.keep_far.extend(far);
            compiler = built_from(module, module_name, dialect, runtime, &options, source.clone())?;
        }
        if near::all_near(&compiler) {
            options.near_arrays = true;
            compiler = built_from(module, module_name, dialect, runtime, &options, source)?;
        }
    }
    // /Ah and /D address every element through the descriptor at run time.
    if options.array_merging && !options.huge_arrays && !options.checked_arrays {
        merging::applied(&mut compiler);
    }
    shapes::applied(&mut compiler);
    invariance::applied(&mut compiler);
    exclusive::applied(&mut compiler);
    allocation::applied(&mut compiler);
    absolute::applied(&mut compiler);
    absolute::varseg(&mut compiler);
    Ok((compiler.json(), std::mem::take(&mut compiler.warnings)))
}

/// Every procedure of `module` as HIR, before emission.
#[cfg(test)]
fn built(
    module: &Module,
    module_name: &str,
    dialect: Dialect,
    runtime: &str,
    options: &Options,
) -> Result<Compiler, SemanticError> {
    built_from(module, module_name, dialect, runtime, options, None)
}

/// [`built`], describing `source` to a debugger.
fn built_from(
    module: &Module,
    module_name: &str,
    dialect: Dialect,
    runtime: &str,
    options: &Options,
    source: Option<DebugSource>,
) -> Result<Compiler, SemanticError> {
    check_private(module, dialect)?;
    if dialect.zero_based_arrays() {
        check_zero_based(&module.statements)?;
        for procedure in &module.procedures {
            check_zero_based(&procedure.body)?;
        }
    }
    if let Some(procedure) = module.procedures.iter().find(|one| loop_keyword(dialect, &one.name)) {
        return Err(SemanticError { message: format!("{} is reserved", procedure.name) });
    }
    let module = event_traps(module)?;
    let mut module = outline_module_gosubs(&module)?;
    if module.prelude {
        add_prelude(&mut module)?;
    }
    let detached_results = detach_results(&mut module, dialect);
    let module = &module;
    let mut compiler = Compiler::new(module_name, dialect, runtime, options.clone());
    compiler.source = source;
    compiler.detached_results = detached_results;
    compiler.resized_formals = module
        .procedures
        .iter()
        .any(
            |procedure| {
                let mut names = BTreeSet::new();
                resized(&procedure.body, &mut names);
                procedure
                    .parameters
                    .iter()
                    .any(|one| one.declaration.array && names.contains(&array_key(&one.declaration.name)))
            },
        );
    compiler.record_default_types(module)?;
    compiler.apply_option_base(&module.statements)?;
    compiler.type_declarations(module)?;
    compiler.signatures(module)?;
    compiler.declarations(module)?;
    let mut read_data_offset = 0;
    compiler.reserve_data_labels(&module.statements, &mut read_data_offset)?;
    compiler.reserve_labels(&module.statements)?;
    compiler.zero_bss();
    compiler.statements(module)?;
    compiler.end_statement();
    compiler.declare_procedure_shared(module)?;
    compiler.finish();
    compiler.save_function(1, "__main", VOID, Vec::new(), false, 0, "internal");
    if compiler.debugging() {
        compiler.debug.module_code(1);
    }
    compiler.module_handled =
        compiler.functions.iter().any(|one| one.id == 1 && one.error_handler.is_some() && !one.error_handler_local);

    compiler.module_variables = compiler.variables.clone();
    // A procedure sees only what the module declared SHARED; the rest of
    // the module's variables are local to it, and a procedure's SHARED
    // statement adds the ones it names.
    let shared_variables: BTreeMap<String, Variable> = compiler
        .module_variables
        .iter()
        .filter(|(key, _)| compiler.shared_keys.contains(*key))
        .map(|(key, variable)| (key.clone(), variable.clone()))
        .collect();
    let module_constants = compiler.constants.clone();
    let module_places = compiler.functions[0].places.clone();
    for (index, procedure) in module.procedures.iter().filter(|procedure| !procedure.declaration).enumerate() {
        compiler.reset_function(
            if procedure.module_scope { compiler.module_variables.clone() } else { shared_variables.clone() },
            module_constants.clone(),
            module_places.clone(),
        );
        compiler.implicit_storage = if procedure.is_static { "static" } else { "local" };
        compiler.procedure_key = array_key(&procedure.name);
        compiler.position = source_position(procedure.span);
        compiler.current_source_line = procedure.span.line;
        let mut parameters = Vec::new();
        let mut parameter_bytes = 0;
        // A reference parameter names a whole object: a descriptor of rank
        // one at least, or a variable of its type.
        let mut promises = Vec::new();
        for parameter in &procedure.parameters {
            let parameter_type =
                compiler.named_type(&parameter.declaration.name, parameter.declaration.type_name.as_ref())?;
            let is_array = parameter.declaration.array;
            if is_array && parameter.by_value {
                return compiler.fail("array parameters cannot be BYVAL");
            }
            let value_type = if is_array {
                let descriptor = compiler.opaque_type(
                    format!("{} descriptor", parameter.declaration.name),
                    AdLayout::of(&compiler.options).bytes(UNSPECIFIED_ARRAY_RANK),
                );
                compiler.pointer_type(descriptor)
            } else if parameter.segmented {
                compiler.far_pointer_type(parameter_type)
            } else if parameter.by_value {
                parameter_type
            } else {
                compiler.pointer_type(parameter_type)
            };
            let value = compiler.value(value_type);
            parameters.push(value);
            parameter_bytes += compiler.width(value_type).max(2);
            let referenced = if is_array {
                AdLayout::of(&compiler.options).bytes(1)
            } else if parameter.segmented || parameter.by_value {
                0
            } else {
                compiler.width(parameter_type)
            };
            if referenced > 0 {
                promises.push((value, referenced));
            }
            if is_array && parameter.declaration.volatile {
                return compiler
                    .fail(format!("{}: VOLATILE is not supported on an array parameter", parameter.declaration.name));
            }
            if is_array {
                compiler
                    .usage
                    .formals
                    .insert(
                        (compiler.procedure_key.clone(), array_key(&parameter.declaration.name)),
                        parameters.len() - 1,
                    );
                compiler.debug_parameter(
                    parameters.len() - 1,
                    &parameter.declaration.name,
                    parameter.declaration.span,
                    parameter_type,
                    debug::ARRAY_PARAMETER,
                    false,
                );
                compiler
                    .variables
                    .insert(
                        compiler.declaration_key(&parameter.declaration)?,
                        Variable {
                            volatile: false,
                            place: 0,
                            type_id: parameter_type,
                            element: Some(parameter_type),
                            bounds: Vec::new(),
                            rank: None,
                            indirect: None,
                            descriptor: Some(value),
                            descriptor_place: None,
                            // A dynamic STRING array's elements are near string
                            // descriptors even when the array descriptor also
                            // carries a whole data pointer.  BC loads the
                            // adjusted near base at +0Ah before SASS/FLEN/SCAT.
                            // Numeric and fixed-string arrays retain the
                            // general huge descriptor path because their
                            // element data may live outside DGROUP. Microsoft
                            // keeps that pointer split: selector at +2 and
                            // adjusted offset at +0Ah.
                            descriptor_data: if parameter_type == STRING || compiler.options.near_arrays {
                                "near"
                            } else if compiler.options.huge_arrays {
                                "split_huge"
                            } else {
                                "split_far"
                            },
                        },
                    );
            } else if parameter.by_value {
                let place = compiler.declare_as(&parameter.declaration, "local")?;
                // The debugger reads the parameter as passed.
                compiler.debug_forget(place);
                compiler.debug_parameter(
                    parameters.len() - 1,
                    &parameter.declaration.name,
                    parameter.declaration.span,
                    parameter_type,
                    0,
                    true,
                );
                compiler.emit("store", Vec::new(), vec![Operand::Place(place), Operand::Value(value)]);
            } else {
                compiler.debug_parameter(
                    parameters.len() - 1,
                    &parameter.declaration.name,
                    parameter.declaration.span,
                    parameter_type,
                    0,
                    false,
                );
                compiler
                    .variables
                    .insert(
                        compiler.declaration_key(&parameter.declaration)?,
                        Variable {
                            volatile: parameter.declaration.volatile,
                            place: 0,
                            type_id: parameter_type,
                            element: None,
                            bounds: Vec::new(),
                            rank: None,
                            indirect: Some(value),
                            descriptor: None,
                            descriptor_place: None,
                            descriptor_data: "none",
                        },
                    );
            }
        }
        let result_type = match (&procedure.kind, &procedure.result) {
            (ProcedureKind::Sub, _) => VOID,
            (ProcedureKind::Function, result) => compiler.named_type(&procedure.name, result.as_ref())?,
        };
        if procedure.kind == ProcedureKind::Function && matches!(result_type, SINGLE | DOUBLE) && !procedure.cdecl {
            // Microsoft BASIC floating functions receive a hidden near
            // destination pointer after the source formals. The semantic
            // return remains a float; late QB ABI physicalization stores it
            // through this parameter and returns the pointer in AX.
            let pointer_type = compiler.pointer_type(result_type);
            parameters.push(compiler.value(pointer_type));
            parameter_bytes += 2;
        }
        if procedure.kind == ProcedureKind::Function {
            let declaration = Declaration {
                name: procedure.name.clone(),
                type_name: Some(type_name(result_type)),
                array: false,
                bounds: Vec::new(),
                fixed_length: None,
                shared: false,
                dynamic: false,
                volatile: false,
                span: procedure.span,
            };
            let place = compiler.declare_as(&declaration, "local")?;
            compiler.debug_forget(place);
            compiler.result_place = Some((place, result_type));
            compiler.result_name = Some(canonical(&procedure.name).into());
        }
        compiler.each_declared.clear();
        compiler.resized.clear();
        resized(&procedure.body, &mut compiler.resized);
        compiler.declarations_in(&procedure.body, compiler.implicit_storage)?;
        compiler.reserve_labels(&procedure.body)?;
        compiler.handles_errors = handles_errors(&procedure.body);
        compiler
            .statement_list(&procedure.body)
            .map_err(|error| SemanticError { message: format!("{}: {}", procedure.name, error.message) })?;
        compiler.end_statement();
        compiler.finish();
        compiler.cleanup_local_strings()?;
        compiler.cleanup_local_arrays()?;
        compiler.materialize_scalar_result();
        // STRING expressions in HIR are near descriptor addresses.  The
        // declared result place remains an owned four-byte descriptor, but a
        // callable result must have the same value type its callers consume.
        // `finish` has already inserted B$SCPF to move the owned descriptor
        // onto the runtime temporary chain before the frame is released.
        let hir_result_type = if result_type == STRING { compiler.pointer_type(STRING) } else { result_type };
        compiler.save_function(
            index as u32 + 2,
            &procedure.name,
            hir_result_type,
            parameters,
            procedure.cdecl,
            parameter_bytes,
            if procedure.exported && !procedure.private && compiler.options.is_public(&procedure.name) {
                "external"
            } else {
                "internal"
            },
        );
        compiler.functions.last_mut().expect("the saved function").promises = promises;
        let result = (procedure.kind == ProcedureKind::Function).then_some(result_type);
        compiler.debug_function(index as u32 + 2, &procedure.name, procedure.span, result);
    }
    Ok(compiler)
}

/// Procedures every name of which begins this belong to the prelude.
const PRELUDE_PREFIX: &str = "QUICKR_";

/// PRIVATE is QuickrBASIC's; a Microsoft profile has no such procedure.
fn check_private(
    module: &Module,
    dialect: Dialect,
) -> Result<(), SemanticError> {
    match module.procedures.iter().find(|one| one.private) {
        Some(procedure) if !dialect.private_procedures() => {
            Err(SemanticError { message: format!("{}: PRIVATE needs the quickr profile", procedure.name) })
        }
        _ => Ok(()),
    }
}

/// Appends QuickrBASIC's prelude, the BASIC that f-strings call.
fn add_prelude(module: &mut Module) -> Result<(), SemanticError> {
    if let Some(taken) = module.procedures.iter().find(|one| one.name.starts_with(PRELUDE_PREFIX)) {
        return Err(SemanticError {
            message: format!("{}: names beginning {PRELUDE_PREFIX} are reserved", taken.name),
        });
    }
    let prelude = crate::parse(include_str!("semantic/prelude.bas"), Dialect::Quickr).expect("the prelude parses");
    module.procedures.extend(prelude.procedures);
    Ok(())
}

fn tuple_misplaced() -> SemanticError {
    SemanticError { message: "a tuple or array type is only a FUNCTION's result".into() }
}

/// The prefix of the hidden parameters a FUNCTION `AS (…)` returns through.
const RESULT: &str = "$RESULT";

/// A FUNCTION `AS (t1, t2, …)` or, under QuickrBASIC, `AS record` becomes
/// a SUB with a hidden BYREF parameter per result, which the caller points
/// at its temporaries: assigning the FUNCTION's name, or a field of it,
/// assigns them, and EXIT FUNCTION leaves the SUB. Returns each one's
/// result type.
fn detach_results(
    module: &mut Module,
    dialect: Dialect,
) -> BTreeMap<String, TypeName> {
    let records: BTreeSet<String> = module
        .statements
        .iter()
        .filter_map(|statement| match statement {
            Statement::TypeDecl { name, .. } => Some(canonical(name).to_owned()),
            _ => None,
        })
        .collect();
    let detached = |result: &mut TypeName| match result {
        TypeName::Tuple(_) | TypeName::Array(_) => true,
        TypeName::Named(name) => dialect.record_results() && records.contains(canonical(name)),
        _ => false,
    };
    let mut results = BTreeMap::new();
    for procedure in &mut module.procedures {
        let Some(result) = procedure.result.take_if(detached) else {
            continue;
        };
        let (types, array) = match &result {
            TypeName::Tuple(types) => (types.clone(), false),
            TypeName::Array(element) => (vec![element.as_ref().clone()], true),
            record => (vec![record.clone()], false),
        };
        let span = procedure.span;
        procedure.kind = ProcedureKind::Sub;
        for (index, type_name) in types.iter().enumerate() {
            procedure
                .parameters
                .push(
                    Parameter {
                        declaration: Declaration {
                            name: format!("{RESULT}{index}"),
                            type_name: Some(type_name.clone()),
                            array,
                            bounds: Vec::new(),
                            fixed_length: None,
                            shared: false,
                            dynamic: array,
                            volatile: false,
                            span,
                        },
                        by_value: false,
                        segmented: false,
                    },
                );
        }
        let mut targets = (0..types.len()).map(|index| Expr::Name(format!("{RESULT}{index}"), span));
        let targets = match &result {
            TypeName::Tuple(_) => Expr::Apply { name: TUPLE.into(), arguments: targets.collect(), span },
            TypeName::Array(_) => Expr::Apply { name: format!("{RESULT}0"), arguments: Vec::new(), span },
            _ => targets.next().expect("one result"),
        };
        let name = canonical(&procedure.name).to_owned();
        retarget(&mut procedure.body, &name, &targets);
        results.insert(name, result);
    }
    results
}

/// `name = …` and `name.field = …` assign `targets`, and EXIT FUNCTION
/// leaves a SUB.
fn retarget(
    statements: &mut [Statement],
    name: &str,
    targets: &Expr,
) {
    fn root(target: &mut Expr) -> &mut Expr {
        match target {
            Expr::Field { base, .. } => root(base),
            other => other,
        }
    }
    fn named(
        target: &Expr,
        name: &str,
    ) -> bool {
        match target {
            Expr::Field { base, .. } => named(base, name),
            Expr::Name(assigned, _) => canonical(assigned) == name,
            _ => false,
        }
    }
    for statement in statements {
        match statement {
            Statement::Assign { target, .. } if named(target, name) => *root(target) = targets.clone(),
            Statement::Exit(exit @ ExitTarget::Function, _) => *exit = ExitTarget::Sub,
            nested => {
                for body in nested.bodies_mut() {
                    retarget(body, name, targets);
                }
            }
        }
    }
}

/// Whether `expression` names `name` anywhere.
fn mentions(
    expression: &Expr,
    name: &str,
) -> bool {
    let within = |expression: &Expr| mentions(expression, name);
    match expression {
        Expr::Omitted(_) | Expr::Literal(..) => false,
        Expr::Name(found, _) => canonical(found) == canonical(name),
        Expr::Apply { name: found, arguments, .. } => {
            canonical(found) == canonical(name) || arguments.iter().any(within)
        }
        Expr::Index { base, indices, .. } => within(base) || indices.iter().any(within),
        Expr::Field { base, .. } => within(base),
        Expr::Unary { operand, .. } => within(operand),
        Expr::Binary { left, right, .. } => within(left) || within(right),
        Expr::Conditional { condition, then, otherwise, .. } => within(condition) || within(then) || within(otherwise),
        Expr::In { needle, haystack, .. } => {
            within(needle)
                || match haystack {
                    Haystack::Values(values) => values.iter().any(within),
                    Haystack::Container(container) => within(container),
                }
        }
        Expr::Chain { first, rest, .. } => within(first) || rest.iter().any(|(_, one)| within(one)),
        Expr::Slice { base, start, end, step, .. } => {
            within(base) || [start, end, step].into_iter().flatten().any(|part| within(part))
        }
    }
}

/// A call of the prelude's `name` for a slice of `base`: each bound, and
/// whether it was given, then the step, then `extra`.
fn slice_call(
    name: &str,
    base: &Expr,
    start: &Option<Box<Expr>>,
    end: &Option<Box<Expr>>,
    step: &Option<Box<Expr>>,
    extra: Vec<Expr>,
    span: Span,
) -> Expr {
    let integer = |value: i64| Expr::Literal(Literal::Integer(value, TypeName::Integer), span);
    let mut arguments = vec![base.clone()];
    for bound in [start, end] {
        match bound {
            Some(bound) => arguments.extend([bound.as_ref().clone(), integer(-1)]),
            None => arguments.extend([integer(0), integer(0)]),
        }
    }
    arguments.push(step.as_deref().cloned().unwrap_or(integer(1)));
    arguments.extend(extra);
    Expr::Apply { name: format!("{PRELUDE_PREFIX}{name}"), arguments, span }
}

/// How a procedure's array is named in `resized`.
pub(super) fn array_key(name: &str) -> String {
    canonical(name).to_ascii_uppercase()
}

/// The arrays `statements` REDIM or ERASE, nested blocks included.
fn resized(
    statements: &[Statement],
    out: &mut BTreeSet<String>,
) {
    for statement in statements {
        match statement {
            Statement::Redim(items) | Statement::RedimPreserve(items) => {
                out.extend(items.iter().map(|one| array_key(&one.name)));
            }
            Statement::Erase(items) => {
                for item in items {
                    if let Expr::Name(name, _) | Expr::Apply { name, .. } = item {
                        out.insert(array_key(name));
                    }
                }
            }
            nested => {
                for body in nested.bodies() {
                    resized(body, out);
                }
            }
        }
    }
}

/// QuickrBASIC arrays start at 0: no `lower TO upper`, no `OPTION BASE 1`.
fn check_zero_based(statements: &[Statement]) -> Result<(), SemanticError> {
    for statement in statements {
        let declarations = match statement {
            Statement::OptionBase(base, _) if *base != 0 => {
                return Err(SemanticError {
                    message: "arrays start at 0: OPTION BASE 1 needs a Microsoft profile".into(),
                });
            }
            Statement::Dim(items)
            | Statement::Common { declarations: items, .. }
            | Statement::Static(items)
            | Statement::Shared(items)
            | Statement::Redim(items)
            | Statement::TypeDecl { fields: items, .. } => items.as_slice(),
            nested => {
                for body in nested.bodies() {
                    check_zero_based(body)?;
                }
                continue;
            }
        };
        if let Some(declaration) = declarations.iter().find(|one| one.bounds.iter().any(|bound| bound.lower.is_some()))
        {
            return Err(SemanticError {
                message: format!("{}: arrays start at 0 and take no lower bound", declaration.name),
            });
        }
    }
    Ok(())
}

/// QuickrBASIC reserves `BREAK` and `CONTINUE`; QB lets them name anything.
fn loop_keyword(
    dialect: Dialect,
    name: &str,
) -> bool {
    dialect.loop_control() && matches!(canonical(name), "BREAK" | "CONTINUE")
}

/// The labels `statements`' ON ERROR GOTOs name, nested blocks included.
fn error_targets(
    statements: &[Statement],
    targets: &mut BTreeSet<String>,
) {
    for statement in statements {
        match statement {
            Statement::OnError { label, .. } if label != "0" => {
                targets.insert(canonical(label).into());
            }
            // No label names its handler; the procedure still handles errors.
            Statement::OnErrorResumeNext { .. } => {
                targets.insert("$RESUME".into());
            }
            Statement::If { then_branch, else_branch, .. } => {
                error_targets(then_branch, targets);
                error_targets(else_branch, targets);
            }
            Statement::For { body, .. } | Statement::While { body, .. } | Statement::Do { body, .. } => {
                error_targets(body, targets)
            }
            Statement::Select { arms, otherwise, .. } => {
                for (_, body) in arms {
                    error_targets(body, targets);
                }
                error_targets(otherwise, targets);
            }
            _ => {}
        }
    }
}

/// Whether `statements` handle errors: some ON ERROR GOTO names a handler.
fn handles_errors(statements: &[Statement]) -> bool {
    let mut targets = BTreeSet::new();
    error_targets(statements, &mut targets);
    !targets.is_empty()
}

/// The module procedure that runs the handlers of the events that are due.
const EVENT_DISPATCHER: &str = "$EVENTS";

/// The device codes of the event trap statements, as the runtime numbers
/// them.
const EVENT_DEVICES: [(&str, i64); 8] =
    [("TIMER", 1), ("PLAY", 2), ("KEY", 3), ("STRIG", 4), ("COM", 5), ("PEN", 6), ("UEVENT", 7), ("SIGNAL", 8)];

/// Event trapping, by the checks QB's /V makes: before each statement of the
/// module the runtime is asked whether an event is due, and if so `$EVENTS`
/// runs the handler of each.  A handler is the GOSUB label of
/// `ON event GOSUB`, so it is a procedure of the module's scope after
/// `outline_module_gosubs`; here each is numbered, the statement says the
/// number to the runtime, and `$EVENTS` calls them by it.  The checks go in
/// the module's statements only: a SUB or FUNCTION cannot call a handler.
fn event_traps(module: &Module) -> Result<Module, SemanticError> {
    fn events(
        statements: &[Statement],
        labels: &mut Vec<String>,
        any: &mut bool,
    ) {
        for statement in statements {
            match statement {
                Statement::Runtime { name, arguments, .. } if name == "EVENT" => {
                    *any = true;
                    if let [_, _, Expr::Name(verb, _), Expr::Name(label, _)] = arguments.as_slice() {
                        if verb == "GOSUB" && !labels.iter().any(|one| one == canonical(label)) {
                            labels.push(canonical(label).into());
                        }
                    }
                }
                Statement::If { then_branch, else_branch, .. } => {
                    events(then_branch, labels, any);
                    events(else_branch, labels, any);
                }
                Statement::For { body, .. } | Statement::While { body, .. } | Statement::Do { body, .. } => {
                    events(body, labels, any)
                }
                Statement::Select { arms, otherwise, .. } => {
                    for (_, body) in arms {
                        events(body, labels, any);
                    }
                    events(otherwise, labels, any);
                }
                _ => {}
            }
        }
    }

    fn number(
        value: i64,
        span: Span,
    ) -> Expr {
        Expr::Literal(Literal::Integer(value, TypeName::Integer), span)
    }

    /// IF $EVANY THEN $EVENTS: runs the handlers of the events that are due.
    fn due_check(span: Span) -> Statement {
        Statement::If {
            condition: Expr::Apply { name: "$EVANY".into(), arguments: Vec::new(), span },
            then_branch: vec![Statement::Call {
                name: EVENT_DISPATCHER.into(),
                arguments: Vec::new(),
                explicit: false,
                span,
            }],
            else_branch: Vec::new(),
            span,
        }
    }

    fn rewrite(
        statements: &mut Vec<Statement>,
        labels: &[String],
        check: bool,
    ) {
        let mut out = Vec::with_capacity(statements.len() * 2);
        for mut statement in statements.drain(..) {
            let span = statement.span();
            let metadata = matches!(
                statement,
                Statement::Static(_)
                    | Statement::Shared(_)
                    | Statement::DefType { .. }
                    | Statement::TypeDecl { .. }
                    | Statement::Const { .. }
                    | Statement::Comment(_)
                    | Statement::OptionExplicit(_)
                    | Statement::OptionBase(_, _)
                    | Statement::Data { .. }
                    | Statement::Label(_, _)
            );
            match &mut statement {
                Statement::Runtime { name, arguments, .. } if name == "EVENT" => {
                    if let [_, _, Expr::Name(verb, _), label] = arguments.as_mut_slice() {
                        if verb == "GOSUB" {
                            let id = match label {
                                Expr::Name(label, _) => {
                                    labels.iter().position(|one| one == canonical(label)).map_or(0, |at| at as i64 + 1)
                                }
                                _ => 0,
                            };
                            *label = number(id, span);
                        }
                    }
                }
                Statement::If { then_branch, else_branch, .. } => {
                    rewrite(then_branch, labels, check);
                    rewrite(else_branch, labels, check);
                }
                Statement::For { body, .. } | Statement::While { body, .. } | Statement::Do { body, .. } => {
                    rewrite(body, labels, check);
                    // a loop with nothing in it waits for an event
                    if check && body.is_empty() {
                        body.push(due_check(span));
                    }
                }
                Statement::Select { arms, otherwise, .. } => {
                    for (_, body) in arms {
                        rewrite(body, labels, check);
                    }
                    rewrite(otherwise, labels, check);
                }
                _ => {}
            }
            if check && !metadata {
                out.push(due_check(span));
            }
            out.push(statement);
        }
        *statements = out;
    }

    let mut labels = Vec::new();
    let mut any = false;
    events(&module.statements, &mut labels, &mut any);
    if !any {
        return Ok(module.clone());
    }
    let mut module = module.clone();
    let span = module
        .statements
        .iter()
        .find_map(|one| matches!(one, Statement::Runtime { name, .. } if name == "EVENT").then(|| one.span()))
        .unwrap_or(Span { line: 0, start: 0, end: 0 });
    rewrite(&mut module.statements, &labels, !labels.is_empty());
    if labels.is_empty() {
        return Ok(module);
    }
    // Falling off the module's last statement must not run the handlers
    // placed after it.
    let end = Statement::Runtime { name: "END".into(), arguments: Vec::new(), span };
    module.statements.push(end);
    let body = labels
        .iter()
        .enumerate()
        .map(|(at, label)| {
            let id = at as i64 + 1;
            Statement::If {
                condition: Expr::Apply { name: "$EVPD".into(), arguments: vec![number(id, span)], span },
                then_branch: vec![
                    Statement::Call { name: label.clone(), arguments: Vec::new(), explicit: false, span },
                    Statement::Runtime { name: "EVDONE".into(), arguments: vec![number(id, span)], span },
                ],
                else_branch: Vec::new(),
                span,
            }
        })
        .collect();
    module
        .procedures
        .push(
            Procedure {
                name: EVENT_DISPATCHER.into(),
                alias: None,
                cdecl: false,
                kind: ProcedureKind::Sub,
                parameters: Vec::new(),
                result: None,
                body,
                declaration: false,
                is_static: false,
                exported: false,
                private: false,
                module_scope: true,
                unchecked: false,
                empty_list: false,
                span,
            },
        );
    // The handlers are GOSUB targets, so that they become procedures.
    for label in &labels {
        for _ in 0..2 {
            module
                .statements
                .push(
                    Statement::Call {
                        name: "GOSUB".into(),
                        arguments: vec![Expr::Name(label.clone(), span)],
                        explicit: false,
                        span,
                    },
                );
        }
    }
    Ok(module)
}

fn outline_module_gosubs(module: &Module) -> Result<Module, SemanticError> {
    fn visit(
        statements: &[Statement],
        targets: &mut BTreeSet<String>,
    ) {
        for statement in statements {
            match statement {
                Statement::Call { name, arguments, .. } if name == "GOSUB" => {
                    if let [Expr::Name(target, _)] = arguments.as_slice() {
                        targets.insert(canonical(target).into());
                    }
                }
                Statement::If { then_branch, else_branch, .. } => {
                    visit(then_branch, targets);
                    visit(else_branch, targets);
                }
                Statement::For { body, .. } | Statement::While { body, .. } | Statement::Do { body, .. } => {
                    visit(body, targets)
                }
                Statement::Select { arms, otherwise, .. } => {
                    for (_, body) in arms {
                        visit(body, targets);
                    }
                    visit(otherwise, targets);
                }
                _ => {}
            }
        }
    }

    fn rewrite(statements: &mut [Statement]) -> Result<(), SemanticError> {
        for statement in statements {
            match statement {
                Statement::Call { name, arguments, .. } if name == "GOSUB" => {
                    let [Expr::Name(target, _)] = arguments.as_slice() else {
                        return Err(SemanticError { message: "GOSUB requires one symbolic label".into() });
                    };
                    *name = canonical(target).into();
                    arguments.clear();
                }
                Statement::If { then_branch, else_branch, .. } => {
                    rewrite(then_branch)?;
                    rewrite(else_branch)?;
                }
                Statement::For { body, .. } | Statement::While { body, .. } | Statement::Do { body, .. } => {
                    rewrite(body)?
                }
                Statement::Select { arms, otherwise, .. } => {
                    for (_, body) in arms {
                        rewrite(body)?;
                    }
                    rewrite(otherwise)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn ends_error_handler(statement: &Statement) -> bool {
        match statement {
            Statement::Resume { .. } => true,
            Statement::Runtime { name, .. } if matches!(name.as_str(), "END" | "SYSTEM") => true,
            Statement::If { then_branch, else_branch, .. } => {
                then_branch.iter().any(ends_error_handler) || else_branch.iter().any(ends_error_handler)
            }
            Statement::For { body, .. } | Statement::While { body, .. } | Statement::Do { body, .. } => {
                body.iter().any(ends_error_handler)
            }
            Statement::Select { arms, otherwise, .. } => {
                arms.iter().any(|(_, body)| body.iter().any(ends_error_handler))
                    || otherwise.iter().any(ends_error_handler)
            }
            _ => false,
        }
    }

    fn localize_error_handlers(statements: &mut [Statement]) {
        for statement in statements {
            match statement {
                Statement::OnError { local, .. } | Statement::OnErrorResumeNext { local, .. } => *local = true,
                Statement::If { then_branch, else_branch, .. } => {
                    localize_error_handlers(then_branch);
                    localize_error_handlers(else_branch);
                }
                Statement::For { body, .. } | Statement::While { body, .. } | Statement::Do { body, .. } => {
                    localize_error_handlers(body)
                }
                Statement::Select { arms, otherwise, .. } => {
                    for (_, body) in arms {
                        localize_error_handlers(body);
                    }
                    localize_error_handlers(otherwise);
                }
                _ => {}
            }
        }
    }

    /// A GOSUB to a label no RETURN follows (`500 END`) never comes back: it is
    /// a GOTO.
    fn never_returns(
        statements: &mut [Statement],
        endless: &BTreeSet<String>,
    ) {
        for statement in statements {
            match statement {
                Statement::Call { name, arguments, span, .. } if name == "GOSUB" => {
                    if let [Expr::Name(target, _)] = arguments.as_slice() {
                        if endless.contains(canonical(target)) {
                            *statement = Statement::Goto(target.clone(), *span);
                        }
                    }
                }
                Statement::If { then_branch, else_branch, .. } => {
                    never_returns(then_branch, endless);
                    never_returns(else_branch, endless);
                }
                Statement::For { body, .. } | Statement::While { body, .. } | Statement::Do { body, .. } => {
                    never_returns(body, endless)
                }
                Statement::Select { arms, otherwise, .. } => {
                    for (_, body) in arms {
                        never_returns(body, endless);
                    }
                    never_returns(otherwise, endless);
                }
                _ => {}
            }
        }
    }

    let mut targets = BTreeSet::new();
    visit(&module.statements, &mut targets);
    if targets.is_empty() {
        return Ok(module.clone());
    }
    let endless = targets
        .iter()
        .filter(|target| {
            let Some(start) = module.statements.iter().position(|statement| {
                matches!(
                    statement,
                    Statement::Label(name, _) if canonical(name) == target.as_str()
                )
            }) else {
                return false;
            };
            !module
                .statements[start + 1..]
                .iter()
                .any(
                    |statement| matches!(
                        statement,
                        Statement::Call { name, arguments, .. } if name == "RETURN" && arguments.is_empty()
                    ),
                )
        })
        .cloned()
        .collect::<BTreeSet<_>>();
    if !endless.is_empty() {
        let mut jumped = module.clone();
        never_returns(&mut jumped.statements, &endless);
        return outline_module_gosubs(&jumped);
    }

    // A module GOSUB shares the module frame, variables, and error handler.
    // When each target has one direct top-level call, inline that region at
    // its call site. This is both simpler and more faithful than inventing a
    // far procedure (QB45 has no B$OEGP local-handler entry to support one).
    let direct_calls = module
        .statements
        .iter()
        .filter_map(|statement| match statement {
            Statement::Call { name, arguments, .. } if name == "GOSUB" => match arguments.as_slice() {
                [Expr::Name(target, _)] => Some(canonical(target).to_string()),
                _ => None,
            },
            _ => None,
        })
        .collect::<Vec<_>>();
    let has_events = module.procedures.iter().any(|one| one.name == EVENT_DISPATCHER);
    if !has_events
        && direct_calls.len() == targets.len()
        && direct_calls.iter().collect::<BTreeSet<_>>().len() == direct_calls.len()
    {
        let mut regions = BTreeMap::new();
        let mut covered = BTreeSet::new();
        for target in &direct_calls {
            let Some(start) = module.statements.iter().position(|statement| {
                matches!(
                    statement,
                    Statement::Label(name, _) if canonical(name) == target
                )
            }) else {
                return Err(SemanticError { message: format!("unknown GOSUB label {target}") });
            };
            let Some(end) = module.statements[start + 1..]
                .iter()
                .position(|statement| {
                    matches!(
                        statement,
                        Statement::Call { name, arguments, .. } if name == "RETURN" && arguments.is_empty()
                    )
                })
                .map(|offset| start + 1 + offset)
            else {
                return Err(SemanticError { message: format!("GOSUB label {target} has no matching RETURN") });
            };
            covered.extend(start..=end);
            regions.insert(target.clone(), module.statements[start + 1..end].to_vec());
        }
        let mut statements = Vec::new();
        for (index, statement) in module.statements.iter().enumerate() {
            if covered.contains(&index) {
                continue;
            }
            if let Statement::Call { name, arguments, .. } = statement {
                if name == "GOSUB" {
                    let [Expr::Name(target, _)] = arguments.as_slice() else { unreachable!() };
                    statements.extend(regions[canonical(target)].clone());
                    continue;
                }
            }
            statements.push(statement.clone());
        }
        let mut normalized = module.clone();
        normalized.statements = statements;
        rewrite(&mut normalized.statements)?;
        return Ok(normalized);
    }

    let mut normalized = module.clone();
    let mut removed = vec![false; normalized.statements.len()];
    for target in targets {
        if normalized.procedures.iter().any(|procedure| canonical(&procedure.name) == target) {
            return Err(SemanticError { message: format!("GOSUB label {target} collides with a procedure") });
        }
        let Some(start) = normalized.statements.iter().position(|statement| {
            matches!(
                statement,
                Statement::Label(name, _) if canonical(name) == target
            )
        }) else {
            return Err(SemanticError { message: format!("unknown GOSUB label {target}") });
        };
        let Some(end) = normalized.statements[start + 1..]
            .iter()
            .position(|statement| {
                matches!(
                    statement,
                    Statement::Call { name, arguments, .. } if name == "RETURN" && arguments.is_empty()
                )
            })
            .map(|offset| start + 1 + offset)
        else {
            return Err(SemanticError { message: format!("GOSUB label {target} has no matching RETURN") });
        };
        if removed[start..=end].iter().any(|one| *one) {
            return Err(SemanticError { message: format!("overlapping GOSUB region at {target}") });
        }
        let span = match &normalized.statements[start] {
            Statement::Label(_, span) => *span,
            _ => unreachable!(),
        };
        let mut body = normalized.statements[start + 1..end].to_vec();
        let mut handlers = BTreeSet::new();
        error_targets(&body, &mut handlers);
        for handler in handlers {
            let Some(handler_start) = normalized.statements.iter().position(|statement| {
                matches!(
                    statement,
                    Statement::Label(name, _) if canonical(name) == handler
                )
            }) else {
                return Err(SemanticError { message: format!("unknown ON ERROR label {handler}") });
            };
            for statement in &normalized.statements[handler_start..] {
                body.push(statement.clone());
                if ends_error_handler(statement) {
                    break;
                }
            }
        }
        // A module GOSUB shares the module's handler frame. Once represented
        // as a real far procedure, the equivalent runtime contract is ON
        // LOCAL ERROR so registration follows B$ENRA and RESUME unwinds that
        // procedure rather than treating its BP as a module frame.
        localize_error_handlers(&mut body);
        rewrite(&mut body)?;
        normalized
            .procedures
            .push(
                Procedure {
                    name: target,
                    alias: None,
                    cdecl: false,
                    kind: ProcedureKind::Sub,
                    parameters: Vec::new(),
                    result: None,
                    body,
                    declaration: false,
                    is_static: false,
                    exported: false,
                    private: false,
                    module_scope: true,
                    unchecked: false,
                    empty_list: false,
                    span,
                },
            );
        removed[start..=end].fill(true);
    }
    normalized.statements = normalized
        .statements
        .into_iter()
        .enumerate()
        .filter_map(|(index, statement)| (!removed[index]).then_some(statement))
        .collect();
    rewrite(&mut normalized.statements)?;
    Ok(normalized)
}

impl Compiler {
    fn new(
        module_name: &str,
        dialect: Dialect,
        runtime: &str,
        options: Options,
    ) -> Self {
        // A string is its descriptor, whose size is the runtime's (4 bytes
        // where a near runtime keeps QB's).
        let string_bytes =
            llrm_qbruntime::semantics::descriptor(runtime, options.near()).map_or(4, |one| one.size as usize);
        let types = vec![
            scalar(VOID, "void", "void", 0, None, "none"),
            scalar(INTEGER, "integer", "integer", 2, Some(true), "none"),
            scalar(LONG, "long", "integer", 4, Some(true), "none"),
            scalar(SINGLE, "single", "float", 4, None, "extended80"),
            scalar(DOUBLE, "double", "float", 8, None, "extended80"),
            scalar(BOOLEAN, "boolean", "boolean", 2, Some(true), "none"),
            scalar(STRING, "string", "opaque", string_bytes, None, "none"),
            scalar(ANY, "any", "opaque", 0, None, "none"),
            scalar(BYTE, "$byte", "integer", 1, Some(false), "none"),
            scalar(SIGNED_BYTE, "signed byte", "integer", 1, Some(true), "none"),
            scalar(UNSIGNED_INTEGER, "unsigned integer", "integer", 2, Some(false), "none"),
            scalar(UNSIGNED_LONG, "unsigned long", "integer", 4, Some(false), "none"),
            scalar(CURRENCY, "currency", "integer", 8, Some(true), "none"),
            scalar(EXTENDED, "extended", "float", 10, None, "extended80"),
        ];
        Self {
            dialect,
            runtime: runtime.into(),
            options: options.clone(),
            module_name: module_name.into(),
            types,
            variables: BTreeMap::new(),
            seen: BTreeSet::new(),
            constants: BTreeMap::new(),
            string_constants: BTreeMap::new(),
            signatures: BTreeMap::new(),
            callables: Vec::new(),
            udts: BTreeMap::new(),
            pointer_types: BTreeMap::new(),
            functions: Vec::new(),
            static_shapes: BTreeMap::new(),
            data_elements: BTreeMap::new(),
            data: vec![
                DataObject {
                    align: 1,
                    id: 1,
                    name: "$data".into(),
                    bytes: Vec::new(),
                    readonly: false,
                    relocations: Vec::new(),
                    linkage: "internal",
                    address: "near",
                    common: false,
                },
                DataObject {
                    align: 1,
                    id: 2,
                    name: STATEMENT_TABLE_OBJECT.into(),
                    bytes: Vec::new(),
                    readonly: true,
                    relocations: Vec::new(),
                    linkage: "internal",
                    address: "near",
                    common: false,
                },
            ],
            values: Vec::new(),
            places: Vec::new(),
            blocks: vec![Block { id: 1, instructions: Vec::new(), terminator: None, cold: false }],
            calls: Vec::new(),
            current_block: 0,
            descriptor_bases: BTreeMap::new(),
            descriptor_fields: BTreeMap::new(),
            holdings: bounds::Holdings::default(),
            labels: BTreeMap::new(),
            data_labels: BTreeMap::new(),
            next_read_data_row: 0,
            exits: Vec::new(),
            loops: Vec::new(),
            each_declared: BTreeSet::new(),
            detached_results: BTreeMap::new(),
            return_block: None,
            result_place: None,
            result_name: None,
            error_handler: None,
            handles_errors: false,
            error_handler_local: false,
            error_handlers: BTreeSet::new(),
            module_handled: false,
            next_type: 14,
            common_repeats: BTreeSet::new(),
            common_arrays: BTreeSet::new(),
            declaring_common: false,
            next_value: 1,
            next_place: 1,
            next_instruction: 1,
            next_block: 2,
            data_offset: 0,
            implicit_storage: "module",
            resized: BTreeSet::new(),
            procedure_key: String::new(),
            usage: placement::Usage::default(),
            frame_next: false,
            frame_arrays: BTreeMap::new(),
            resized_formals: false,
            declaring_depth: 0,
            next_data: 3,
            // Source globals need their own stable data identity so their
            // names survive to the OMF listing. Keep them outside the
            // compiler-data sequence: BC's GORILLA$D<n> labels retain their
            // measured ordinals while globals use BASIC's typed spelling.
            next_module_data: 1_000_000,
            clear_table: None,
            clear_procedure: None,
            def_segment_symbol: None,
            def_segment_base_symbol: None,
            far_string_segment_symbol: None,
            floating_literals: BTreeMap::new(),
            literal_values: BTreeMap::new(),
            default_changes: Vec::new(),
            position: (0, 0),
            module_variables: BTreeMap::new(),
            shared_keys: BTreeSet::new(),
            pending_allocations: BTreeMap::new(),
            option_base: 0,
            statement_entries: Vec::new(),
            data_entries: Vec::new(),
            pending_numeric_line: None,
            current_source_line: 0,
            source: None,
            numbered_lines: BTreeMap::new(),
            debug: llrm_hir::debug::Builder::for_language(
                llrm_hir::model::DebugLanguage::Basic,
                if options.bc_codeview {
                    llrm_hir::model::DebugDialect::Bc
                } else {
                    llrm_hir::model::DebugDialect::Cv4
                },
            ),
            debug_structures: BTreeMap::new(),
            load_lines: BTreeMap::new(),
            warnings: Vec::new(),
        }
    }

    fn reset_function(
        &mut self,
        variables: BTreeMap<String, Variable>,
        constants: BTreeMap<String, (u32, Number)>,
        places: Vec<Place>,
    ) {
        self.variables = variables;
        self.seen.clear();
        self.frame_arrays.clear();
        self.constants = constants;
        self.next_place = places.iter().map(|place| place.id).max().unwrap_or(0) + 1;
        self.places = places;
        self.values.clear();
        self.blocks = vec![Block { id: 1, instructions: Vec::new(), terminator: None, cold: false }];
        self.calls.clear();
        self.current_block = 0;
        self.descriptor_bases.clear();
        self.descriptor_fields.clear();
        self.holdings = bounds::Holdings::default();
        self.labels.clear();
        self.exits.clear();
        self.loops.clear();
        self.return_block = None;
        self.result_place = None;
        self.result_name = None;
        self.error_handler = None;
        self.error_handler_local = false;
        self.handles_errors = false;
        self.error_handlers.clear();
        self.statement_entries.clear();
        self.data_entries.clear();
        self.pending_numeric_line = None;
        self.current_source_line = 0;
        self.next_value = 1;
        self.next_instruction = 1;
        self.next_block = 2;
        self.data_offset = 0;
        self.implicit_storage = "local";
    }

    fn save_function(
        &mut self,
        id: u32,
        name: &str,
        result_type: u32,
        parameters: Vec<u32>,
        caller_cleanup: bool,
        parameter_bytes: usize,
        linkage: &'static str,
    ) {
        self.prune_unreachable(&parameters);
        let retained: BTreeSet<u32> = self.blocks.iter().map(|block| block.id).collect();
        let load_lines = std::mem::take(&mut self.load_lines);
        // A procedure the module's handler serves resumes from its own pad,
        // which reaches its statements as any branch does.
        let resumed = if self.error_handler.is_some() { self.statement_entries.as_slice() } else { &[] };
        let external_entries: Vec<u32> = resumed
            .iter()
            .map(|(block, _, _)| *block)
            .chain(self.data_entries.iter().copied())
            .chain(self.error_handlers.iter().copied())
            .filter(|block| retained.contains(block))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        // The prelude's warnings would name lines of a file the user never
        // wrote.
        if self.dialect.explicit_declarations() && !name.starts_with(PRELUDE_PREFIX) {
            self.warn_unassigned_reads(id == 1, &external_entries, &load_lines);
        }
        if id != 1 && self.own_frames() {
            self.zero_locals(&external_entries);
        }
        self.place_holdings(&external_entries);
        let table = self
            .data
            .iter_mut()
            .find(|object| object.name == STATEMENT_TABLE_OBJECT)
            .expect("statement table metadata object");
        for (block, instruction, line) in self.statement_entries.drain(..) {
            if !retained.contains(&block) {
                continue;
            }
            table.bytes.extend_from_slice(&id.to_le_bytes());
            table.bytes.extend_from_slice(&block.to_le_bytes());
            table.bytes.extend_from_slice(&instruction.to_le_bytes());
            table.bytes.extend_from_slice(&line.to_le_bytes());
        }
        self.functions.push(Function {
            id,
            name: name.into(),
            result_type,
            values: std::mem::take(&mut self.values),
            places: std::mem::take(&mut self.places),
            blocks: std::mem::take(&mut self.blocks),
            parameters,
            caller_cleanup,
            parameter_bytes,
            calls: std::mem::take(&mut self.calls),
            error_handler: self.error_handler,
            error_handler_local: self.error_handler_local,
            external_entries,
            linkage,
            promises: Vec::new(),
            origins: BTreeMap::new(),
            allocations: BTreeMap::new(),
            elements: BTreeSet::new(),
            invariant: BTreeSet::new(),
            no_alias: BTreeSet::new(),
            quiet_loops: BTreeSet::new(),
            absolute: BTreeMap::new(),
            unowned: BTreeSet::new(),
        });
    }

    /// Warn once per source variable a path reads before assigning: a
    /// procedure's locals, or in module code the module's variables.
    fn warn_unassigned_reads(
        &mut self,
        module_code: bool,
        entries: &[u32],
        load_lines: &BTreeMap<u32, usize>,
    ) {
        let storage = if module_code { "module" } else { "local" };
        let names: BTreeMap<u32, &str> = self
            .places
            .iter()
            .filter(|place| {
                place.storage == storage
                    && !place.name.starts_with('$')
                    && (integral(place.type_id) || matches!(place.type_id, SINGLE | DOUBLE))
            })
            .map(|place| (place.id, place.name.as_str()))
            .collect();
        let tracked = names.keys().copied().collect();
        // A user procedure may assign any variable the module shares.
        let assigns_all = if module_code {
            self.calls.iter().filter(|call| call.callee.is_some()).map(|call| call.instruction).collect()
        } else {
            BTreeSet::new()
        };
        let reads =
            assignment::unassigned_reads(&self.blocks, &tracked, &assigns_all, entries, assignment::Named::Assigns);
        let warnings: Vec<String> = reads
            .into_iter()
            .map(|(place, instruction)| {
                format!(
                    "line {}: warning: {} is read before it is assigned",
                    load_lines.get(&instruction).copied().unwrap_or(0),
                    names[&place].split('`').next().unwrap_or_default()
                )
            })
            .collect();
        self.warnings.extend(warnings);
    }

    /// Stores zero, at entry, to each local some path could read before
    /// assigning: every aggregate (descriptors, records, strings), and each
    /// numeric scalar the assignment analysis cannot prove written first.
    fn zero_locals(
        &mut self,
        entries: &[u32],
    ) {
        let scalar = |place: &Place| integral(place.type_id) || matches!(place.type_id, SINGLE | DOUBLE);
        // A frame array's descriptor is written whole where its DIM stands, so
        // a zero beside it would only mix word and pointer stores in
        // one field and cost the pointer its provenance; /D reads it to
        // tell an array not yet dimensioned.
        let framed: BTreeSet<u32> =
            if self.options.checked_arrays { BTreeSet::new() } else { self.frame_arrays.keys().copied().collect() };
        let locals: Vec<Place> = self
            .places
            .iter()
            .filter(|place| place.storage == "local" && !framed.contains(&place.id))
            .cloned()
            .collect();
        let tracked = locals.iter().filter(|place| scalar(place)).map(|place| place.id).collect();
        let unassigned: BTreeSet<u32> =
            assignment::unassigned_reads(&self.blocks, &tracked, &BTreeSet::new(), entries, assignment::Named::MayRead)
                .into_iter()
                .map(|(place, _)| place)
                .collect();
        let mut stores = Vec::new();
        for place in locals.iter().filter(|place| !scalar(place) || unassigned.contains(&place.id)) {
            if integral(place.type_id) {
                stores.push((Operand::Place(place.id), place.type_id));
                continue;
            }
            // By words, which also writes a float's +0.0.
            for offset in (0..place.extent).step_by(2) {
                let type_id = if offset + 1 < place.extent { INTEGER } else { BYTE };
                let target = Operand::Projection { place: place.id, indices: Vec::new(), offset, type_id };
                stores.push((target, type_id));
            }
        }
        let instructions: Vec<Instruction> = stores
            .into_iter()
            .map(|(target, type_id)| {
                let id = self.next_instruction;
                self.next_instruction += 1;
                Instruction {
                    id,
                    op: "store",
                    results: Vec::new(),
                    operands: vec![target, Operand::Constant(type_id, Number::Integer(0))],
                    callee: None,
                    tag: None,
                    nowrap: false,
                    line: 0,
                }
            })
            .collect();
        let entry = self.blocks.iter_mut().find(|block| block.id == 1).expect("an entry block");
        entry.instructions.splice(0..0, instructions);
    }

    fn prune_unreachable(
        &mut self,
        parameters: &[u32],
    ) {
        let mut reachable = BTreeSet::from([1]);
        reachable.extend(self.statement_entries.iter().map(|(block, _, _)| *block));
        reachable.extend(self.data_entries.iter().copied());
        for handler in &self.error_handlers {
            // ON ERROR is an asynchronous side entry installed by the
            // runtime. It deliberately has no ordinary CFG predecessor.
            reachable.insert(*handler);
        }
        loop {
            let before = reachable.len();
            for block in &self.blocks {
                if reachable.contains(&block.id) {
                    if let Some(terminator) = &block.terminator {
                        reachable.extend(terminator.targets.iter().copied());
                    }
                }
            }
            if reachable.len() == before {
                break;
            }
        }

        self.blocks.retain(|block| reachable.contains(&block.id));
        let instructions: BTreeSet<u32> =
            self.blocks.iter().flat_map(|block| block.instructions.iter().map(|instruction| instruction.id)).collect();
        self.calls.retain(|call| instructions.contains(&call.instruction));
        let mut values: BTreeSet<u32> = parameters.iter().copied().collect();
        values.extend(
            self.blocks
                .iter()
                .flat_map(|block| block.instructions.iter())
                .flat_map(|instruction| instruction.results.iter().copied()),
        );
        self.values.retain(|(id, _)| values.contains(id));
    }

    fn declarations(
        &mut self,
        module: &Module,
    ) -> Result<(), SemanticError> {
        self.each_declared.clear();
        self.declarations_in(&module.statements, "module")
    }

    fn apply_option_base(
        &mut self,
        statements: &[Statement],
    ) -> Result<(), SemanticError> {
        let mut selected = None;
        for statement in statements {
            let Statement::OptionBase(value, _) = statement else {
                continue;
            };
            if selected.replace(*value).is_some() {
                return self.fail("OPTION BASE may appear only once per module");
            }
        }
        if let Some(value) = selected {
            self.option_base = value;
        }
        Ok(())
    }

    /// A TYPE's STRING * n and array bounds may name a CONST declared above it,
    /// but the module's constants are collected after the types: the numeric
    /// ones are lent to the types and taken back.
    fn type_declarations(
        &mut self,
        module: &Module,
    ) -> Result<(), SemanticError> {
        let mut lent = Vec::new();
        for statement in &module.statements {
            if let Statement::Const { name, value, .. } = statement {
                if let Ok(constant) = self.constant(value) {
                    if self.constants.insert(canonical(name).into(), constant).is_none() {
                        lent.push(canonical(name).to_owned());
                    }
                }
            }
        }
        let result = self.type_declarations_with_constants(module);
        for name in lent {
            self.constants.remove(&name);
        }
        result
    }

    fn type_declarations_with_constants(
        &mut self,
        module: &Module,
    ) -> Result<(), SemanticError> {
        for statement in &module.statements {
            let Statement::TypeDecl { name, fields, span } = statement else {
                continue;
            };
            let mut described = Vec::new();
            if self.udts.contains_key(canonical(name)) {
                return self.fail(format!("duplicate TYPE {name}"));
            }
            let mut offset = 0usize;
            let mut resolved = BTreeMap::new();
            for field in fields {
                let type_name = field.type_name.as_ref().expect("TYPE fields are typed");
                let field_type = if *type_name == TypeName::String {
                    if let Some(length) = &field.fixed_length {
                        let width = self.constant_integer(length)? as usize;
                        self.opaque_type(format!("string*{width}"), width)
                    } else {
                        STRING
                    }
                } else {
                    self.resolve_type(Some(type_name))?
                };
                let bounds = field
                    .bounds
                    .iter()
                    .map(|bound| {
                        let lower = bound
                            .lower
                            .as_ref()
                            .map(|value| self.constant_integer(value))
                            .transpose()?
                            .unwrap_or(self.option_base);
                        let upper = self.constant_integer(&bound.upper)?;
                        if upper < lower {
                            return self.fail(format!("invalid bound on {name}.{}", field.name));
                        }
                        Ok((lower, upper))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let mut extent = self.width(field_type);
                for (lower, upper) in &bounds {
                    if *upper < *lower {
                        return self.fail(format!("negative bound on {name}.{}", field.name));
                    }
                    extent = extent
                        .checked_mul((upper - lower + 1) as usize)
                        .ok_or_else(
                            || SemanticError {
                                message: format!("field {name}.{} is too large", field.name),
                            },
                        )?;
                }
                let stored_type = if bounds.is_empty() {
                    field_type
                } else {
                    self.array_type(format!("{name}.{}[]", field.name), field_type, bounds.clone(), extent)
                };
                if resolved.insert(canonical(&field.name).into(), Field { type_id: stored_type, offset }).is_some() {
                    return self.fail(format!("duplicate field {name}.{}", field.name));
                }
                described.push((field, field_type, offset, extent));
                offset += extent;
            }
            let type_id = self.opaque_type(name.clone(), offset);
            self.debug_structure(type_id, name, *span, &described, offset);
            self.udts.insert(canonical(name).into(), Udt { type_id, fields: resolved });
        }
        Ok(())
    }

    fn opaque_type(
        &mut self,
        name: String,
        width: usize,
    ) -> u32 {
        let id = self.next_type;
        self.next_type += 1;
        self.types.push(Type {
            id,
            name,
            kind: "opaque",
            width,
            signed: None,
            evaluation: "none",
            element: None,
            bounds: Vec::new(),
            address: "none",
        });
        id
    }

    fn pointer_type(
        &mut self,
        element: u32,
    ) -> u32 {
        self.addressed_pointer_type(element, "near", self.options.near())
    }

    fn whole_pointer_type(
        &mut self,
        element: u32,
    ) -> u32 {
        if self.options.one_space() {
            return self.pointer_type(element);
        }
        self.addressed_pointer_type(element, "huge", self.options.far())
    }

    fn far_pointer_type(
        &mut self,
        element: u32,
    ) -> u32 {
        if self.options.one_space() {
            return self.pointer_type(element);
        }
        self.addressed_pointer_type(element, "far", self.options.far())
    }

    fn addressed_pointer_type(
        &mut self,
        element: u32,
        address: &'static str,
        width: usize,
    ) -> u32 {
        if let Some(type_id) = self.pointer_types.get(&(element, address)) {
            return *type_id;
        }
        let id = self.next_type;
        self.next_type += 1;
        let name = format!("{address}*{}", self.name(element));
        self.types.push(Type {
            id,
            name,
            kind: "pointer",
            width,
            signed: None,
            evaluation: "none",
            element: Some(element),
            bounds: Vec::new(),
            address,
        });
        self.pointer_types.insert((element, address), id);
        id
    }

    fn array_type(
        &mut self,
        name: String,
        element: u32,
        bounds: Vec<(i64, i64)>,
        width: usize,
    ) -> u32 {
        let id = self.next_type;
        self.next_type += 1;
        self.types.push(Type {
            id,
            name,
            kind: "array",
            width,
            signed: None,
            evaluation: "none",
            element: Some(element),
            bounds,
            address: "near",
        });
        id
    }

    fn resolve_type(
        &self,
        type_name: Option<&TypeName>,
    ) -> Result<u32, SemanticError> {
        match type_name.unwrap_or(&TypeName::Single) {
            TypeName::Named(name) if name == "BYTE" && self.dialect.sized_integers() => Ok(SIGNED_BYTE),
            TypeName::Integral { .. } if !self.dialect.sized_integers() => {
                self.fail("SIGNED and UNSIGNED types need the quickr profile")
            }
            TypeName::Named(name) => self
                .udts
                .get(canonical(name))
                .map(|udt| udt.type_id)
                .or((*name == "ANY").then_some(ANY))
                .ok_or_else(|| SemanticError { message: format!("unknown TYPE {name}") }),
            other => type_id(Some(other)),
        }
    }

    fn named_type(
        &self,
        name: &str,
        explicit: Option<&TypeName>,
    ) -> Result<u32, SemanticError> {
        let inferred = suffix(name);
        if let Some(selected) = explicit.or(inferred.as_ref()) {
            return self.resolve_type(Some(selected));
        }
        let first = name
            .as_bytes()
            .first()
            .copied()
            .map(|one| one.to_ascii_uppercase())
            .filter(u8::is_ascii_alphabetic)
            .ok_or_else(|| SemanticError { message: format!("{name} has no initial letter for default typing") })?;
        Ok(self
            .default_changes
            .iter()
            .rev()
            .find(|(at, _)| *at <= self.position)
            .map_or(SINGLE, |(_, table)| table[(first - b'A') as usize]))
    }

    /// The scalar an unsuffixed name denotes here: an AS-declared one if
    /// it exists, otherwise the one its DEFtype names, e.g. `c` -> `C%`.
    fn variable_key(
        &self,
        name: &str,
    ) -> String {
        self.namespace_key(name, "")
    }

    /// Arrays are a namespace of their own: deedlines has both `g%` and
    /// `g%()`. The key is the scalar spelling marked `()`.
    fn array_key(
        &self,
        name: &str,
    ) -> String {
        self.namespace_key(name, "()")
    }

    fn namespace_key(
        &self,
        name: &str,
        marker: &str,
    ) -> String {
        let declared = format!("{name}{marker}");
        // `v&` names the variable `DIM v AS LONG` declared (BC: one variable);
        // a suffix of another type is a Duplicate definition,
        // refused where the name is looked up.
        if let Some(sign) = name.strip_suffix(['%', '&', '!', '#', '$', '@']).map(|base| &name[base.len()..]) {
            let base = format!("{}{marker}", canonical(name));
            if self.variables.get(&base).is_some_and(|one| type_suffix(one.element.unwrap_or(one.type_id)) == sign) {
                return base;
            }
        }
        if suffix(name).is_some() || self.variables.contains_key(&declared) {
            return declared;
        }
        let typed = self.typed_name(name).unwrap_or_else(|_| name.into());
        format!("{typed}{marker}")
    }

    fn declaration_key(
        &self,
        declaration: &Declaration,
    ) -> Result<String, SemanticError> {
        let name = self.typed_declaration(declaration)?.name;
        Ok(if declaration.array { format!("{name}()") } else { name })
    }

    fn typed_name(
        &self,
        name: &str,
    ) -> Result<String, SemanticError> {
        let type_id = self.named_type(name, None)?;
        // A DEFBYTE or DEFU* name has no suffix; mark its key with one no
        // source name can spell so it cannot meet an AS-declared namesake.
        let marker = match type_id {
            BYTE => "`byte",
            SIGNED_BYTE => "`sbyte",
            UNSIGNED_INTEGER => "`uint",
            UNSIGNED_LONG => "`ulng",
            other => type_suffix(other),
        };
        Ok(format!("{name}{marker}"))
    }

    /// A declaration without AS or suffix declares its DEFtype-named variable.
    fn typed_declaration(
        &self,
        declaration: &Declaration,
    ) -> Result<Declaration, SemanticError> {
        let mut typed = declaration.clone();
        if suffix(&declaration.name).is_none() && declaration.type_name.is_none() {
            typed.name = self.typed_name(&declaration.name)?;
        }
        Ok(typed)
    }

    fn record_default_types(
        &mut self,
        module: &Module,
    ) -> Result<(), SemanticError> {
        let mut directives = module
            .statements
            .iter()
            .chain(module.procedures.iter().flat_map(|one| one.body.iter()))
            .filter_map(|statement| match statement {
                Statement::DefType { type_name, ranges, span } => Some((source_position(*span), type_name, ranges)),
                _ => None,
            })
            .collect::<Vec<_>>();
        directives.sort_by_key(|(position, ..)| *position);
        let mut table = [SINGLE; 26];
        for (position, type_name, ranges) in directives {
            let selected = self.resolve_type(Some(type_name))?;
            for (first, last) in ranges {
                for letter in (*first as u8)..=(*last as u8) {
                    table[(letter - b'A') as usize] = selected;
                }
            }
            self.default_changes.push((position, table));
        }
        Ok(())
    }

    fn signatures(
        &mut self,
        module: &Module,
    ) -> Result<(), SemanticError> {
        for procedure in &module.procedures {
            self.position = source_position(procedure.span);
            let key = canonical(&procedure.name);
            let symbol = self.signatures.get(key).map(|one| one.symbol).unwrap_or(self.callables.len() as u32 + 1);
            let signature = Signature {
                symbol,
                parameters: procedure
                    .parameters
                    .iter()
                    .map(|parameter| {
                        Ok((
                            self.named_type(&parameter.declaration.name, parameter.declaration.type_name.as_ref())?,
                            parameter.by_value,
                            parameter.segmented,
                            parameter.declaration.array,
                        ))
                    })
                    .collect::<Result<Vec<_>, SemanticError>>()?,
                result: match procedure.kind {
                    ProcedureKind::Sub => None,
                    ProcedureKind::Function => Some(self.named_type(&procedure.name, procedure.result.as_ref())?),
                },
                callee: procedure.alias.clone().unwrap_or_else(|| procedure.name.clone()),
                cdecl: procedure.cdecl,
            };
            if let Some(previous) = self.signatures.get(key) {
                if !signatures_compatible(previous, &signature) {
                    return self.fail(format!("declaration and definition of {} do not agree", procedure.name));
                }
                if !procedure.declaration {
                    self.callables[(symbol - 1) as usize].defined = true;
                }
            } else {
                self.callables.push(Callable {
                    id: symbol,
                    name: signature.callee.clone(),
                    result_type: signature.result,
                    parameters: signature.parameters.clone(),
                    defined: !procedure.declaration,
                    symbol: link_name(procedure),
                });
                self.signatures.insert(key.into(), signature);
            }
        }
        Ok(())
    }

    /// Whether a procedure's array can live in its frame, as C's does: no
    /// B$DDIM and B$ERAS, near data, a descriptor of constants.
    ///
    /// The DIM must run once, at the top of the procedure, on the llrm
    /// runtime, in a program that is all in this module (`--whole-program`).
    /// Then no array's descriptor is resized behind its back: nothing REDIMs
    /// or ERASEs it here or through an array parameter.
    fn in_frame(
        &self,
        item: &Declaration,
    ) -> bool {
        let bytes = item.bounds.iter().try_fold(1usize, |total, one| {
            let low = one.lower.as_ref().map_or(Some(self.option_base), |bound| self.constant_integer(bound).ok())?;
            let high = self.constant_integer(&one.upper).ok()?;
            total.checked_mul(usize::try_from(high.checked_sub(low)?.checked_add(1)?).ok()?)
        });
        let width = match item.type_name.as_ref() {
            Some(TypeName::String) => return false,
            _ => self.named_type(&item.name, item.type_name.as_ref()).map(|one| self.width(one)),
        };
        self.options.frame_array_bytes > 0
            && self.options.whole_program
            && self.runtime == "llrm"
            && !item.dynamic
            && !self.resized_formals
            && !self.options.frame_deny.contains(&self.procedure_key)
            && !self.options.keep_far.contains(&array_key(&item.name))
            && !self.options.keep_far.contains(&format!("{}/{}", self.procedure_key, array_key(&item.name)))
            && self.declaring_depth == 0
            && !self.resized.contains(&array_key(&item.name))
            && self.constant_bounds(item)
            && matches!(
                (bytes, width),
                (Some(count), Ok(width)) if count.saturating_mul(width) <= self.options.frame_array_bytes
            )
    }

    fn declarations_in(
        &mut self,
        statements: &[Statement],
        storage: &'static str,
    ) -> Result<(), SemanticError> {
        for statement in statements {
            self.position = source_position(statement.span());
            match statement {
                Statement::Dim(items) | Statement::Common { declarations: items, .. } => {
                    for item in items {
                        // BC takes a COMMON that names what a DIM declared
                        // already as that declaration,
                        // a static array staying static (it calls no B$DDIM).
                        if matches!(statement, Statement::Common { .. })
                            && self.variables.contains_key(&self.declaration_key(item)?)
                        {
                            self.common_repeats.insert((item.span.line, item.span.start));
                            continue;
                        }
                        // A DIM of an array COMMON declared without bounds
                        // gives it its bounds (BC calls
                        // B$DDIM for it), as the first REDIM would.
                        if matches!(statement, Statement::Dim(_))
                            && item.array
                            && !item.bounds.is_empty()
                            && self.common_arrays.contains(&self.declaration_key(item)?)
                        {
                            let key = self.declaration_key(item)?;
                            if let Some(variable) = self.variables.get_mut(&key) {
                                variable.rank.get_or_insert(item.bounds.len());
                                if let (Some(place), Some(element)) = (variable.descriptor_place, variable.element) {
                                    let descriptor_type = self.places.iter().find(|p| p.id == place).map(|p| p.type_id);
                                    if let Some(descriptor_type) = descriptor_type {
                                        self.pending_allocations.insert(
                                            (self.position, key),
                                            (item.clone(), place, descriptor_type, element),
                                        );
                                    }
                                }
                            }
                            continue;
                        }
                        let each = item.name.strip_prefix(EACH);
                        let item = &Declaration { name: each.unwrap_or(&item.name).into(), ..item.clone() };
                        if each.is_some() && !self.each_declared.insert(self.declaration_key(item)?) {
                            let declared = self.variables[&self.declaration_key(item)?].type_id;
                            if declared != self.resolve_type(item.type_name.as_ref())? {
                                return self.fail(format!("{} is declared with another type", item.name));
                            }
                            continue;
                        }
                        if storage != "module" && !item.shared {
                            // An explicit procedure DIM shadows a module
                            // variable of the same name, STATIC or not:
                            // STATIC changes lifetime, not scope. Gorillas'
                            // module GOSUB creates INTEGER i, while
                            // DrawGorilla deliberately declares a local
                            // SINGLE i.
                            self.variables.remove(&self.declaration_key(item)?);
                        }
                        if storage == "local" && item.array {
                            // Microsoft documents every explicitly DIMmed
                            // array in a non-STATIC procedure as dynamic,
                            // regardless of the module's $STATIC default.
                            let mut dynamic = item.clone();
                            dynamic.dynamic = true;
                            self.frame_next = self.in_frame(item);
                            self.declare_as(&dynamic, storage)?;
                        } else {
                            self.declaring_common =
                                matches!(statement, Statement::Common { .. }) && storage == "module";
                            let declared = self.declare_as(item, storage);
                            self.declaring_common = false;
                            declared?;
                        }
                        if matches!(statement, Statement::Common { .. }) && item.array && item.bounds.is_empty() {
                            self.common_arrays.insert(self.declaration_key(item)?);
                        }
                    }
                }
                Statement::Static(items) => {
                    for item in items {
                        self.variables.remove(&self.declaration_key(item)?);
                        self.declare_as(item, "static")?;
                    }
                }
                Statement::Shared(items) => {
                    for item in items {
                        let key = self.declaration_key(item)?;
                        let Some(variable) = self.module_variables.get(&key) else {
                            return self.fail(format!("SHARED {} names no module variable", item.name));
                        };
                        self.variables.insert(key, variable.clone());
                    }
                }
                Statement::DefType { .. } | Statement::TypeDecl { .. } | Statement::OptionBase(_, _) => {}
                Statement::Redim(items) => {
                    for item in items {
                        if self.variables.contains_key(&self.declaration_key(item)?) {
                            continue;
                        }
                        // REDIM is itself a declaration in QB, including
                        // under OPTION EXPLICIT. Declare only the dynamic
                        // descriptor here; the statement later evaluates its
                        // actual bounds and calls RDIM.
                        let mut declaration = item.clone();
                        declaration.bounds.clear();
                        self.declare_as(&declaration, storage)?;
                        // Its first REDIM fixes its rank, as BC's does.
                        let key = self.declaration_key(item)?;
                        if let Some(variable) = self.variables.get_mut(&key) {
                            variable.rank = Some(item.bounds.len());
                        }
                    }
                }
                Statement::Const { name, value, .. } if self.string_constant(value).is_some() => {
                    let text = self.string_constant(value).unwrap_or_default();
                    if self.string_constants.insert(canonical(name).into(), text).is_some()
                        || self.constants.contains_key(canonical(name))
                        || self.variables.contains_key(&self.variable_key(name))
                    {
                        return self.fail(format!("duplicate declaration {name}"));
                    }
                }
                Statement::Const { name, value, .. } => {
                    let literal = self.constant(value)?;
                    if self.constants.insert(canonical(name).into(), literal).is_some()
                        || self.variables.contains_key(&self.variable_key(name))
                    {
                        return self.fail(format!("duplicate declaration {name}"));
                    }
                }
                Statement::For {
                    counter: Expr::Name(name, span),
                    start: Expr::Apply { name: each, arguments, .. },
                    body,
                    ..
                } if each == EACH && self.dialect.for_each() => {
                    if let ([iterable], false) =
                        (arguments.as_slice(), self.variables.contains_key(&self.variable_key(name)))
                    {
                        self.declare_each_item(name, iterable, *span, storage)?;
                    }
                    self.declaring_depth += 1;
                    let declared = self.declarations_in(body, storage);
                    self.declaring_depth -= 1;
                    declared?;
                }
                nested => {
                    for body in nested.bodies() {
                        self.declaring_depth += 1;
                        let declared = self.declarations_in(body, storage);
                        self.declaring_depth -= 1;
                        declared?;
                    }
                }
            }
        }
        Ok(())
    }

    /// `FOR x IN iterable` with `x` undeclared declares it with the
    /// type of the iterable's elements.
    fn declare_each_item(
        &mut self,
        name: &str,
        iterable: &Expr,
        span: Span,
        storage: &'static str,
    ) -> Result<(), SemanticError> {
        let (type_name, fixed_length) = if suffix(name).is_some() {
            (None, None)
        } else if let Some(array) = self.array_name(iterable) {
            let element = self.array(array)?.element.expect("an array has an element type");
            let (type_name, fixed_length) = self.element_type_name(element);
            (Some(type_name), fixed_length)
        } else if let Some((function, _)) = self.array_call(iterable) {
            let TypeName::Array(element) = &self.detached_results[canonical(function)] else {
                unreachable!("an array call")
            };
            (Some(element.as_ref().clone()), None)
        } else if let Some(arguments) = self.range_arguments(iterable) {
            // A LONG, unsigned or floating bound needs a LONG to count in.
            let wide = arguments
                .iter()
                .any(
                    |argument| matches!(
                        self.static_type(argument),
                        Some(LONG | UNSIGNED_INTEGER | UNSIGNED_LONG | SINGLE | DOUBLE)
                    ),
                );
            (Some(if wide { TypeName::Long } else { TypeName::Integer }), None)
        } else if self.string_syntax(iterable) {
            (Some(TypeName::String), None)
        } else {
            return self.fail(format!("FOR {name} IN: nothing here to iterate"));
        };
        self.each_declared.insert(self.variable_key(name));
        self.declare_as(
            &Declaration {
                name: name.into(),
                type_name,
                array: false,
                bounds: Vec::new(),
                fixed_length,
                shared: false,
                dynamic: false,
                volatile: false,
                span,
            },
            storage,
        )?;
        Ok(())
    }

    /// The type `expression` has, where it shows without evaluating it.
    fn static_type(
        &self,
        expression: &Expr,
    ) -> Option<u32> {
        match expression {
            Expr::Literal(Literal::Integer(_, type_name) | Literal::Real(_, type_name), _) => {
                type_id(Some(type_name)).ok()
            }
            Expr::Name(name, _) | Expr::Apply { name, .. } if self.place_syntax_type(expression).is_none() => {
                let signature = self.signatures.get(canonical(name))?;
                signature.result
            }
            Expr::Unary { operand, .. } => self.static_type(operand),
            Expr::Binary { op, left, right, .. } => {
                common_type(self.static_type(left)?, self.static_type(right)?, *op).ok()
            }
            other => self.place_syntax_type(other),
        }
    }

    /// A variable only procedures' SHARED statements name is still the
    /// module's: declare it there before the procedures are compiled.
    fn declare_procedure_shared(
        &mut self,
        module: &Module,
    ) -> Result<(), SemanticError> {
        for procedure in module.procedures.iter().filter(|one| !one.declaration) {
            for statement in &procedure.body {
                let Statement::Shared(items) = statement else {
                    continue;
                };
                self.position = source_position(statement.span());
                for item in items {
                    if !self.variables.contains_key(&self.declaration_key(item)?) {
                        self.declare_as(item, "module")?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Run a dynamic array's B$DDIM where its DIM statement executes, so its
    /// bounds read the values they have there.
    fn allocate(
        &mut self,
        item: &Declaration,
    ) -> Result<(), SemanticError> {
        let key = self.declaration_key(item)?;
        let Some((declaration, descriptor_place, descriptor_type, element)) =
            self.pending_allocations.remove(&(self.position, key))
        else {
            return Ok(());
        };
        let declaration = &declaration;
        let pointer_type = self.pointer_type(descriptor_type);
        let descriptor = self.value(pointer_type);
        self.emit("address", vec![descriptor], vec![Operand::Place(descriptor_place)]);
        let bounds = self.bounds(declaration)?;
        let stated = bounds.clone();
        let (operands, records) = self.dimensioned(bounds, element, descriptor);
        if let Some(&data) = self.frame_arrays.get(&descriptor_place) {
            self.describe_frame(descriptor, data, element, &records);
        } else {
            self.emit_runtime_call("B$DDIM", Vec::new(), operands);
        }
        self.holds(bounds::Held::Place(descriptor_place), Some(stated));
        self.tag_last(Tag::Allocate(Shape {
            frame: self.frame_arrays.contains_key(&descriptor_place),
            name: array_key(&declaration.name),
            descriptor,
            records,
            element,
        }));
        Ok(())
    }

    /// The bytes of the frame array `shape` allocates.
    pub(super) fn frame_bytes(
        &self,
        shape: &Shape,
    ) -> usize {
        let count: i64 = shape
            .records
            .iter()
            .map(|(lower, upper)| match (lower, upper) {
                (Operand::Constant(_, Number::Integer(lower)), Operand::Constant(_, Number::Integer(upper))) => {
                    upper - lower + 1
                }
                _ => 0,
            })
            .product();
        count.max(0) as usize * self.width(shape.element)
    }

    /// The frame object that holds the elements of the constant-bound array
    /// `declaration`, whose descriptor is `descriptor_place`.
    fn frame_data(
        &mut self,
        declaration: &Declaration,
        element: u32,
        descriptor_place: u32,
    ) -> Result<(), SemanticError> {
        let count = self
            .bounds(declaration)?
            .iter()
            .try_fold(
                1usize,
                |total, (lower, upper)| {
                    let (Operand::Constant(_, Number::Integer(lower)), Operand::Constant(_, Number::Integer(upper))) =
                        (lower, upper)
                    else {
                        return None;
                    };
                    total.checked_mul(usize::try_from(upper - lower + 1).ok()?)
                },
            );
        let Some(extent) = count.map(|count| count * self.width(element)) else {
            return self.fail(format!("{}: a frame array has constant bounds", declaration.name));
        };
        let type_id = self.opaque_type(format!("{} elements", declaration.name), extent);
        if self.beyond_segment(self.data_offset + extent) {
            return self.fail(format!(
                "{} does not fit: the near data segment (DGROUP, {} KiB) is full",
                declaration.name,
                self.segment_kib()
            ));
        }
        let place = self.next_place;
        self.next_place += 1;
        self.places.push(Place {
            volatile: false,
            id: place,
            name: format!("{}$frame", declaration.name),
            type_id,
            offset: self.place_offset("local", extent),
            extent,
            storage: "local",
            symbol: 0,
        });
        self.data_offset += extent;
        self.frame_arrays.insert(descriptor_place, place);
        Ok(())
    }

    /// What B$DDIM would store in `descriptor` for an array of constant
    /// `records` whose elements are the frame object `data`: the elements are
    /// zero already (every local is, at entry), and nothing frees them.
    /// FADF_STATIC says the runtime does not own them.
    fn describe_frame(
        &mut self,
        descriptor: u32,
        data: u32,
        element: u32,
        records: &[(Operand, Operand)],
    ) {
        let layout = self.ad();
        let word = self.word_type();
        let constant = |value: i64| Operand::Constant(word, Number::Integer(value));
        let integer = |operand: &Operand| match operand {
            Operand::Constant(_, Number::Integer(value)) => *value,
            _ => unreachable!("a frame array has constant bounds"),
        };
        let store = |this: &mut Self, offset: usize, type_id: u32, value: Operand| {
            let target = Operand::Indirect { base: descriptor, offset, type_id, volatile: false, inbounds: false };
            this.emit("store", Vec::new(), vec![target, value]);
        };
        store(self, layout.rank, BYTE, Operand::Constant(BYTE, Number::Integer(records.len() as i64)));
        store(self, layout.features, BYTE, Operand::Constant(BYTE, Number::Integer(0x40)));
        store(self, layout.element, word, constant(self.width(element) as i64));
        let mut lower_linear = 0;
        for (record, (lower, upper)) in records.iter().enumerate() {
            let (lower, upper) = (integer(lower), integer(upper));
            store(self, layout.count(record), word, constant(upper - lower + 1));
            store(self, layout.lower(record), word, constant(lower));
            lower_linear = if record == 0 { lower } else { lower_linear * (upper - lower + 1) + lower };
        }
        let near_type = self.pointer_type(VOID);
        let near = self.value(near_type);
        self.emit("address", vec![near], vec![Operand::Place(data)]);
        let far = self.far_address(Operand::Place(data), VOID);
        let offset = self.value(INTEGER);
        self.emit("pointer_offset", vec![offset], vec![Operand::Value(far)]);
        let segment = self.value(INTEGER);
        self.emit("pointer_segment", vec![segment], vec![Operand::Value(far)]);
        store(self, layout.data, INTEGER, Operand::Value(offset));
        if let Some(selector) = layout.selector {
            store(self, selector, INTEGER, Operand::Value(segment));
        }
        // As the static descriptor: the data address less the lower bounds'
        // elements, a near pointer so that element access folds to the frame.
        let origin = self.value(near_type);
        let bias = -lower_linear * self.width(element) as i64;
        self.emit(
            "ptr_offset",
            vec![origin],
            vec![Operand::Value(near), Operand::Constant(INTEGER, Number::Integer(bias))],
        );
        store(self, layout.origin, near_type, Operand::Value(origin));
    }

    /// BC runs the DIM of a scalar the program already used: it stores the
    /// type's zero where the DIM stands. A DIM that is the name's first sight
    /// allocates and emits nothing, so one in a loop does not clear it again.
    fn rezero(
        &mut self,
        item: &Declaration,
    ) -> Result<(), SemanticError> {
        if item.array {
            return Ok(());
        }
        let each = item.name.strip_prefix(EACH);
        let item = Declaration { name: each.unwrap_or(&item.name).into(), ..item.clone() };
        let key = self.declaration_key(&item)?;
        if !self.seen.contains(&key) {
            return Ok(());
        }
        let Some(variable) = self.variables.get(&key).cloned() else { return Ok(()) };
        let span = item.span;
        let target = Expr::Name(item.name.clone(), span);
        if variable.type_id == STRING {
            let zero = Expr::Literal(Literal::String(String::new()), span);
            return self.statement_list(&[Statement::Assign { target, value: zero, span }]);
        }
        if integral(variable.type_id) || matches!(variable.type_id, SINGLE | DOUBLE) {
            let zero = Expr::Literal(Literal::Integer(0, TypeName::Integer), span);
            return self.statement_list(&[Statement::Assign { target, value: zero, span }]);
        }
        // a record or fixed-length string has no use before its DIM
        Ok(())
    }

    /// B$DDIM's or B$RDIM's operands for `bounds`, and the bounds in
    /// descriptor record order. The runtime fills record 0 from the pair
    /// pushed last.
    fn dimensioned(
        &self,
        bounds: Vec<(Operand, Operand)>,
        element: u32,
        descriptor: u32,
    ) -> (Vec<Operand>, Vec<(Operand, Operand)>) {
        let rank = bounds.len() as i64;
        let records = self.descriptor_records(&bounds);
        let mut operands: Vec<Operand> =
            records.iter().rev().flat_map(|(lower, upper)| [lower.clone(), upper.clone()]).collect();
        let allocation = if element == STRING {
            0x8000
        } else if self.options.huge_arrays {
            0x0200
        } else {
            0x0100
        };
        operands.extend([
            Operand::Constant(INTEGER, Number::Integer(self.width(element) as i64)),
            Operand::Constant(INTEGER, Number::Integer(rank | allocation)),
            Operand::Value(descriptor),
        ]);
        (operands, records)
    }

    /// The source dimension each descriptor record holds, record 0 first.
    /// Record 0 is the slowest-varying dimension: the last in column-major
    /// order, the first under /R. B$DDIM, B$HARY and the adjusted offset at
    /// +0Ah all run records in this order; LBOUND counts back from the rank.
    fn record_dimensions(
        &self,
        rank: usize,
    ) -> Vec<usize> {
        if self.options.row_major { (0..rank).collect() } else { (0..rank).rev().collect() }
    }

    /// Per-dimension `bounds` in descriptor record order.
    fn descriptor_records<T: Clone>(
        &self,
        bounds: &[T],
    ) -> Vec<T> {
        self.record_dimensions(bounds.len()).into_iter().map(|dimension| bounds[dimension].clone()).collect()
    }

    /// BC allocates a static array whose bound is a LONG constant (`a(32000&)`)
    /// in far memory when the program starts, as a $DYNAMIC one is, and
    /// keeps the rest in DGROUP (probed: `a(100&)` leaves BC_DATA at its
    /// descriptor, `a(30000)` puts 60,002 bytes in it). Such an array is
    /// made as a $DYNAMIC one: a B$DDIM where its DIM stands. Only where
    /// DGROUP is a segment.
    fn spills_to_far(
        &mut self,
        declaration: &Declaration,
        element: u32,
    ) -> Result<bool, SemanticError> {
        if !declaration.array || declaration.bounds.is_empty() || declaration.dynamic || element == STRING {
            return Ok(false);
        }
        if self.options.segment_bytes.is_none() {
            return Ok(false);
        }
        for one in &declaration.bounds {
            for bound in one.lower.iter().chain(std::iter::once(&one.upper)) {
                if self.constant(bound).is_ok_and(|(type_id, _)| type_id == LONG) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    fn declare_as(
        &mut self,
        declaration: &Declaration,
        storage: &'static str,
    ) -> Result<u32, SemanticError> {
        if loop_keyword(self.dialect, &declaration.name) {
            return self.fail(format!("{} is reserved", declaration.name));
        }
        self.refuse_keyword(&declaration.name)?;
        let key = self.declaration_key(declaration)?;
        let (source, span) = (declaration.name.clone(), declaration.span);
        if storage == "module" && declaration.shared {
            self.shared_keys.insert(key.clone());
        }
        let declaration = &self.typed_declaration(declaration)?;
        if self.variables.contains_key(&key) || self.constants.contains_key(canonical(&declaration.name)) {
            return self.fail(format!("duplicate declaration {}", declaration.name));
        }
        let inferred = suffix(&declaration.name);
        let selected = declaration.type_name.as_ref().or(inferred.as_ref());
        let element = if matches!(selected, Some(TypeName::String)) {
            if let Some(length) = &declaration.fixed_length {
                let width = self.constant_integer(length)?;
                if width <= 0 {
                    return self.fail("fixed-length string width must be positive");
                }
                self.opaque_type(format!("string*{width}"), width as usize)
            } else {
                STRING
            }
        } else {
            self.named_type(&declaration.name, declaration.type_name.as_ref())?
        };
        let module_symbol = self.basic_global_name(&declaration.name, selected, element);
        let framed = std::mem::take(&mut self.frame_next);
        let spills = storage == "module" && self.spills_to_far(declaration, element)?;
        let runtime_bounds = declaration.array
            && !declaration.bounds.is_empty()
            && storage != "static"
            && (element == STRING || declaration.dynamic || spills || !self.constant_bounds(declaration));
        let bounds = if runtime_bounds {
            Vec::new()
        } else {
            declaration
                .bounds
                .iter()
                .map(|one| {
                    let lower = one
                        .lower
                        .as_ref()
                        .map(|value| self.constant_integer(value))
                        .transpose()?
                        .unwrap_or(self.option_base);
                    let upper = self.constant_integer(&one.upper)?;
                    if upper < lower {
                        return self.fail("array upper bound is below its lower bound");
                    }
                    Ok((lower, upper))
                })
                .collect::<Result<Vec<_>, _>>()?
        };
        if runtime_bounds {
            // Variable-length STRING elements are always managed. $DYNAMIC
            // makes the same runtime-owned representation apply to every
            // bounded array. BC creates it with B$DDIM, leaving a mutable
            // descriptor that a later REDIM may legally replace.
            let descriptor_type =
                self.opaque_type(format!("{} descriptor", declaration.name), self.ad().bytes(declaration.bounds.len()));
            let descriptor_extent = self.width(descriptor_type);
            let (descriptor_offset, descriptor_symbol) = if storage == "module" {
                (0, self.module_data(module_symbol.clone(), descriptor_extent, 1))
            } else {
                (
                    self.place_offset(storage, descriptor_extent),
                    if matches!(storage, "local" | "parameter") { 0 } else { 1 },
                )
            };
            if declaration.volatile {
                return self.fail(format!("{}: VOLATILE is not supported on a dynamic array", declaration.name));
            }
            let descriptor_place = self.next_place;
            self.next_place += 1;
            self.places.push(Place {
                volatile: false,
                id: descriptor_place,
                name: format!("{}$descriptor", declaration.name),
                type_id: descriptor_type,
                offset: descriptor_offset,
                extent: descriptor_extent,
                storage,
                symbol: descriptor_symbol,
            });
            self.debug_held(debug::Held::Place(descriptor_place), &source, span, element, descriptor_extent);
            if matches!(storage, "local" | "parameter") {
                self.data_offset += descriptor_extent;
            }
            if framed && storage == "local" {
                self.frame_data(declaration, element, descriptor_place)?;
            }
            self.pending_allocations.insert(
                (self.position, key.clone()),
                (declaration.clone(), descriptor_place, descriptor_type, element),
            );
            self.variables.insert(
                key.clone(),
                Variable {
                    volatile: false,
                    place: 0,
                    type_id: element,
                    element: Some(element),
                    bounds: Vec::new(),
                    rank: Some(declaration.bounds.len()),
                    indirect: None,
                    descriptor: None,
                    descriptor_place: Some(descriptor_place),
                    // STRING arrays are a near run of four-byte string
                    // descriptors. Numeric/UDT dynamic arrays are huge:
                    // Microsoft AD+2 supplies the allocation selector and
                    // AD+0Ah its offset. Treating these as DGROUP wrote the
                    // first corpus module record through selector zero/DGROUP.
                    descriptor_data: if element == STRING || self.frame_arrays.contains_key(&descriptor_place) {
                        "near"
                    } else if self.options.huge_arrays {
                        "split_huge"
                    } else {
                        "split_far"
                    },
                },
            );
            return Ok(0);
        }
        if declaration.array && bounds.is_empty() {
            let descriptor_type =
                self.opaque_type(format!("{} descriptor", declaration.name), self.ad().bytes(UNSPECIFIED_ARRAY_RANK));
            let descriptor_extent = self.width(descriptor_type);
            let (descriptor_offset, descriptor_symbol) = if storage == "module" {
                (0, self.module_data(module_symbol.clone(), descriptor_extent, 1))
            } else {
                (
                    self.place_offset(storage, descriptor_extent),
                    if matches!(storage, "local" | "parameter") { 0 } else { 1 },
                )
            };
            if declaration.volatile {
                return self.fail(format!("{}: VOLATILE is not supported on a dynamic array", declaration.name));
            }
            let descriptor_place = self.next_place;
            self.next_place += 1;
            self.places.push(Place {
                volatile: false,
                id: descriptor_place,
                name: format!("{}$descriptor", declaration.name),
                type_id: descriptor_type,
                offset: descriptor_offset,
                extent: descriptor_extent,
                storage,
                symbol: descriptor_symbol,
            });
            self.debug_held(debug::Held::Place(descriptor_place), &source, span, element, descriptor_extent);
            if matches!(storage, "local" | "parameter") {
                self.data_offset += descriptor_extent;
            }
            if matches!(storage, "local" | "parameter") && self.beyond_segment(self.data_offset) {
                return self.fail(format!(
                    "{} descriptor does not fit: the near data segment (DGROUP, {} KiB) is full",
                    declaration.name,
                    self.segment_kib()
                ));
            }
            self.variables.insert(
                key.clone(),
                Variable {
                    volatile: false,
                    place: 0,
                    type_id: element,
                    element: Some(element),
                    bounds,
                    rank: None,
                    indirect: None,
                    descriptor: None,
                    descriptor_place: Some(descriptor_place),
                    descriptor_data: if element == STRING {
                        "near"
                    } else if self.options.huge_arrays {
                        "split_huge"
                    } else {
                        "split_far"
                    },
                },
            );
            return Ok(0);
        }
        let (type_id, extent, array_element) = if bounds.is_empty() {
            (element, self.width(element), None)
        } else {
            let count = bounds
                .iter()
                .try_fold(
                    1usize,
                    |total, (low, high)| total
                        .checked_mul((high - low + 1) as usize)
                        .ok_or_else(|| SemanticError { message: format!("{} is too large", declaration.name) }),
                )?;
            let extent = count
                .checked_mul(self.width(element))
                .ok_or_else(|| SemanticError { message: format!("{} is too large", declaration.name) })?;
            let id = self.array_type(format!("{}[]", declaration.name), element, bounds.clone(), extent);
            (id, extent, Some(element))
        };
        if storage == "static" && self.beyond_segment(extent)
            || storage != "static" && self.beyond_segment(self.data_offset + extent)
        {
            return self.fail(format!(
                "{} does not fit: the near data segment (DGROUP, {} KiB) is full",
                declaration.name,
                self.segment_kib()
            ));
        }
        // A word array lies at an even offset, so no element read crosses
        // offset FFFFh: its loads may run where the program would not.
        let align = if array_element.is_some_and(|element| self.width(element) % 2 == 0) { 2 } else { 1 };
        let (place_offset, place_symbol) = if storage == "static" {
            let symbol = self.next_data;
            self.next_data += 1;
            self.data.push(DataObject {
                align,
                id: symbol,
                name: format!("{}$static", declaration.name),
                bytes: vec![0; extent],
                readonly: false,
                relocations: Vec::new(),
                linkage: "internal",
                address: "near",
                common: self.declaring_common,
            });
            (0, symbol)
        } else if storage == "module" {
            (0, self.module_data(module_symbol, extent, align))
        } else {
            (self.place_offset(storage, extent), if matches!(storage, "local" | "parameter") { 0 } else { 1 })
        };
        // A number's cells are typed as clang types a C array of it, so the
        // pin's alignment of globals (`getGVAlignment`) sees its element.
        if matches!(storage, "static" | "module")
            && !self.declaring_common
            && matches!(element, INTEGER | LONG | SINGLE | DOUBLE | CURRENCY)
        {
            self.data_elements.insert(place_symbol, element);
        }
        let place = self.next_place;
        self.next_place += 1;
        self.places.push(Place {
            volatile: false,
            id: place,
            name: declaration.name.clone(),
            type_id,
            offset: place_offset,
            extent,
            storage,
            symbol: place_symbol,
        });
        if matches!(storage, "local" | "parameter") {
            self.data_offset += extent;
        }
        if array_element.is_none() {
            let held = if storage == "module" {
                debug::Held::Data(place_symbol, place_offset)
            } else {
                debug::Held::Place(place)
            };
            self.debug_held(held, &source, span, type_id, 0);
        }
        let descriptor_place = if array_element.is_some() {
            let descriptor_type =
                self.opaque_type(format!("{} descriptor", declaration.name), self.ad().bytes(bounds.len()));
            let descriptor_extent = self.width(descriptor_type);
            let local_descriptor = matches!(storage, "local" | "parameter");
            let (descriptor_offset, descriptor_storage, descriptor_symbol) = if local_descriptor {
                (self.place_offset(storage, descriptor_extent), storage, 0)
            } else {
                let symbol = self.static_array_descriptor(
                    &declaration.name,
                    place_symbol,
                    place_offset as usize,
                    self.width(element),
                    &bounds,
                );
                (0, "static", symbol)
            };
            let descriptor = self.next_place;
            self.next_place += 1;
            self.places.push(Place {
                volatile: false,
                id: descriptor,
                name: format!("{}$descriptor", declaration.name),
                type_id: descriptor_type,
                offset: descriptor_offset,
                extent: descriptor_extent,
                storage: descriptor_storage,
                symbol: descriptor_symbol,
            });
            self.debug_held(debug::Held::Place(descriptor), &source, span, element, descriptor_extent);
            if local_descriptor {
                self.data_offset += descriptor_extent;
            } else {
                let constant = |value: i64| Operand::Constant(INTEGER, Number::Integer(value));
                let records = self.descriptor_records(&bounds);
                self.static_shapes
                    .insert(descriptor, records.iter().map(|(low, high)| (constant(*low), constant(*high))).collect());
            }
            if self.beyond_segment(self.data_offset) {
                return self.fail(format!(
                    "{} descriptor does not fit: the near data segment (DGROUP, {} KiB) is full",
                    declaration.name,
                    self.segment_kib()
                ));
            }
            Some(descriptor)
        } else {
            None
        };
        if declaration.volatile {
            if let Some(one) = self.places.iter_mut().find(|one| one.id == place) {
                one.volatile = true;
            }
        }
        self.variables.insert(
            key,
            Variable {
                volatile: declaration.volatile,
                place,
                type_id,
                element: array_element,
                rank: array_element.map(|_| bounds.len()).filter(|&rank| rank > 0),
                bounds,
                indirect: None,
                descriptor: None,
                descriptor_place,
                descriptor_data: "none",
            },
        );
        Ok(place)
    }

    fn reserve_module_data(
        &mut self,
        storage: &str,
    ) {
        if !matches!(storage, "local" | "parameter") {
            self.data[0].bytes.resize(self.data_offset, 0);
        }
    }

    fn module_data(
        &mut self,
        name: String,
        extent: usize,
        align: u32,
    ) -> u32 {
        let symbol = self.next_module_data;
        self.next_module_data += 1;
        self.data.push(DataObject {
            align,
            id: symbol,
            name,
            bytes: vec![0; extent],
            readonly: false,
            relocations: Vec::new(),
            linkage: "internal",
            address: "near",
            common: self.declaring_common,
        });
        if let Some(table) = self.clear_table {
            self.clear_row(table, symbol, extent);
        }
        symbol
    }

    /// One row of the CLEAR table: the address of module variable `symbol` and
    /// its bytes. The table is a count after a main-module flag, then the
    /// rows, each two words of the target's.
    fn clear_row(
        &mut self,
        table: u32,
        symbol: u32,
        extent: usize,
    ) {
        let word = self.options.near();
        let index = self.data.iter().position(|object| object.id == table).expect("the CLEAR table exists");
        let object = &mut self.data[index];
        let at = object.bytes.len();
        object.bytes.resize(at + 2 * word, 0);
        object.bytes[at + word..at + 2 * word].copy_from_slice(&(extent as u64).to_le_bytes()[..word]);
        object.relocations.push(DataRelocation { at, target: symbol, addend: 0, address: "near" });
        let count = (at - 2 * word) / (2 * word) + 1;
        object.bytes[word..2 * word].copy_from_slice(&(count as u64).to_le_bytes()[..word]);
    }

    /// The address of the CLEAR table of the main module (one with the module
    /// variables so far and those declared after), or of the object that
    /// says a procedure CLEARs.
    fn clear_table_address(&mut self) -> u32 {
        let main = self.implicit_storage == "module";
        let existing = if main { self.clear_table } else { self.clear_procedure };
        let symbol = existing.unwrap_or_else(|| {
            let word = self.options.near();
            let symbol = self.next_data;
            self.next_data += 1;
            let mut bytes = vec![0; 2 * word];
            bytes[..word].copy_from_slice(&u64::from(main).to_le_bytes()[..word]);
            self.data.push(DataObject {
                align: word as u32,
                id: symbol,
                name: if main { "$clearTable".into() } else { "$clearProcedure".into() },
                bytes,
                readonly: true,
                relocations: Vec::new(),
                linkage: "internal",
                address: "near",
                common: false,
            });
            if main {
                self.clear_table = Some(symbol);
                let rows: Vec<(u32, usize)> = self
                    .data
                    .iter()
                    .filter(|object| object.id >= 1_000_000 && object.id < self.next_module_data)
                    .map(|object| (object.id, object.bytes.len()))
                    .collect();
                for (id, extent) in rows {
                    self.clear_row(symbol, id, extent);
                }
            } else {
                self.clear_procedure = Some(symbol);
            }
            symbol
        });
        let place = self.next_place;
        self.next_place += 1;
        self.places.push(Place {
            volatile: false,
            id: place,
            name: format!("$clear{symbol}"),
            type_id: BYTE,
            offset: 0,
            extent: 2 * self.options.near(),
            storage: "static",
            symbol,
        });
        // The runtime's `ClearTable *` is a near pointer (one register); where
        // there is one address space it is the whole address.
        let pointer_type = self.pointer_type(BYTE);
        let address = self.value(pointer_type);
        self.emit("address", vec![address], vec![Operand::Place(place)]);
        address
    }

    fn basic_global_name(
        &self,
        name: &str,
        declared: Option<&TypeName>,
        type_id: u32,
    ) -> String {
        if suffix(name).is_some() {
            return name.to_ascii_uppercase();
        }
        let suffix = match declared {
            Some(TypeName::Integer) => "%",
            Some(TypeName::Long) => "&",
            Some(TypeName::Single) => "!",
            Some(TypeName::Double) => "#",
            Some(TypeName::String) => "$",
            Some(TypeName::Currency) => "@",
            Some(TypeName::Named(_) | TypeName::Integral { .. } | TypeName::Tuple(_) | TypeName::Array(_)) => "",
            None => type_suffix(type_id),
        };
        format!("{}{suffix}", name.to_ascii_uppercase())
    }

    fn static_array_descriptor(
        &mut self,
        name: &str,
        data_symbol: u32,
        data_offset: usize,
        element_width: usize,
        bounds: &[(i64, i64)],
    ) -> u32 {
        // Microsoft ARRAY.INC's AD layout is part of the public BASIC ABI.
        // BASIC startup clears BC_DATA, so BC puts the immutable descriptor
        // in BC_CN and points it at the mutable array storage in BC_DATA.
        // FADF_STATIC says that storage is not runtime-owned.
        let symbol = self.next_data;
        self.next_data += 1;
        let layout = self.ad();
        let mut bytes = vec![0; layout.bytes(bounds.len())];
        bytes[layout.rank] = bounds.len() as u8;
        bytes[layout.features] = 0x40;

        let word = layout.word;
        bytes[layout.element..layout.element + word].copy_from_slice(&(element_width as u64).to_le_bytes()[..word]);
        // Q45A05's QB 4.5 BC_CN bytes are 03 00 01 00 then
        // 02 00 01 00 for source bounds (1 TO 2, 1 TO 3); BC /R stores
        // 02 00 01 00 first.
        let records = self.descriptor_records(bounds);
        for (record, (low, high)) in records.iter().enumerate() {
            let count = (high - low + 1) as u64;
            bytes[layout.count(record)..layout.count(record) + word].copy_from_slice(&count.to_le_bytes()[..word]);
            bytes[layout.lower(record)..layout.lower(record) + word]
                .copy_from_slice(&(*low as i64 as u64).to_le_bytes()[..word]);
        }
        // B$DDIM's bias: the element number of the lower bounds.
        let mut lower_linear = None;
        for (lower, upper) in &records {
            lower_linear = Some(match lower_linear {
                Some(previous) => previous * (upper - lower + 1) + lower,
                None => *lower,
            });
        }
        let lower_bias = lower_linear.unwrap_or(0) * element_width as i64;
        let adjusted_offset = data_offset as i64 - lower_bias;
        self.data.push(DataObject {
            align: 1,
            id: symbol,
            name: format!("{name}$descriptor"),
            bytes,
            readonly: true,
            relocations: vec![
                // A whole pointer where the target has one space, else an
                // offset and a selector.
                DataRelocation {
                    at: layout.data,
                    target: data_symbol,
                    addend: data_offset as isize,
                    address: if self.options.one_space() { "near" } else { "far" },
                },
                // AD_oAdjusted is biased so generic array code can add source
                // subscripts directly. QB's one-based six-byte DYNARR record
                // has data at +6 but AD_oAdjusted at +0; TOUCH adds 1*6.
                DataRelocation {
                    at: layout.origin,
                    target: data_symbol,
                    addend: adjusted_offset as isize,
                    address: "near",
                },
            ],
            linkage: "internal",
            address: "near",
            common: false,
        });
        symbol
    }

    fn place_offset(
        &self,
        storage: &str,
        extent: usize,
    ) -> isize {
        if matches!(storage, "local" | "parameter") {
            -((self.data_offset + extent) as isize)
        } else {
            self.data_offset as isize
        }
    }

    fn reserve_labels(
        &mut self,
        statements: &[Statement],
    ) -> Result<(), SemanticError> {
        for statement in statements {
            match statement {
                Statement::Label(name, _) => {
                    let block = self.new_block();
                    if self.labels.insert(name.clone(), block).is_some() {
                        return self.fail(format!("duplicate label {name}"));
                    }
                }
                Statement::If { then_branch, else_branch, .. } => {
                    self.reserve_labels(then_branch)?;
                    self.reserve_labels(else_branch)?;
                }
                Statement::For { body, .. } => self.reserve_labels(body)?,
                Statement::While { body, .. } | Statement::Do { body, .. } => self.reserve_labels(body)?,
                Statement::Select { arms, otherwise, .. } => {
                    for (_, body) in arms {
                        self.reserve_labels(body)?;
                    }
                    self.reserve_labels(otherwise)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn reserve_data_labels(
        &mut self,
        statements: &[Statement],
        offset: &mut usize,
    ) -> Result<(), SemanticError> {
        for statement in statements {
            match statement {
                Statement::Label(name, _) => {
                    self.data_labels.insert(canonical(name).into(), *offset);
                }
                Statement::Data { .. } => {
                    *offset += 1;
                }
                Statement::If { then_branch, else_branch, .. } => {
                    self.reserve_data_labels(then_branch, offset)?;
                    self.reserve_data_labels(else_branch, offset)?;
                }
                Statement::For { body, .. } | Statement::While { body, .. } | Statement::Do { body, .. } => {
                    self.reserve_data_labels(body, offset)?
                }
                Statement::Select { arms, otherwise, .. } => {
                    for (_, body) in arms {
                        self.reserve_data_labels(body, offset)?;
                    }
                    self.reserve_data_labels(otherwise, offset)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn statements(
        &mut self,
        module: &Module,
    ) -> Result<(), SemanticError> {
        self.handles_errors = handles_errors(&module.statements);
        // The llrm runtime has one math pack for the digits of a number; PDS
        // 7.1's is not QB 4.5's, and the Microsoft runtimes bring their own.
        if self.runtime == "llrm" && self.dialect == Dialect::Pds71 {
            self.emit_runtime_call("B$LMPK", Vec::new(), vec![Operand::Constant(INTEGER, Number::Integer(1))]);
        }
        self.statement_list(&module.statements)
    }

    /// The body's end, END SUB's or the module's, where RESUME NEXT after
    /// the last statement continues.
    fn end_statement(&mut self) {
        if self.handles_errors || self.module_handled {
            let line = self.pending_numeric_line.unwrap_or(0);
            self.begin_resumable_statement(line);
        }
    }

    fn begin_resumable_statement(
        &mut self,
        line: u16,
    ) {
        if !self.blocks[self.current_block].instructions.is_empty()
            || self.blocks[self.current_block].terminator.is_some()
        {
            let block = self.new_block();
            self.jump_if_open(block);
            self.select_block(block);
        }
        let block = self.blocks[self.current_block].id;
        let instruction = self.next_instruction;
        if self.statement_entries.last() != Some(&(block, instruction, line)) {
            self.statement_entries.push((block, instruction, line));
        }
    }

    fn statement_list(
        &mut self,
        statements: &[Statement],
    ) -> Result<(), SemanticError> {
        for statement in statements {
            self.current_source_line = statement.span().line;
            self.position = source_position(statement.span());
            // DIM is a statement: a dynamic array's allocates, and may raise.
            let metadata_only = matches!(
                statement,
                Statement::Static(_)
                    | Statement::Shared(_)
                    | Statement::DefType { .. }
                    | Statement::TypeDecl { .. }
                    | Statement::Const { .. }
                    | Statement::Comment(_)
                    | Statement::OptionExplicit(_)
                    | Statement::OptionBase(_, _)
                    | Statement::Data { .. }
                    | Statement::Label(_, _)
            );
            if (self.handles_errors || self.module_handled) && !metadata_only {
                // A numbered BASIC line remains the active ERL value for
                // every following statement until another numeric label.
                // PDS 7.1 BC emits that number on every statement-table row;
                // consuming it here made ERROR 53 followed by an unnumbered
                // handler report ERL 0 through B$FERL.
                let line = self.pending_numeric_line.unwrap_or(0);
                self.numbered_lines.insert(self.current_source_line, line);
                self.begin_resumable_statement(line);
            }
            match statement {
                Statement::OnErrorResumeNext { local, .. } => {
                    // PDS 7.1 BC registers 0FFFEh for the handler. Here it is
                    // an ON ERROR whose handler is just
                    // RESUME NEXT, so the resume switch an explicit handler has
                    // serves it.
                    let here = self.blocks[self.current_block].id;
                    let handler = self.new_block();
                    self.select_block(handler);
                    self.emit_runtime_call("B$RESN", Vec::new(), Vec::new());
                    self.terminate("unreachable", Vec::new(), Vec::new())?;
                    self.select_block(here);
                    self.register_error_handler(handler, *local);
                }
                Statement::Dim(items) | Statement::Common { declarations: items, .. } => {
                    for item in items {
                        if self.common_repeats.contains(&(item.span.line, item.span.start)) {
                            continue;
                        }
                        self.allocate(item)?;
                        self.rezero(item)?;
                    }
                }
                Statement::Static(_)
                | Statement::Shared(_)
                | Statement::DefType { .. }
                | Statement::TypeDecl { .. }
                | Statement::Const { .. }
                | Statement::Comment(_)
                | Statement::OptionExplicit(_)
                | Statement::OptionBase(_, _) => {}
                Statement::Redim(items) => {
                    for item in items {
                        self.redim(item, false)?;
                    }
                }
                Statement::RedimPreserve(items) => {
                    for item in items {
                        self.redim(item, true)?;
                    }
                }
                Statement::Erase(items) => {
                    for item in items {
                        let name = match item {
                            Expr::Name(name, _) => name,
                            Expr::Apply { name, arguments, .. } if arguments.is_empty() => name,
                            _ => return self.fail("ERASE requires bare array names"),
                        };
                        let variable = self.array(name)?;
                        if variable.descriptor.is_none() && variable.descriptor_place.is_none() {
                            return self
                                .fail(format!("static-array ERASE for {name} requires native zero-fill lowering"));
                        }
                        let descriptor = self.descriptor_pointer(&variable)?;
                        self.emit_runtime_call("B$ERAS", Vec::new(), vec![Operand::Value(descriptor)]);
                        if let Some(held) = bounds::Held::of(&variable) {
                            self.holds(held, None);
                        }
                        self.tag_last(Tag::Release { descriptor });
                    }
                }
                Statement::Assign { target: Expr::Apply { name, arguments, .. }, value, span } if name == TUPLE => {
                    self.tuple_assignment(arguments, value, *span)?
                }
                Statement::Assign { target: Expr::Apply { name, arguments, .. }, value, span }
                    if arguments.is_empty() && self.dialect.array_values() && self.array(name).is_ok() =>
                {
                    self.array_assignment(name, value, *span)?
                }
                Statement::Assign { target: Expr::Slice { base, start, end, step, .. }, value, span } => {
                    // `s(a:b) = v` is `s = s(:a) + v + s(b:)`, and an
                    // extended slice's characters replaced one for one.
                    let base = self.stable_target(base)?;
                    let spliced = slice_call("SPLICE$", &base, start, end, step, vec![value.clone()], *span);
                    self.statement_list(&[Statement::Assign { target: base, value: spliced, span: *span }])?;
                }
                Statement::Assign { target, value, span } if augmented_op(value).is_some() => {
                    let (op, operand) = augmented_op(value).expect("guard matched");
                    if !self.dialect.augmented_assignment() {
                        return self.fail("augmented assignment needs the quickr profile");
                    }
                    // `x op= e` is `x = x op (e)`, with x's subscripts
                    // evaluated once.
                    let target = self.stable_target(target)?;
                    let value = Expr::Binary {
                        op,
                        left: Box::new(target.clone()),
                        right: Box::new(Expr::Unary {
                            op: Unary::Grouped,
                            operand: Box::new(operand.clone()),
                            span: *span,
                        }),
                        span: *span,
                    };
                    self.statement_list(&[Statement::Assign { target, value, span: *span }])?;
                }
                Statement::Assign { target, value, .. } => {
                    if let Expr::Apply { name, arguments, .. } = target {
                        if self.intrinsic(name).is_some_and(|intrinsic| intrinsic.lowering == Lowering::Mid) {
                            self.mid_assignment(arguments, value)?;
                            continue;
                        }
                    }
                    let (destination, destination_type) = self
                        .destination(target)
                        .map_err(
                            |error| SemanticError {
                                message: format!("line {} assignment: {}", target.span().line, error.message),
                            },
                        )?;
                    if self.string_width(destination_type).is_some() {
                        self.string_assignment(destination, destination_type, value)?;
                        continue;
                    }
                    if self.udts.values().any(|record| record.type_id == destination_type) {
                        let (source, source_type) = self.destination(value)?;
                        if source_type != destination_type {
                            return self.fail("record assignment requires identical types");
                        }
                        self.aggregate_assignment(destination, source, self.width(destination_type))?;
                        continue;
                    }
                    let (source, source_type) = self.expression(value)?;
                    let source = self.convert(source, source_type, destination_type)?;
                    self.emit("store", Vec::new(), vec![destination, source]);
                }
                Statement::Label(name, _) => {
                    let target = *self
                        .labels
                        .get(name)
                        .ok_or_else(|| SemanticError { message: format!("unknown label {name}") })?;
                    self.jump_if_open(target);
                    self.select_block(target);
                    // A symbolic label changes control flow but not BASIC's
                    // active numbered line. Microsoft PDS keeps the last
                    // numeric line on statement-table rows after `missing:`;
                    // clearing it here made ERL become zero in that handler.
                    if let Ok(line) = name.parse::<u16>() {
                        self.pending_numeric_line = Some(line);
                    }
                }
                Statement::Goto(name, _) => {
                    let target = *self
                        .labels
                        .get(name)
                        .ok_or_else(|| SemanticError { message: format!("unknown label {name}") })?;
                    self.terminate("jump", Vec::new(), vec![target])?;
                    let continuation = self.new_block();
                    self.select_block(continuation);
                }
                Statement::CallOrGoto(name, _) => {
                    if self.signatures.contains_key(canonical(name)) {
                        self.call(name, &[], false)?;
                    } else {
                        let target = *self
                            .labels
                            .get(name)
                            .ok_or_else(
                                || SemanticError {
                                    message: format!("unknown label or zero-argument procedure {name}"),
                                },
                            )?;
                        self.terminate("jump", Vec::new(), vec![target])?;
                        let continuation = self.new_block();
                        self.select_block(continuation);
                    }
                }
                Statement::If { condition, then_branch, else_branch, .. } => {
                    self.if_statement(condition, then_branch, else_branch)?
                }
                Statement::For { counter, start: Expr::Apply { name, arguments, .. }, body, .. } if name == EACH => {
                    if !self.dialect.for_each() {
                        return self.fail("FOR … IN needs the quickr profile");
                    }
                    let [iterable] = arguments.as_slice() else {
                        return self.fail("FOR … IN takes one iterable");
                    };
                    self.for_each(counter, iterable, body)?
                }
                Statement::For { counter, start, end, step, body, .. } => {
                    self.for_statement(counter, start, end, step.as_ref(), body)?
                }
                Statement::While { condition, body, .. } => self.while_statement(condition, body)?,
                Statement::Do { pre, post, body, .. } => self.do_statement(pre.as_ref(), post.as_ref(), body)?,
                Statement::Select { selector, arms, otherwise, .. } => {
                    self.select_statement(selector, arms, otherwise)?
                }
                Statement::Call { name, arguments, .. } => match name.as_str() {
                    "BREAK" | "CONTINUE" if self.dialect.loop_control() => {
                        if !arguments.is_empty() {
                            return self.fail(format!("{name} takes no arguments"));
                        }
                        let Some(&(exit, next)) = self.loops.last() else {
                            return self.fail(format!("{name} appears outside a loop"));
                        };
                        let target = match (name.as_str(), next) {
                            ("BREAK", _) => exit,
                            (_, Some(next)) => next,
                            (_, None) => {
                                let step = self.new_block();
                                self.loops.last_mut().expect("in a loop").1 = Some(step);
                                step
                            }
                        };
                        self.terminate("jump", Vec::new(), vec![target])?;
                        let continuation = self.new_block();
                        self.select_block(continuation);
                    }
                    "BLOAD" | "BSAVE" => self.binary_memory_statement(name, arguments)?,
                    // B$SCLR(stack, stack given) zeroes BC_DATA, closes the
                    // files and starts the heaps afresh.
                    "CLEAR" => {
                        // CLEAR [,[bytes][,stack]]: only the stack size is
                        // lowered.
                        if arguments.iter().take(2).any(|argument| !matches!(argument, Expr::Omitted(_)))
                            || arguments.len() > 3
                        {
                            return self.unsupported("CLEAR with a memory size");
                        }
                        let (stack, given) = match arguments.get(2) {
                            Some(size) if !matches!(size, Expr::Omitted(_)) => {
                                let (size, size_type) = self.expression(size)?;
                                (self.convert(size, size_type, INTEGER)?, Number::Integer(-1))
                            }
                            _ => (Operand::Constant(INTEGER, Number::Integer(0)), Number::Integer(0)),
                        };
                        let mut operands = vec![stack, Operand::Constant(INTEGER, given)];
                        // The llrm runtime zeroes the module's variables from a
                        // table, on every target; the Microsoft one knows its
                        // own data segment.
                        if self.runtime == "llrm" || self.options.one_space() {
                            let table = self.clear_table_address();
                            operands.push(Operand::Value(table));
                        }
                        self.emit_runtime_call("B$SCLR", Vec::new(), operands);
                        self.zero_bss();
                    }
                    "STOP" | "RESET" => {
                        if !arguments.is_empty() {
                            return self.fail(format!("{name} takes no arguments"));
                        }
                        if name == "RESET" {
                            self.emit_runtime_call("B$REST", Vec::new(), Vec::new());
                        } else {
                            // B$STOP does not return, as B$CEND does not.
                            self.emit_runtime_call("B$STOP", Vec::new(), Vec::new());
                            self.terminate("unreachable", Vec::new(), Vec::new())?;
                            let continuation = self.new_block();
                            self.select_block(continuation);
                        }
                    }
                    "KILL" | "MKDIR" | "CHDIR" | "RMDIR" | "ENVIRON" => {
                        let [path] = arguments.as_slice() else {
                            return self.fail(format!("{name} takes one file or directory name"));
                        };
                        let path = self.string_descriptor(path)?;
                        let routine = match name.as_str() {
                            "KILL" => "B$KILL",
                            "ENVIRON" => "B$SENV",
                            "MKDIR" => "B$MDIR",
                            "CHDIR" => "B$CDIR",
                            _ => "B$RDIR",
                        };
                        self.emit_runtime_call(routine, Vec::new(), vec![path]);
                    }
                    "LSET" | "RSET" => {
                        let [Expr::Binary { op: Binary::Eq, left, right, .. }] = arguments.as_slice() else {
                            return self
                                .fail(format!("{name} takes a string variable and a value, as in `{name} a$ = b$`"));
                        };
                        let (destination, destination_type) = self.destination(left)?;
                        let Some(width) = self.string_width(destination_type) else {
                            return self.unsupported(&format!("{name} of a record"));
                        };
                        // B$LSET(source descriptor, far destination, fixed
                        // length or 0 for a descriptor)
                        let source = self.string_descriptor(right)?;
                        let target = self.far_address(destination, destination_type);
                        let routine = if name == "LSET" { "B$LSET" } else { "B$RSET" };
                        self.emit_runtime_call(
                            routine,
                            Vec::new(),
                            vec![source, Operand::Value(target), self.count(width as i64)],
                        );
                    }
                    "RANDOMIZE" => {
                        let [seed] = arguments.as_slice() else {
                            return self.fail("RANDOMIZE needs a seed here, as in `RANDOMIZE TIMER`");
                        };
                        let (seed, seed_type) = self.expression(seed)?;
                        let seed = self.convert(seed, seed_type, DOUBLE)?;
                        // VBDOS BC emits the seed as an eight-byte R8 value,
                        // high dword first, then calls B$RNZP. Preserve the
                        // rounding boundary in a typed temporary so ordinary
                        // runtime-call lowering materializes those stack bytes.
                        let place = self.temporary(DOUBLE)?;
                        self.emit("store", Vec::new(), vec![Operand::Place(place), seed]);
                        self.emit_runtime_call("B$RNZP", Vec::new(), vec![Operand::Place(place)]);
                    }
                    _ => {
                        self.call(name, arguments, false)?;
                    }
                },
                Statement::DefSeg { value, .. } => {
                    if self.options.one_space() {
                        // One address space: the segment is its linear base,
                        // paragraph * 16, added to every PEEK, POKE, BLOAD
                        // and BSAVE address.  Only a constant has one the
                        // compiler can name; VARSEG and variables are refused.
                        let base = match value {
                            None => 0,
                            Some(value) => match self.expression(value)? {
                                (Operand::Constant(_, Number::Integer(paragraph)), _) => (paragraph & 0xFFFF) * 16,
                                _ => {
                                    return self.fail(
                                        "DEF SEG with a non-constant segment is not supported at one address space (-m32): VARSEG is 0 \
                                         and PEEK, POKE, BLOAD and BSAVE take the whole address, so name the segment as a constant, \
                                         DEF SEG = &HB800 (docs/frontends/qb/memory-model.md)",
                                    );
                                }
                            },
                        };
                        let place = self.def_segment_base_place();
                        let near = integer_type(self.options.near(), true);
                        self.emit(
                            "store",
                            Vec::new(),
                            vec![Operand::Place(place), Operand::Constant(near, Number::Integer(base))],
                        );
                    } else if let Some(value) = value {
                        let value = self.unsigned_word(value)?;
                        // B$DSEG only stores this word in the runtime-owned
                        // b$seg cell.  PEEK/POKE in every procedure and module
                        // load that same external cell, so expose the store
                        // directly instead of hiding it behind a runtime call.
                        let place = self.def_segment_place();
                        self.emit("store", Vec::new(), vec![Operand::Place(place), value]);
                        self.tag_last(Tag::SetSegment);
                    } else {
                        // rt/rtinit.asm's B$DSG0 is the distinct bare-DEF-SEG
                        // operation: copy DS into b$seg. HIR has no machine
                        // segment-register value, so retain the audited runtime
                        // call rather than inventing an ordinary integer load.
                        self.emit_runtime_call("B$DSG0", Vec::new(), Vec::new());
                        self.tag_last(Tag::SetSegment);
                    }
                }
                Statement::MethodCall { .. } => return self.unsupported("calling a method of a form or control"),
                Statement::FormDeclaration(..) => return self.unsupported("a '$FORM declaration"),
                Statement::OpenIsam { .. } => return self.unsupported("OPEN FOR ISAM"),
                Statement::OpenClassic { .. } => return self.unsupported("the classic OPEN mode$, #file, path$ form"),
                Statement::Open { path, mode, file, access, lock, record_length, .. } => {
                    let path = self.string_descriptor(path)?;
                    let (file, file_type) = self.expression(file)?;
                    let file = self.convert(file, file_type, INTEGER)?;
                    let length = match record_length {
                        Some(length) => {
                            let (length, length_type) = self.expression(length)?;
                            self.convert(length, length_type, INTEGER)?
                        }
                        None => Operand::Constant(INTEGER, Number::Integer(-1)),
                    };
                    // The mode word of rtps.inc: the mode (RANDOM when none is
                    // written) in the low byte, ACCESS and
                    // LOCK/SHARED in the high one.
                    let mode = match mode {
                        FileMode::Input => 1,
                        FileMode::Output => 2,
                        FileMode::Random => 4,
                        FileMode::Append => 8,
                        FileMode::Binary => 0x20,
                    } | match access {
                        None => 0,
                        Some(FileAccess::Read) => 0x100,
                        Some(FileAccess::Write) => 0x200,
                        Some(FileAccess::ReadWrite) => 0x300,
                    } | match lock {
                        None => 0,
                        Some(FileLock::Read) => 0x3000,
                        Some(FileLock::Write) => 0x2000,
                        Some(FileLock::ReadWrite) => 0x1000,
                        Some(FileLock::Shared) => 0x4000,
                    };
                    self.emit_runtime_call(
                        "B$OPEN",
                        Vec::new(),
                        vec![path, file, length, Operand::Constant(INTEGER, Number::Integer(mode))],
                    );
                }
                Statement::Close { files, .. } => {
                    let mut operands = Vec::new();
                    for file in files {
                        let (file, file_type) = self.expression(file)?;
                        operands.push(self.convert(file, file_type, INTEGER)?);
                    }
                    operands.push(Operand::Constant(INTEGER, Number::Integer(files.len() as i64)));
                    self.emit_runtime_call("B$CLOS", Vec::new(), operands);
                }
                Statement::LineInput { file, prompt, keep_cursor, destination, .. } => {
                    if let Some(file) = file {
                        let (file, file_type) = self.expression(file)?;
                        let file = self.convert(file, file_type, INTEGER)?;
                        self.emit_runtime_call("B$DSKI", Vec::new(), vec![file]);
                    }

                    let (destination, destination_type) = self.destination(destination)?;
                    if destination_type != STRING {
                        return self.fail("LINE INPUT destination must be a dynamic STRING");
                    }
                    let destination = self.far_address(destination, destination_type);
                    let prompt = if let Some(prompt) = prompt {
                        self.string_descriptor(prompt)?
                    } else {
                        Operand::Constant(INTEGER, Number::Integer(0))
                    };
                    self.emit_runtime_call(
                        "B$LNIN",
                        Vec::new(),
                        vec![
                            prompt,
                            Operand::Value(destination),
                            Operand::Constant(INTEGER, Number::Integer(0)),
                            Operand::Constant(INTEGER, Number::Integer(i64::from(!keep_cursor))),
                        ],
                    );
                }
                Statement::FileTransfer { write, file, position, target, .. } => {
                    let (file, file_type) = self.expression(file)?;
                    let file = self.convert(file, file_type, INTEGER)?;
                    let Some(target) = target else {
                        // The FIELD buffer is the record: B$GET1/B$PUT1 take
                        // the channel, B$GET2/B$PUT2 add the record number.
                        let mut operands = vec![file];
                        if let Some(position) = position {
                            let (position, position_type) = self.expression(position)?;
                            operands.push(self.convert(position, position_type, LONG)?);
                        }
                        let routine = match (*write, position.is_some()) {
                            (false, false) => "B$GET1",
                            (true, false) => "B$PUT1",
                            (false, true) => "B$GET2",
                            (true, true) => "B$PUT2",
                        };
                        self.emit_runtime_call(routine, Vec::new(), operands);
                        continue;
                    };
                    let (target, target_type) = self.destination(target)?;
                    let address = self.far_address(target, target_type);
                    let width = self.string_width(target_type).unwrap_or_else(|| self.width(target_type));
                    let mut operands = vec![file];
                    if let Some(position) = position {
                        let (position, position_type) = self.expression(position)?;
                        operands.push(self.convert(position, position_type, LONG)?);
                    }
                    operands
                        .extend([Operand::Value(address), Operand::Constant(INTEGER, Number::Integer(width as i64))]);
                    self.emit_runtime_call(
                        match (*write, position.is_some()) {
                            (false, false) => "B$GET3",
                            (true, false) => "B$PUT3",
                            (false, true) => "B$GET4",
                            (true, true) => "B$PUT4",
                        },
                        Vec::new(),
                        operands,
                    );
                }
                Statement::Seek { file, position, .. } => {
                    let (file, file_type) = self.expression(file)?;
                    let file = self.convert(file, file_type, INTEGER)?;
                    let (position, position_type) = self.expression(position)?;
                    let position = self.convert(position, position_type, LONG)?;
                    self.emit_runtime_call("B$SSEK", Vec::new(), vec![file, position]);
                }
                Statement::Print { kind, file, using, items, span, .. } => {
                    if *kind == PrintKind::Lprint {
                        self.emit_runtime_call("B$LPRT", Vec::new(), Vec::new());
                    }
                    if let Some(file) = file {
                        let (file, file_type) = self.expression(file)?;
                        let file = self.convert(file, file_type, INTEGER)?;
                        self.emit_runtime_call("B$CHOU", Vec::new(), vec![file]);
                    }
                    // WRITE's preamble tells the runtime to write its items as
                    // WRITE does; a bare WRITE is only a new line.
                    if *kind == PrintKind::Write && !items.is_empty() {
                        self.emit_runtime_call("B$WRIT", Vec::new(), Vec::new());
                    }
                    if let Some(format) = using {
                        let format = self.string_descriptor(format)?;
                        self.emit_runtime_call("B$USNG", Vec::new(), vec![format]);
                    }
                    if items.is_empty() {
                        let none = self.null_descriptor(*span)?;
                        self.emit_runtime_call("B$PESD", Vec::new(), vec![none]);
                        continue;
                    }
                    for item in items {
                        if let Expr::Apply { name, arguments, .. } = &item.value {
                            if canonical(name) == "TAB" {
                                let [column] = arguments.as_slice() else {
                                    return self.fail("PRINT TAB expects one column");
                                };
                                let (column, type_id) = self.expression(column)?;
                                let column = self.convert(column, type_id, INTEGER)?;
                                self.emit_runtime_call("B$FTAB", Vec::new(), vec![column]);
                                continue;
                            }
                        }
                        let term = match item.separator {
                            // WRITE's commas are the runtime's: its items go as
                            // with `;`.
                            PrintSeparator::Comma if *kind == PrintKind::Write => 'S',
                            PrintSeparator::Comma => 'C',
                            PrintSeparator::Semicolon => 'S',
                            PrintSeparator::End => 'E',
                        };
                        let (suffix, operand) = if self.string_syntax(&item.value) {
                            ("SD", self.string_descriptor(&item.value)?)
                        } else {
                            let (operand, type_id) = self.numeric_argument(&item.value)?;
                            match type_id {
                                INTEGER | BOOLEAN | BYTE => ("I2", self.convert(operand, type_id, INTEGER)?),
                                LONG => ("I4", operand),
                                SINGLE | DOUBLE | CURRENCY => {
                                    let place = self.temporary(type_id)?;
                                    self.emit("store", Vec::new(), vec![Operand::Place(place), operand]);
                                    let suffix = match type_id {
                                        SINGLE => "R4",
                                        DOUBLE => "R8",
                                        _ => "CY",
                                    };
                                    (suffix, Operand::Place(place))
                                }
                                _ => return self.fail("PRINT item has an unsupported type"),
                            }
                        };
                        self.emit_runtime_call(&format!("B$P{term}{suffix}"), Vec::new(), vec![operand]);
                    }
                    if items.last().is_some_and(|item| item.separator != PrintSeparator::End) {
                        self.emit_runtime_call("B$PEOS", Vec::new(), Vec::new());
                    }
                }
                Statement::Input { file, prompt, suppress_question_mark, keep_cursor, destinations, span } => {
                    let resolved_destinations = destinations
                        .iter()
                        .map(|destination| self.destination(destination))
                        .collect::<Result<Vec<_>, _>>()?;
                    let staged = resolved_destinations
                        .into_iter()
                        .map(|(place, type_id)| self.staged_destination(place, type_id))
                        .collect::<Result<Vec<_>, _>>()?;
                    let resolved_destinations: Vec<_> =
                        staged.iter().map(|(place, type_id, _)| (place.clone(), *type_id)).collect();
                    if let Some(file) = file {
                        let (file, file_type) = self.expression(file)?;
                        let file = self.convert(file, file_type, INTEGER)?;
                        self.emit_runtime_call("B$DSKI", Vec::new(), vec![file]);
                    } else {
                        // B$INPP receives a near prompt descriptor followed by
                        // a far pointer to [destination count + 1, flags,
                        // destination type bytes]. VBDOS objects establish
                        // flag bit 0 as prompt-comma (no '?') and bit 1 as the
                        // leading semicolon's keep-cursor behavior.
                        let empty_prompt = Expr::Literal(Literal::String(String::new()), *span);
                        let prompt = self.string_descriptor(prompt.as_ref().unwrap_or(&empty_prompt))?;
                        let count = u16::try_from(destinations.len() + 1)
                            .map_err(|_| SemanticError { message: "INPUT has too many destinations".into() })?;
                        let mut table = Vec::from(count.to_le_bytes());
                        table.push(u8::from(*suppress_question_mark) | (u8::from(*keep_cursor) << 1));
                        for (_, type_id) in &resolved_destinations {
                            table.push(match type_id {
                                &INTEGER | &BOOLEAN | &BYTE => 0x02,
                                &LONG => 0x14,
                                &SINGLE => 0x04,
                                &DOUBLE => 0x08,
                                &CURRENCY => 0x18,
                                _ if self.string_width(*type_id).is_some() => 0x03,
                                _ => return self.fail("INPUT destination has an unsupported type"),
                            });
                        }
                        let symbol = self.next_data;
                        self.next_data += 1;
                        self.data.push(DataObject {
                            align: 1,
                            id: symbol,
                            name: format!("$input{symbol}"),
                            bytes: table,
                            readonly: true,
                            relocations: Vec::new(),
                            linkage: "internal",
                            // Only VBDOS places INPUT metadata in a far
                            // constant segment. QB/PDS put the block in
                            // DGROUP and pass DS:offset, as documented by
                            // QB45 runtime/rt/inptty.asm's pBlock contract.
                            address: if self.runtime == "vbdos" { "far" } else { "near" },
                            common: false,
                        });
                        let place = self.next_place;
                        self.next_place += 1;
                        self.places.push(Place {
                            volatile: false,
                            id: place,
                            name: format!("$input{symbol}"),
                            type_id: BYTE,
                            offset: 0,
                            extent: destinations.len() + 3,
                            storage: "static",
                            symbol,
                        });
                        let table = self.far_address(Operand::Place(place), BYTE);
                        self.emit_runtime_call("B$INPP", Vec::new(), vec![prompt, Operand::Value(table)]);
                    }
                    for (place, type_id) in resolved_destinations {
                        let address = self.far_address(place, type_id);
                        let (callee, operands) = match type_id {
                            INTEGER | BOOLEAN | BYTE => ("B$RDI2", vec![Operand::Value(address)]),
                            LONG => ("B$RDI4", vec![Operand::Value(address)]),
                            SINGLE => ("B$RDR4", vec![Operand::Value(address)]),
                            DOUBLE => ("B$RDR8", vec![Operand::Value(address)]),
                            CURRENCY => ("B$RDCY", vec![Operand::Value(address)]),
                            _ if self.string_width(type_id).is_some() => {
                                let width = self.string_width(type_id).unwrap_or(0);
                                (
                                    self.read_string_entry(width),
                                    vec![
                                        Operand::Value(address),
                                        Operand::Constant(INTEGER, Number::Integer(width as i64)),
                                    ],
                                )
                            }
                            _ => return self.fail("INPUT destination has an unsupported type"),
                        };
                        self.emit_runtime_call(callee, Vec::new(), operands);
                    }
                    for (place, type_id, original) in staged {
                        self.unstage(place, type_id, original)?;
                    }
                    self.emit_runtime_call("B$PEOS", Vec::new(), Vec::new());
                }
                Statement::Data { text, .. } => {
                    let row = self.next_read_data_row;
                    self.next_read_data_row += 1;
                    // READ enters at the DATA statement: a block of its own, so
                    // that no value of the statement before it crosses into an
                    // entry.
                    if !self.blocks[self.current_block].instructions.is_empty() {
                        let block = self.new_block();
                        self.jump_if_open(block);
                        self.select_block(block);
                    }
                    self.data_entries.push(self.blocks[self.current_block].id);
                    self.emit_runtime_call(&format!("$QB$DATA:{row}"), Vec::new(), Vec::new());
                    self.append_read_data(text)?;
                }
                Statement::Read { destinations, .. } => {
                    for destination in destinations {
                        let (place, type_id) = self.destination(destination)?;
                        let (place, type_id, original) = self.staged_destination(place, type_id)?;
                        let address = self.far_address(place.clone(), type_id);
                        let (callee, operands) = match type_id {
                            INTEGER | BOOLEAN | BYTE => ("B$RDI2", vec![Operand::Value(address)]),
                            LONG => ("B$RDI4", vec![Operand::Value(address)]),
                            SINGLE => ("B$RDR4", vec![Operand::Value(address)]),
                            DOUBLE => ("B$RDR8", vec![Operand::Value(address)]),
                            CURRENCY => ("B$RDCY", vec![Operand::Value(address)]),
                            _ if self.string_width(type_id).is_some() => {
                                let width = self.string_width(type_id).unwrap_or(0);
                                (
                                    self.read_string_entry(width),
                                    vec![
                                        Operand::Value(address),
                                        Operand::Constant(INTEGER, Number::Integer(width as i64)),
                                    ],
                                )
                            }
                            _ => return self.fail("READ destination has an unsupported type"),
                        };
                        self.emit_runtime_call(callee, Vec::new(), operands);
                        self.unstage(place, type_id, original)?;
                    }
                }
                Statement::OnError { label, local, .. } => {
                    let handler = if label == "0" {
                        0
                    } else {
                        *self
                            .labels
                            .get(label)
                            .ok_or_else(|| SemanticError { message: format!("unknown ON ERROR label {label}") })?
                    };
                    self.register_error_handler(handler, *local);
                }
                Statement::Resume { target, .. } => {
                    // RESUME 0 is RESUME: the statement again.
                    let target = match target {
                        ResumeTarget::Label(label) if label == "0" => &ResumeTarget::Current,
                        target => target,
                    };
                    match target {
                        ResumeTarget::Next => {
                            // B$RESN validates that an error is active, clears
                            // the handler state, searches MODULE_CODE.OF_STA,
                            // unwinds the active BASIC frame, and transfers to
                            // the next statement. It never returns here.
                            self.emit_runtime_call("B$RESN", Vec::new(), Vec::new());
                        }
                        ResumeTarget::Current => {
                            // B$RES0 uses b$erradr and MODULE_CODE.OF_STA to
                            // transfer back to the statement that faulted.
                            self.emit_runtime_call("B$RES0", Vec::new(), Vec::new());
                        }
                        ResumeTarget::Label(label) => {
                            let target = *self
                                .labels
                                .get(label)
                                .ok_or_else(|| SemanticError { message: format!("unknown RESUME label {label}") })?;
                            // B$RESA receives the relocated code offset in AX,
                            // not on the Pascal stack. Carry only the semantic
                            // block identity here; the OMF adapter inserts the
                            // physical AX move once final statement labels
                            // exist.
                            self.emit_runtime_call(&format!("$QB$RESA:{target}"), Vec::new(), Vec::new());
                        }
                    }
                    self.terminate("unreachable", Vec::new(), Vec::new())?;
                    let continuation = self.new_block();
                    self.select_block(continuation);
                }
                Statement::Runtime { name, arguments, .. } => match name.as_str() {
                    "NAME" => {
                        let [old, new] = arguments.as_slice() else {
                            return self.fail("NAME takes the old and the new file name, as in `NAME \"A\" AS \"B\"`");
                        };
                        let old = self.string_descriptor(old)?;
                        let new = self.string_descriptor(new)?;
                        self.emit_runtime_call("B$NAME", Vec::new(), vec![old, new]);
                    }
                    "FILES" => {
                        if arguments.len() > 1 {
                            return self.fail("FILES takes one file pattern, as in `FILES \"*.BAS\"`");
                        }
                        // BC passes the pattern's descriptor, an empty string's
                        // for a bare FILES.
                        let empty = Expr::Literal(Literal::String(String::new()), Span::default());
                        let pattern = self.string_descriptor(arguments.first().unwrap_or(&empty))?;
                        self.emit_runtime_call("B$FILS", Vec::new(), vec![pattern]);
                    }
                    "SHELL" => {
                        if arguments.len() > 1 {
                            return self.fail("SHELL takes one command, as in `SHELL \"DIR\"`");
                        }
                        // BC passes the command's descriptor, an empty string's
                        // for a bare SHELL.
                        let empty = Expr::Literal(Literal::String(String::new()), Span::default());
                        let command = self.string_descriptor(arguments.first().unwrap_or(&empty))?;
                        self.emit_runtime_call("B$SSHL", Vec::new(), vec![command]);
                    }
                    "BEEP" => {
                        if !arguments.is_empty() {
                            return self.fail("BEEP takes no arguments");
                        }
                        self.emit_runtime_call("B$BEEP", Vec::new(), Vec::new());
                    }
                    "EVENT" => {
                        let [Expr::Name(device, _), number, Expr::Name(verb, _), id] = arguments.as_slice() else {
                            return self.fail("an event statement has its device, number, verb and handler");
                        };
                        let device =
                            EVENT_DEVICES.iter().find(|(one, _)| one == device).map(|(_, code)| *code).unwrap_or(0);
                        let device = Operand::Constant(INTEGER, Number::Integer(device));
                        let number = if matches!(number, Expr::Omitted(_)) {
                            Operand::Constant(LONG, Number::Integer(0))
                        } else {
                            let (value, type_id) = self.expression(number)?;
                            self.convert(value, type_id, LONG)?
                        };
                        if verb == "GOSUB" {
                            let (id, id_type) = self.expression(id)?;
                            let id = self.convert(id, id_type, INTEGER)?;
                            self.emit_runtime_call("B$EVAR", Vec::new(), vec![device, number, id]);
                        } else {
                            let mode = match verb.as_str() {
                                "ON" => 1,
                                "OFF" => 0,
                                _ => 2,
                            };
                            let mode = Operand::Constant(INTEGER, Number::Integer(mode));
                            self.emit_runtime_call("B$EVSW", Vec::new(), vec![device, number, mode]);
                        }
                    }
                    "DRAW" => {
                        let [commands] = arguments.as_slice() else {
                            return self.fail("DRAW expects a string of commands");
                        };
                        let commands = self.string_descriptor(commands)?;
                        self.emit_runtime_call("B$DRAW", Vec::new(), vec![commands]);
                    }
                    "SOUND" => {
                        let [frequency, duration] = arguments.as_slice() else {
                            return self.fail("SOUND expects a frequency and a duration");
                        };
                        let (frequency, frequency_type) = self.expression(frequency)?;
                        let frequency = self.convert(frequency, frequency_type, INTEGER)?;
                        let (duration, duration_type) = self.expression(duration)?;
                        let duration = self.stored_float_argument(duration, duration_type, SINGLE)?;
                        self.emit_runtime_call("B$SOND", Vec::new(), vec![frequency, duration]);
                    }
                    "DATE$" | "TIME$" => {
                        let [text] = arguments.as_slice() else {
                            return self.fail(format!("{name} = takes a string"));
                        };
                        let text = self.string_descriptor(text)?;
                        let callee = if name == "DATE$" { "B$SDAT" } else { "B$STIM" };
                        self.emit_runtime_call(callee, Vec::new(), vec![text]);
                    }
                    "EVDONE" => {
                        let [id] = arguments.as_slice() else {
                            return self.fail("EVDONE takes the handler's number");
                        };
                        let (id, id_type) = self.expression(id)?;
                        let id = self.convert(id, id_type, INTEGER)?;
                        self.emit_runtime_call("B$EVDN", Vec::new(), vec![id]);
                    }
                    "ERROR" => {
                        if arguments.len() != 1 {
                            return self.fail("ERROR expects one error number");
                        }
                        let (number, type_id) = self.expression(&arguments[0])?;
                        let number = self.convert(number, type_id, INTEGER)?;
                        self.emit_runtime_call("B$SERR", Vec::new(), vec![number]);
                        self.terminate("unreachable", Vec::new(), Vec::new())?;
                        let continuation = self.new_block();
                        self.select_block(continuation);
                    }
                    "CLS" => {
                        if arguments.len() > 1 {
                            return self.fail("CLS expects zero or one screen selector");
                        }
                        let selector = if let Some(argument) = arguments.first() {
                            let (value, type_id) = self.expression(argument)?;
                            self.convert(value, type_id, INTEGER)?
                        } else {
                            // QB45 rt/gwscr.asm increments the argument and
                            // treats -1 as the no-parameter form.
                            Operand::Constant(INTEGER, Number::Integer(-1))
                        };
                        self.emit_runtime_call("B$SCLS", Vec::new(), vec![selector]);
                    }
                    "VIEW" | "VIEW_SCREEN" => {
                        if arguments.is_empty() {
                            self.emit_runtime_call("B$VEW0", Vec::new(), Vec::new());
                        } else {
                            // BC passes the corners, the fill and border
                            // colours (-1 for one left out) and
                            // whether it is VIEW SCREEN.
                            let mut operands = Vec::new();
                            for slot in 0..6 {
                                match arguments.get(slot) {
                                    Some(argument) if !matches!(argument, Expr::Omitted(_)) => {
                                        let (value, type_id) = self.expression(argument)?;
                                        operands.push(self.convert(value, type_id, INTEGER)?);
                                    }
                                    _ => operands.push(Operand::Constant(INTEGER, Number::Integer(-1))),
                                }
                            }
                            let screen = i64::from(name == "VIEW_SCREEN");
                            operands.push(Operand::Constant(INTEGER, Number::Integer(screen)));
                            self.emit_runtime_call("B$VIEW", Vec::new(), operands);
                        }
                    }
                    "WINDOW" | "WINDOW_SCREEN" => {
                        if arguments.is_empty() {
                            self.emit_runtime_call("B$WIN0", Vec::new(), Vec::new());
                        } else {
                            if arguments.len() != 4 {
                                return self.fail("WINDOW takes two corners, as in `WINDOW (0, 0)-(1, 1)`");
                            }
                            // BC passes the four corner values as SINGLEs and
                            // whether it is WINDOW SCREEN.
                            let mut operands = Vec::new();
                            for argument in arguments {
                                let (value, type_id) = self.expression(argument)?;
                                operands.push(self.stored_float_argument(value, type_id, SINGLE)?);
                            }
                            let screen = i64::from(name == "WINDOW_SCREEN");
                            operands.push(Operand::Constant(INTEGER, Number::Integer(screen)));
                            self.emit_runtime_call("B$WIND", Vec::new(), operands);
                        }
                    }
                    "VIEW_PRINT" => {
                        // VBDOS prview.asm's B$VWPT takes (top, bottom) as
                        // INTEGERs, cleans four bytes, and uses -1, -1 for
                        // VIEW PRINT with no bounds. Its source order is the
                        // push order: [bp+8] is top, [bp+6] is bottom.
                        let bounds = match arguments.as_slice() {
                            [] => vec![
                                Operand::Constant(INTEGER, Number::Integer(-1)),
                                Operand::Constant(INTEGER, Number::Integer(-1)),
                            ],
                            [top, bottom] => {
                                let (top, top_type) = self.expression(top)?;
                                let top = self.convert(top, top_type, INTEGER)?;
                                let (bottom, bottom_type) = self.expression(bottom)?;
                                let bottom = self.convert(bottom, bottom_type, INTEGER)?;
                                vec![top, bottom]
                            }
                            _ => return self.fail("VIEW PRINT expects zero or two row bounds"),
                        };
                        self.emit_runtime_call("B$VWPT", Vec::new(), bounds);
                    }
                    "PLAY" => {
                        let [commands] = arguments.as_slice() else {
                            return self.fail("PLAY expects one command string");
                        };
                        let commands = self.string_descriptor(commands)?;
                        self.emit_runtime_call("B$SPLY", Vec::new(), vec![commands]);
                    }
                    // PALETTE USING array(i): PDS 7.1 BC passes the array as
                    // GET and PUT do.
                    "PALETTE_USING" => {
                        let [array] = arguments.as_slice() else {
                            return self.fail("PALETTE USING takes one array element, such as `PALETTE USING p(0)`");
                        };
                        let operands = self.graphics_array(array)?;
                        self.emit_runtime_call("B$PALU", Vec::new(), operands);
                    }
                    "PALETTE" => {
                        let [attribute, color] = arguments.as_slice() else {
                            return self.fail("PALETTE expects an attribute and color");
                        };
                        let (attribute, attribute_type) = self.expression(attribute)?;
                        let attribute = self.convert(attribute, attribute_type, INTEGER)?;
                        let (color, color_type) = self.expression(color)?;
                        let color = self.convert(color, color_type, LONG)?;
                        self.emit_runtime_call("B$PAL2", Vec::new(), vec![attribute, color]);
                    }
                    "CIRCLE" => {
                        if arguments.len() < 3 || arguments.len() > 7 {
                            return self
                                .fail("CIRCLE expects coordinates, radius, and optional color, angles, and aspect");
                        }
                        self.graphics_coordinate(1, &arguments[0], &arguments[1])?;
                        for (index, callee) in [(4, "B$CSTT"), (5, "B$CSTO"), (6, "B$CASP")] {
                            if let Some(argument) = arguments.get(index) {
                                if !matches!(argument, Expr::Omitted(_)) {
                                    let (value, type_id) = self.expression(argument)?;
                                    let value = self.stored_float_argument(value, type_id, SINGLE)?;
                                    self.emit_runtime_call(callee, Vec::new(), vec![value]);
                                }
                            }
                        }
                        let (radius, radius_type) = self.expression(&arguments[2])?;
                        let radius = self.stored_float_argument(radius, radius_type, SINGLE)?;
                        let color = if let Some(argument) = arguments.get(3) {
                            if matches!(argument, Expr::Omitted(_)) {
                                Operand::Constant(INTEGER, Number::Integer(-1))
                            } else {
                                let (value, type_id) = self.expression(argument)?;
                                self.convert(value, type_id, INTEGER)?
                            }
                        } else {
                            Operand::Constant(INTEGER, Number::Integer(-1))
                        };
                        self.emit_runtime_call("B$CIRC", Vec::new(), vec![radius, color]);
                    }
                    "LINE" => {
                        if !(4..=7).contains(&arguments.len()) {
                            return self
                                .fail("LINE expects two coordinate pairs, an optional color, B or BF, and a style");
                        }
                        self.graphics_coordinate(1, &arguments[0], &arguments[1])?;
                        self.graphics_coordinate(2, &arguments[2], &arguments[3])?;
                        let present = |at: usize| arguments.get(at).filter(|one| !matches!(one, Expr::Omitted(_)));
                        let color = if let Some(argument) = present(4) {
                            let (value, type_id) = self.expression(argument)?;
                            self.convert(value, type_id, INTEGER)?
                        } else {
                            Operand::Constant(INTEGER, Number::Integer(-1))
                        };
                        let mode = match present(5) {
                            None => 0,
                            Some(Expr::Name(name, _)) if canonical(name) == "B" => 1,
                            Some(Expr::Name(name, _)) if canonical(name) == "BF" => 2,
                            _ => return self.fail("LINE option must be B or BF"),
                        };
                        let style = if let Some(argument) = present(6) {
                            let (value, type_id) = self.expression(argument)?;
                            self.convert(value, type_id, INTEGER)?
                        } else {
                            Operand::Constant(INTEGER, Number::Integer(-1))
                        };
                        self.emit_runtime_call(
                            "B$LINE",
                            Vec::new(),
                            vec![color, style, Operand::Constant(INTEGER, Number::Integer(mode))],
                        );
                    }
                    "PAINT" => {
                        // PAINT (x, y) [, paint [, border [, background]]]: a
                        // numeric paint or none is
                        // B$PAIN(paint, border), a tile string B$PNTC; a
                        // left-out one is -1.
                        if !(2..=5).contains(&arguments.len()) {
                            return self.fail("PAINT expects coordinates, fill, border and background");
                        }
                        self.graphics_coordinate(1, &arguments[0], &arguments[1])?;
                        let omitted = Operand::Constant(INTEGER, Number::Integer(-1));
                        let fill = arguments.get(2).filter(|one| !matches!(one, Expr::Omitted(_)));
                        if arguments.len() > 4 {
                            if fill.is_some_and(|one| self.string_syntax(one)) {
                                return self.unsupported("PAINT with a background tile");
                            }
                            return self.fail("a PAINT background needs a tile string");
                        }
                        let number = |this: &mut Self, argument: Option<&Expr>| match argument {
                            Some(Expr::Omitted(_)) | None => Ok(omitted.clone()),
                            Some(argument) => {
                                let (value, type_id) = this.expression(argument)?;
                                this.convert(value, type_id, INTEGER)
                            }
                        };
                        if let Some(tile) = fill.filter(|one| self.string_syntax(one)) {
                            let tile = self.string_descriptor(tile)?;
                            let border = number(self, arguments.get(3))?;
                            self.emit_runtime_call("B$PNTC", Vec::new(), vec![tile, border, omitted]);
                        } else {
                            let paint = number(self, fill)?;
                            let border = number(self, arguments.get(3))?;
                            self.emit_runtime_call("B$PAIN", Vec::new(), vec![paint, border]);
                        }
                    }
                    "PSET" | "PRESET" => {
                        if !(2..=3).contains(&arguments.len()) {
                            return self.fail(format!("{name} expects coordinates and optional color"));
                        }
                        self.graphics_coordinate(1, &arguments[0], &arguments[1])?;
                        // Without a colour the point takes the foreground
                        // (PSET) or the background (PRESET), which is
                        // the runtime's to know: B$PSET and B$PRST, not a
                        // colour made up here.
                        if let Some(argument) = arguments.get(2) {
                            let (value, type_id) = self.expression(argument)?;
                            let color = self.convert(value, type_id, INTEGER)?;
                            self.emit_runtime_call("B$PSTC", Vec::new(), vec![color]);
                        } else {
                            self.emit_runtime_call(
                                if name == "PRESET" { "B$PRST" } else { "B$PSET" },
                                Vec::new(),
                                Vec::new(),
                            );
                        }
                    }
                    "GET" | "PUT" => {
                        // PUT's raster operation may be left out: XOR
                        let expected = if name == "GET" { 5..=5 } else { 3..=4 };
                        if !expected.contains(&arguments.len()) {
                            return self.fail(format!("graphics {name} has the wrong number of operands"));
                        }
                        self.graphics_coordinate(1, &arguments[0], &arguments[1])?;
                        let array_index = if name == "GET" {
                            self.graphics_coordinate(2, &arguments[2], &arguments[3])?;
                            4
                        } else {
                            2
                        };
                        let mut operands = self.graphics_array(&arguments[array_index])?;
                        if name == "PUT" {
                            let mode = match arguments.get(3) {
                                None => 4,
                                // getput.asm's PutGetInit table, not its
                                // header comment.
                                Some(Expr::Name(mode, _)) => match canonical(mode) {
                                    "OR" => 0,
                                    "AND" => 1,
                                    "PRESET" => 2,
                                    "PSET" => 3,
                                    "XOR" => 4,
                                    _ => return self.fail("graphics PUT mode is not recognized"),
                                },
                                Some(_) => return self.fail("graphics PUT requires a raster operation"),
                            };
                            operands.push(Operand::Constant(INTEGER, Number::Integer(mode)));
                        }
                        self.emit_runtime_call(if name == "GET" { "B$GGET" } else { "B$GPUT" }, Vec::new(), operands);
                    }
                    "OUT" => {
                        let [port, value] = arguments.as_slice() else {
                            return self.fail("OUT expects a port and a byte value");
                        };
                        let port = self.unsigned_word(port)?;
                        let (value, value_type) = self.expression(value)?;
                        let value = self.convert(value, value_type, BYTE)?;
                        self.emit("port_out", Vec::new(), vec![port, value]);
                    }
                    "WAIT" => {
                        // BC 4.5 polls inline: in, xor with the optional
                        // second mask, and with the first, until nonzero.
                        let (port, and_mask, xor_mask) = match arguments.as_slice() {
                            [port, and_mask] => (port, and_mask, None),
                            [port, and_mask, xor_mask] => (port, and_mask, Some(xor_mask)),
                            _ => return self.fail("WAIT expects a port and one or two masks"),
                        };
                        let mask = |this: &mut Self, expression: &Expr| {
                            let (value, value_type) = this.expression(expression)?;
                            let value = this.convert(value, value_type, BYTE)?;
                            this.carried(value, BYTE)
                        };
                        let port = self.unsigned_word(port)?;
                        let port = self.carried(port, INTEGER)?;
                        let and_mask = mask(self, and_mask)?;
                        let xor_mask = xor_mask.map(|one| mask(self, one)).transpose()?;
                        let poll = self.new_block();
                        let done = self.new_block();
                        self.terminate("jump", Vec::new(), vec![poll])?;
                        self.select_block(poll);
                        let port = self.reloaded(&port, INTEGER);
                        let mut read = self.value(BYTE);
                        self.emit("port_in", vec![read], vec![port]);
                        if let Some(xor_mask) = xor_mask {
                            let xor = self.reloaded(&xor_mask, BYTE);
                            let flipped = self.value(BYTE);
                            self.emit("xor", vec![flipped], vec![Operand::Value(read), xor]);
                            read = flipped;
                        }
                        let and = self.reloaded(&and_mask, BYTE);
                        let masked = self.value(BYTE);
                        self.emit("and", vec![masked], vec![Operand::Value(read), and]);
                        let ready = self.value(BOOLEAN);
                        self.emit(
                            "ne",
                            vec![ready],
                            vec![Operand::Value(masked), Operand::Constant(BYTE, Number::Integer(0))],
                        );
                        self.terminate("branch", vec![Operand::Value(ready)], vec![done, poll])?;
                        self.select_block(done);
                    }
                    "POKE" => {
                        if arguments.len() != 2 {
                            return self.fail("POKE expects an offset and byte value");
                        }
                        let offset = self.address_word(&arguments[0])?;
                        let (value, value_type) = self.expression(&arguments[1])?;
                        let value = self.convert(value, value_type, BYTE)?;
                        let pointer = self.segment_pointer(offset);
                        self.emit(
                            "store",
                            Vec::new(),
                            vec![
                                // POKE writes the memory every time, whatever
                                // reads it.
                                Operand::Indirect {
                                    base: pointer,
                                    offset: 0,
                                    type_id: BYTE,
                                    volatile: true,
                                    inbounds: false,
                                },
                                value,
                            ],
                        );
                        self.tag_last(Tag::Poke);
                    }
                    "SWAP" => {
                        let [left, right] = arguments.as_slice() else {
                            return self.fail("SWAP expects two variables");
                        };
                        let (left, left_type) = self.destination(left)?;
                        let (right, right_type) = self.destination(right)?;
                        if left_type != right_type {
                            return self.fail("SWAP variables must have identical types");
                        }
                        let aggregate = self.udts.values().any(|record| record.type_id == left_type)
                            || self.string_width(left_type).is_some_and(|width| width != 0);
                        if aggregate {
                            let temporary = Operand::Place(self.temporary(left_type)?);
                            let width = self.width(left_type);
                            self.aggregate_assignment(temporary.clone(), left.clone(), width)?;
                            self.aggregate_assignment(left, right.clone(), width)?;
                            self.aggregate_assignment(right, temporary, width)?;
                        } else {
                            let left_value = self.value(left_type);
                            self.emit("load", vec![left_value], vec![left.clone()]);
                            let right_value = self.value(right_type);
                            self.emit("load", vec![right_value], vec![right.clone()]);
                            self.emit("store", Vec::new(), vec![left, Operand::Value(right_value)]);
                            self.emit("store", Vec::new(), vec![right, Operand::Value(left_value)]);
                        }
                    }
                    "COLOR" => {
                        if arguments.len() > 3 {
                            return self.fail("COLOR expects at most three positional arguments");
                        }
                        let operands = self.count_led_positional_arguments(arguments)?;
                        self.emit_runtime_call("B$COLR", Vec::new(), operands);
                    }
                    "LOCATE" => {
                        if arguments.len() > 5 {
                            return self.fail("LOCATE expects at most five positional arguments");
                        }
                        // VBDOS LOCATE.OBJ records each source position as a
                        // presence word plus an optional INTEGER value, then
                        // appends the number of preceding words. This is the
                        // same variable-sized convention as COLOR.
                        let operands = self.count_led_positional_arguments(arguments)?;
                        self.emit_runtime_call("B$LOCT", Vec::new(), operands);
                    }
                    "RESTORE" => {
                        let row = match arguments.as_slice() {
                            [] => None,
                            [Expr::Name(label, _)] => {
                                Some(*self.data_labels.get(canonical(label)).ok_or_else(|| SemanticError {
                                    message: format!("unknown RESTORE label {label}"),
                                })?)
                            }
                            _ => return self.fail("RESTORE expects zero or one label"),
                        };
                        let callee = row.map_or_else(|| "B$RSTB".to_string(), |row| format!("$QB$RSTB:{row}"));
                        self.emit_runtime_call(
                            &callee,
                            Vec::new(),
                            vec![Operand::Constant(INTEGER, Number::Integer(0))],
                        );
                    }
                    "SCREEN" => {
                        if arguments.is_empty() || arguments.len() > 4 {
                            return self.fail("SCREEN takes a mode, colorswitch, active page and visible page");
                        }
                        // BC pushes a count-led block (SYS.OBJ 0787..0792 shows
                        // SCREEN 0 as [present=1, mode=0,
                        // count=2]): for each argument a flag and, if it is
                        // given, its value; then the count of words.
                        let mut words = Vec::new();
                        for argument in arguments {
                            if matches!(argument, Expr::Omitted(_)) {
                                words.push(Operand::Constant(INTEGER, Number::Integer(0)));
                            } else {
                                let (value, type_id) = self.expression(argument)?;
                                let value = self.convert(value, type_id, INTEGER)?;
                                words.push(Operand::Constant(INTEGER, Number::Integer(1)));
                                words.push(value);
                            }
                        }
                        words.push(Operand::Constant(INTEGER, Number::Integer(words.len() as i64)));
                        self.emit_runtime_call("B$CSCN", Vec::new(), words);
                    }
                    "WIDTH" => {
                        if arguments.is_empty() || arguments.len() > 2 {
                            return self.fail("WIDTH takes columns and rows, as in `WIDTH 80, 25`");
                        }
                        // BC passes -1 for an argument left out: `WIDTH 80` is
                        // (80, -1).
                        let mut operands = Vec::new();
                        for slot in 0..2 {
                            match arguments.get(slot) {
                                Some(argument) if !matches!(argument, Expr::Omitted(_)) => {
                                    let (value, type_id) = self.expression(argument)?;
                                    operands.push(self.convert(value, type_id, INTEGER)?);
                                }
                                _ => operands.push(Operand::Constant(INTEGER, Number::Integer(-1))),
                            }
                        }
                        self.emit_runtime_call("B$WIDT", Vec::new(), operands);
                    }
                    "SLEEP" => {
                        if arguments.len() > 1 {
                            return self.fail("SLEEP expects zero or one duration");
                        }
                        let duration = if let Some(argument) = arguments.first() {
                            let (value, type_id) = self.expression(argument)?;
                            self.convert(value, type_id, LONG)?
                        } else {
                            Operand::Constant(LONG, Number::Integer(0))
                        };
                        self.emit_runtime_call("B$SLEP", Vec::new(), vec![duration]);
                    }
                    "END" | "SYSTEM" => {
                        if let Some(argument) = arguments.first() {
                            let (value, type_id) = self.expression(argument)?;
                            let code = self.convert(value, type_id, INTEGER)?;
                            self.emit_runtime_call("B$CENC", Vec::new(), vec![code]);
                        } else {
                            self.emit_runtime_call("B$CEND", Vec::new(), Vec::new());
                        }
                        // B$CEND does not return. Keep following labels as
                        // detached side entries (notably ON ERROR handlers)
                        // instead of inventing a fallthrough from END.
                        self.terminate("unreachable", Vec::new(), Vec::new())?;
                        let continuation = self.new_block();
                        self.select_block(continuation);
                    }
                    "PCOPY" => {
                        let [from, to] = arguments.as_slice() else {
                            return self.fail("PCOPY expects a source page and a destination page");
                        };
                        let mut pages = Vec::new();
                        for page in [from, to] {
                            let (page, page_type) = self.expression(page)?;
                            pages.push(self.convert(page, page_type, INTEGER)?);
                        }
                        self.emit_runtime_call("B$PCPY", Vec::new(), pages);
                    }
                    "FIELD" => {
                        // B$FLDP(channel), then B$FIEL(width, the string
                        // variable's near descriptor) for each pair.
                        let Some((file, pairs)) = arguments.split_first() else {
                            return self.fail("FIELD expects a file number");
                        };
                        let (file, file_type) = self.expression(file)?;
                        let file = self.convert(file, file_type, INTEGER)?;
                        self.emit_runtime_call("B$FLDP", Vec::new(), vec![file]);
                        for pair in pairs.chunks(2) {
                            let [width, variable] = pair else {
                                return self.fail("FIELD expects width AS variable pairs");
                            };
                            let (width, width_type) = self.expression(width)?;
                            let width = self.convert(width, width_type, INTEGER)?;
                            let (place, variable_type) = self.destination(variable)?;
                            if variable_type != STRING {
                                return self.fail("FIELD needs a variable-length string variable");
                            }
                            let descriptor = self.near_string_address(place);
                            self.emit_runtime_call("B$FIEL", Vec::new(), vec![width, descriptor]);
                        }
                    }
                    "CHAIN" => {
                        let [file] = arguments.as_slice() else {
                            return self.unsupported("CHAIN with a line, ALL, DELETE or MERGE");
                        };
                        let file = self.string_descriptor(file)?;
                        self.emit_runtime_call("B$SCHN", Vec::new(), vec![file]);
                    }
                    _ => {
                        return self
                            .fail(format!("{name} is valid, but this compiler cannot generate code for it yet"));
                    }
                },
                Statement::Exit(ExitTarget::Sub | ExitTarget::Function, _) => {
                    if self.result_place.is_some() {
                        let target = self.return_block();
                        self.terminate("jump", Vec::new(), vec![target])?;
                    } else {
                        self.terminate("return", Vec::new(), Vec::new())?;
                    }
                    let continuation = self.new_block();
                    self.select_block(continuation);
                }
                Statement::Exit(target @ (ExitTarget::Do | ExitTarget::For), _) => {
                    let destination = self
                        .exits
                        .iter()
                        .rev()
                        .find_map(|(kind, block)| (*kind == *target).then_some(*block))
                        .ok_or_else(|| SemanticError {
                            message: format!("EXIT {target:?} appears outside its loop"),
                        })?;
                    self.terminate("jump", Vec::new(), vec![destination])?;
                    let continuation = self.new_block();
                    self.select_block(continuation);
                }
            }
        }
        Ok(())
    }

    fn append_read_data(
        &mut self,
        text: &str,
    ) -> Result<(), SemanticError> {
        if text.contains('\0') || !text.is_ascii() {
            return self.fail("a DATA statement can only hold plain ASCII text");
        }
        let index = if let Some(index) = self.data.iter().position(|object| object.name == READ_DATA_OBJECT) {
            index
        } else {
            let symbol = self.next_data;
            self.next_data += 1;
            self.data.push(DataObject {
                align: 1,
                id: symbol,
                name: READ_DATA_OBJECT.into(),
                bytes: Vec::new(),
                readonly: true,
                relocations: Vec::new(),
                linkage: "internal",
                address: "near",
                common: false,
            });
            self.data.len() - 1
        };
        let bytes = &mut self.data[index].bytes;
        // The text as written, blanks and all: BC keeps it so and READ parses
        // it at run time.
        bytes.extend_from_slice(text.as_bytes());
        bytes.push(0);
        Ok(())
    }

    fn if_statement(
        &mut self,
        condition: &Expr,
        then_branch: &[Statement],
        else_branch: &[Statement],
    ) -> Result<(), SemanticError> {
        let then_block = self.new_block();
        let else_block = self.new_block();
        let join_block = self.new_block();
        self.condition(condition, then_block, else_block, true)?;

        self.select_block(then_block);
        self.statement_list(then_branch)?;
        self.jump_if_open(join_block);

        self.select_block(else_block);
        self.statement_list(else_branch)?;
        self.jump_if_open(join_block);

        self.select_block(join_block);
        Ok(())
    }

    fn select_statement(
        &mut self,
        selector: &Expr,
        arms: &[(Vec<CaseItem>, Vec<Statement>)],
        otherwise: &[Statement],
    ) -> Result<(), SemanticError> {
        let string_selector = self.string_syntax(selector);
        let (selector, selector_type) =
            if string_selector { (self.string_descriptor(selector)?, STRING) } else { self.expression(selector)? };
        if !string_selector && !matches!(selector_type, INTEGER | LONG | SINGLE | DOUBLE) {
            return self.fail("SELECT CASE selector must be numeric or string");
        }
        let done = self.new_block();
        for (matches, body) in arms {
            if matches.is_empty() {
                return self.fail("CASE arm has no values");
            }
            let body_block = self.new_block();
            let next_arm = self.new_block();
            for (index, candidate) in matches.iter().enumerate() {
                let no_match = if index + 1 == matches.len() { next_arm } else { self.new_block() };
                match candidate {
                    CaseItem::Value(candidate) => {
                        let matches =
                            self.select_compare(&selector, selector_type, string_selector, candidate, Binary::Eq)?;
                        self.terminate("branch", vec![matches], vec![body_block, no_match])?;
                    }
                    CaseItem::Relation(relation, candidate) => {
                        let matches =
                            self.select_compare(&selector, selector_type, string_selector, candidate, *relation)?;
                        self.terminate("branch", vec![matches], vec![body_block, no_match])?;
                    }
                    CaseItem::Range(lower, upper) => {
                        let upper_check = self.new_block();
                        let above_lower = self.select_compare(
                            &selector,
                            selector_type,
                            string_selector,
                            lower,
                            Binary::GreaterEqual,
                        )?;
                        self.terminate("branch", vec![above_lower], vec![upper_check, no_match])?;
                        self.select_block(upper_check);
                        let below_upper =
                            self.select_compare(&selector, selector_type, string_selector, upper, Binary::LessEqual)?;
                        self.terminate("branch", vec![below_upper], vec![body_block, no_match])?;
                    }
                }
                if no_match != next_arm {
                    self.select_block(no_match);
                }
            }
            self.select_block(body_block);
            self.statement_list(body)?;
            self.jump_if_open(done);
            self.select_block(next_arm);
        }
        self.statement_list(otherwise)?;
        self.jump_if_open(done);
        self.select_block(done);
        Ok(())
    }

    fn select_compare(
        &mut self,
        selector: &Operand,
        selector_type: u32,
        string_selector: bool,
        candidate: &Expr,
        relation: Binary,
    ) -> Result<Operand, SemanticError> {
        let result = self.value(BOOLEAN);
        if string_selector {
            if !self.string_syntax(candidate) {
                return self.fail("string SELECT CASE requires string case values");
            }
            let candidate = self.string_descriptor(candidate)?;
            let operation = match relation {
                Binary::Eq => "string_eq",
                Binary::NotEqual => "string_ne",
                Binary::Less => "string_lt",
                Binary::LessEqual => "string_le",
                Binary::Greater => "string_gt",
                Binary::GreaterEqual => "string_ge",
                _ => return self.fail("invalid SELECT CASE relation"),
            };
            self.emit_string_compare(operation, result, selector.clone(), candidate);
        } else {
            let (candidate, candidate_type) = self.expression(candidate)?;
            let candidate = self.convert(candidate, candidate_type, selector_type)?;
            let operation = match relation {
                Binary::Eq => "eq",
                Binary::NotEqual => "ne",
                Binary::Less => "lt",
                Binary::LessEqual => "le",
                Binary::Greater => "gt",
                Binary::GreaterEqual => "ge",
                _ => return self.fail("invalid SELECT CASE relation"),
            };
            self.emit(operation, vec![result], vec![selector.clone(), candidate]);
        }
        Ok(Operand::Value(result))
    }

    fn for_statement(
        &mut self,
        counter: &Expr,
        start: &Expr,
        end: &Expr,
        step: Option<&Expr>,
        body: &[Statement],
    ) -> Result<(), SemanticError> {
        let (destination, counter_type) = self.destination(counter)?;
        if counter_type == BOOLEAN || !(integral(counter_type) || matches!(counter_type, SINGLE | DOUBLE)) {
            return self
                .fail("a FOR counter must be a number variable such as `i` or `i%`, not a text variable like `i$`");
        }
        // An unsigned counter still counts down: its STEP keeps a sign.
        let step_type =
            if unsigned(counter_type) { integer_type(integer_width(counter_type), true) } else { counter_type };
        let (at_most, at_least) = if unsigned(counter_type) { ("beloweq", "aboveeq") } else { ("le", "ge") };
        let (start_value, start_type) = self.expression(start)?;
        let start_value = self.convert(start_value, start_type, counter_type)?;
        self.emit("store", Vec::new(), vec![destination.clone(), start_value]);
        let (end_value, end_type) = self.expression(end)?;
        let end_value = self.convert(end_value, end_type, counter_type)?;
        let end_place = self.compiler_temporary("$forEnd", counter_type)?;
        self.emit("store", Vec::new(), vec![Operand::Place(end_place), end_value]);
        let (step_value, step_type_of_source) = match step {
            Some(step) => self.expression(step)?,
            None => (Operand::Constant(INTEGER, Number::Integer(1)), INTEGER),
        };
        let step_value = self.convert(step_value, step_type_of_source, step_type)?;
        let step_place = self.compiler_temporary("$forStep", step_type)?;
        self.emit("store", Vec::new(), vec![Operand::Place(step_place), step_value]);

        let test_block = self.new_block();
        let positive_test = self.new_block();
        let negative_test = self.new_block();
        let body_block = self.new_block();
        let done_block = self.new_block();
        self.terminate("jump", Vec::new(), vec![test_block])?;
        self.select_block(test_block);
        let step_value = self.value(step_type);
        self.emit("load", vec![step_value], vec![Operand::Place(step_place)]);
        let direction = self.value(BOOLEAN);
        let zero = if matches!(step_type, SINGLE | DOUBLE) {
            self.floating_literal("0.0", step_type)?
        } else {
            Operand::Constant(step_type, Number::Integer(0))
        };
        self.emit("ge", vec![direction], vec![Operand::Value(step_value), zero]);
        self.terminate("branch", vec![Operand::Value(direction)], vec![positive_test, negative_test])?;

        self.select_block(positive_test);
        let counter_value = self.load_destination(counter)?;
        let end_value = self.value(counter_type);
        self.emit("load", vec![end_value], vec![Operand::Place(end_place)]);
        let within = self.value(BOOLEAN);
        self.emit(at_most, vec![within], vec![counter_value, Operand::Value(end_value)]);
        self.terminate("branch", vec![Operand::Value(within)], vec![body_block, done_block])?;

        self.select_block(negative_test);
        let counter_value = self.load_destination(counter)?;
        let end_value = self.value(counter_type);
        self.emit("load", vec![end_value], vec![Operand::Place(end_place)]);
        let within = self.value(BOOLEAN);
        self.emit(at_least, vec![within], vec![counter_value, Operand::Value(end_value)]);
        self.terminate("branch", vec![Operand::Value(within)], vec![body_block, done_block])?;

        self.select_block(body_block);
        self.exits.push((ExitTarget::For, done_block));
        self.loops.push((done_block, None));
        self.statement_list(body)?;
        let (_, step_block) = self.loops.pop().expect("pushed above");
        self.exits.pop();
        if let Some(step_block) = step_block {
            self.jump_if_open(step_block);
            self.select_block(step_block);
        }
        if self.block_open() {
            // NEXT is a statement: RESUME NEXT after the last of the body
            // continues here, not after the loop.
            self.end_statement();
            let counter_value = self.load_destination(counter)?;
            let step_value = self.value(step_type);
            self.emit("load", vec![step_value], vec![Operand::Place(step_place)]);
            let step_value = self.convert(Operand::Value(step_value), step_type, counter_type)?;
            let advanced = self.value(counter_type);
            let floating = matches!(counter_type, SINGLE | DOUBLE);
            self.emit(if floating { "fadd" } else { "add" }, vec![advanced], vec![counter_value, step_value]);
            if !floating {
                self.blocks[self.current_block].instructions.last_mut().expect("the add").nowrap = true;
            }
            self.emit("store", Vec::new(), vec![destination, Operand::Value(advanced)]);
            self.terminate("jump", Vec::new(), vec![test_block])?;
        }
        self.select_block(done_block);
        Ok(())
    }

    /// `FOR item IN iterable` as a FOR over a hidden index, which copies
    /// each element into `item` before the body: assigning `item` changes
    /// neither the iterable nor the iteration.
    fn for_each(
        &mut self,
        item: &Expr,
        iterable: &Expr,
        body: &[Statement],
    ) -> Result<(), SemanticError> {
        let Expr::Name(item_name, span) = item else {
            return self.fail("FOR … IN needs a variable");
        };
        let span = *span;
        let apply = |name: &str, arguments: Vec<Expr>| Expr::Apply { name: name.into(), arguments, span };
        let integer = |value: i64| Expr::Literal(Literal::Integer(value, TypeName::Integer), span);
        let returned = match self.array_call(iterable) {
            Some((name, _)) => {
                let element = match &self.detached_results[canonical(name)] {
                    TypeName::Array(element) => self.resolve_type(Some(element))?,
                    _ => unreachable!("an array call"),
                };
                let temporary = self.hidden_array(element, span)?;
                self.array_assignment(&temporary, iterable, span)?;
                Some(temporary)
            }
            None => None,
        };
        let named = returned.as_deref().or(self.array_name(iterable)).map(str::to_owned);
        let (index, first, last, step, element) = if let Some(array) = named {
            let array = &array;
            let (_, index) = self.hidden(INTEGER)?;
            let whole = Expr::Name(array.clone(), span);
            let element = apply(array, vec![index.clone()]);
            (index, apply("LBOUND", vec![whole.clone()]), apply("UBOUND", vec![whole]), None, element)
        } else if let Some(arguments) = self.range_arguments(iterable) {
            let item_type = self.variable(item_name)?.type_id;
            if !integral(item_type) || item_type == BOOLEAN {
                return self.fail("FOR … IN RANGE needs an integer variable");
            }
            // Each bound is evaluated once, in order; STEP is read twice.
            let mut held = Vec::new();
            for argument in arguments {
                held.push(self.once(argument)?);
            }
            let (first, stop, step) = match held.as_slice() {
                [stop] => (integer(0), stop.clone(), None),
                [first, stop] => (first.clone(), stop.clone(), None),
                [first, stop, step] => (first.clone(), stop.clone(), Some(step.clone())),
                _ => return self.fail("RANGE takes one to three arguments"),
            };
            // RANGE stops before `stop`; FOR runs through its end.
            let toward = match &step {
                Some(step) => apply("SGN", vec![step.clone()]),
                None => integer(1),
            };
            let last = Expr::Binary { op: Binary::Subtract, left: Box::new(stop), right: Box::new(toward), span };
            let (_, index) = self.hidden(item_type)?;
            (index.clone(), first, last, step, index)
        } else {
            // A string is copied first, so the body cannot change it.
            let text = self.hidden_variable(TypeName::String, span)?;
            let (place, type_id) = self.destination(&text)?;
            self.string_assignment(place, type_id, iterable)?;
            let (_, index) = self.hidden(INTEGER)?;
            let element = apply("MID$", vec![text.clone(), index.clone(), integer(1)]);
            (index, integer(1), apply("LEN", vec![text]), None, element)
        };
        let mut statements = vec![Statement::Assign { target: item.clone(), value: element, span }];
        statements.extend(body.iter().cloned());
        self.for_statement(&index, &first, &last, step.as_ref(), &statements)
    }

    /// RANGE's arguments, unless the program names something RANGE.
    fn range_arguments<'e>(
        &self,
        iterable: &'e Expr,
    ) -> Option<&'e [Expr]> {
        match iterable {
            Expr::Apply { name, arguments, .. }
                if name == "RANGE" && !self.signatures.contains_key("RANGE") && self.array(name).is_err() =>
            {
                Some(arguments)
            }
            _ => None,
        }
    }

    fn while_statement(
        &mut self,
        condition: &Expr,
        body: &[Statement],
    ) -> Result<(), SemanticError> {
        let test_block = self.new_block();
        let body_block = self.new_block();
        let done_block = self.new_block();
        self.terminate("jump", Vec::new(), vec![test_block])?;
        self.select_block(test_block);
        self.condition(condition, body_block, done_block, true)?;
        self.select_block(body_block);
        self.loops.push((done_block, Some(test_block)));
        self.statement_list(body)?;
        self.loops.pop();
        // WEND is a statement RESUME NEXT can reach.
        if self.block_open() {
            self.end_statement();
        }
        self.jump_if_open(test_block);
        self.select_block(done_block);
        Ok(())
    }

    fn do_statement(
        &mut self,
        pre: Option<&(bool, Expr)>,
        post: Option<&(bool, Expr)>,
        body: &[Statement],
    ) -> Result<(), SemanticError> {
        let test_block = self.new_block();
        let body_block = self.new_block();
        let done_block = self.new_block();
        if let Some((while_true, condition)) = pre {
            self.terminate("jump", Vec::new(), vec![test_block])?;
            self.select_block(test_block);
            self.condition(condition, body_block, done_block, *while_true)?;
        } else {
            self.terminate("jump", Vec::new(), vec![body_block])?;
        }
        self.select_block(body_block);
        let next = if pre.is_some() || post.is_some() { test_block } else { body_block };
        self.exits.push((ExitTarget::Do, done_block));
        self.loops.push((done_block, Some(next)));
        self.statement_list(body)?;
        self.loops.pop();
        self.exits.pop();
        // LOOP is a statement RESUME NEXT can reach.
        if self.block_open() {
            self.end_statement();
        }
        self.jump_if_open(next);
        if let Some((while_true, condition)) = post {
            self.select_block(test_block);
            self.condition(condition, body_block, done_block, *while_true)?;
        }
        self.select_block(done_block);
        Ok(())
    }

    fn condition(
        &mut self,
        expression: &Expr,
        true_target: u32,
        false_target: u32,
        while_true: bool,
    ) -> Result<(), SemanticError> {
        if let Expr::Unary { op: Unary::Not, operand, .. } = expression {
            // In a control context BC tests NOT by exchanging the operand's
            // successors. It does not materialize the integer complement:
            // NOT &h8000 is &h7fff and therefore cannot implement the common
            // `WHILE NOT (flags AND &h8000)` mask test. This also preserves
            // ordinary bitwise NOT when the expression is used as a value.
            return self.condition(operand, true_target, false_target, !while_true);
        }
        let condition = self.truth(expression)?;
        // A nested NOT is already an ordinary integer operation in the value
        // above.  It must not also exchange the final branch: doing both made
        // `(NOT Impact) AND OnScreen` false precisely when both terms were
        // true and skipped Gorillas' whole banana-animation loop.
        let targets = if while_true { vec![true_target, false_target] } else { vec![false_target, true_target] };
        self.terminate("branch", vec![condition], targets)
    }

    fn truth(
        &mut self,
        expression: &Expr,
    ) -> Result<Operand, SemanticError> {
        let (operand, type_id) = self.expression(expression)?;
        if matches!(type_id, INTEGER | LONG | BOOLEAN) {
            return Ok(operand);
        }
        if matches!(type_id, SINGLE | DOUBLE) {
            // BASIC conditions accept every numeric type. Keep the source
            // truth rule explicit: a floating value is true exactly when it
            // compares unequal to zero.
            let zero = self.floating_literal("0", type_id)?;
            let result = self.value(BOOLEAN);
            self.emit("ne", vec![result], vec![operand, zero]);
            return Ok(Operand::Value(result));
        }
        self.fail("an IF, WHILE or DO condition must be a comparison or a number; text cannot be tested directly (compare it: `a$ = \"yes\"`)")
    }

    fn load_destination(
        &mut self,
        expression: &Expr,
    ) -> Result<Operand, SemanticError> {
        let (place, type_id) = self.destination(expression)?;
        let value = self.value(type_id);
        self.emit("load", vec![value], vec![place]);
        Ok(Operand::Value(value))
    }

    fn subplace(
        &self,
        place: &Operand,
        offset: usize,
        type_id: u32,
    ) -> Result<Operand, SemanticError> {
        match place {
            Operand::Place(place) => Ok(Operand::Projection { place: *place, indices: Vec::new(), offset, type_id }),
            Operand::Element(place, indices) => {
                Ok(Operand::Projection { place: *place, indices: indices.clone(), offset, type_id })
            }
            Operand::Projection { place, indices, offset: base, .. } => {
                Ok(Operand::Projection { place: *place, indices: indices.clone(), offset: base + offset, type_id })
            }
            Operand::Indirect { base, offset: at, volatile, inbounds, .. } => Ok(Operand::Indirect {
                base: *base,
                offset: at + offset,
                type_id,
                volatile: *volatile,
                inbounds: *inbounds,
            }),
            Operand::Value(_) | Operand::Constant(_, _) => {
                self.fail("internal error: an aggregate copy operand is not a place")
            }
        }
    }

    /// Zero `width` bytes at `destination`.
    fn zero_aggregate(
        &mut self,
        destination: Operand,
        width: usize,
    ) -> Result<(), SemanticError> {
        let mut offset = 0;
        while offset < width {
            let type_id = match width - offset {
                4.. => LONG,
                2 | 3 => INTEGER,
                _ => BYTE,
            };
            let to = self.subplace(&destination, offset, type_id)?;
            self.emit("store", Vec::new(), vec![to, Operand::Constant(type_id, Number::Integer(0))]);
            offset += self.width(type_id);
        }
        Ok(())
    }

    fn aggregate_assignment(
        &mut self,
        destination: Operand,
        source: Operand,
        width: usize,
    ) -> Result<(), SemanticError> {
        // Load the complete source before storing anything. BYREF arguments
        // may alias, so interleaving chunks would corrupt an overlapping
        // assignment. LONG/INTEGER/BYTE chunks preserve every bit, including
        // record padding, without inventing a machine-width aggregate value.
        let mut loaded = Vec::new();
        let mut offset = 0;
        while offset < width {
            let remaining = width - offset;
            let type_id = if remaining >= 4 {
                LONG
            } else if remaining >= 2 {
                INTEGER
            } else {
                BYTE
            };
            let chunk = self.width(type_id);
            let from = self.subplace(&source, offset, type_id)?;
            let value = self.value(type_id);
            self.emit("load", vec![value], vec![from]);
            loaded.push((offset, type_id, value));
            offset += chunk;
        }
        for (offset, type_id, value) in loaded {
            let to = self.subplace(&destination, offset, type_id)?;
            self.emit("store", Vec::new(), vec![to, Operand::Value(value)]);
        }
        Ok(())
    }

    fn destination(
        &mut self,
        expression: &Expr,
    ) -> Result<(Operand, u32), SemanticError> {
        if let Some((name, arguments)) = self.record_call(expression) {
            let record = self.detached_call(name, arguments, expression.span())?.remove(0);
            return self.destination(&record);
        }
        match expression {
            Expr::Literal(Literal::String(text), _) => {
                let place = self.string_literal(text)?;
                Ok((Operand::Place(place), STRING))
            }
            Expr::Name(name, _) => {
                if self.constants.contains_key(canonical(name)) {
                    return self.fail(format!(
                        "`{name}` is a CONST, which never changes; use a variable if the value must change"
                    ));
                }
                // Inside FUNCTION f&, a bare f names the result, as f& does.
                if let (Some((place, type_id)), Some(result), None) =
                    (self.result_place, &self.result_name, suffix(name))
                {
                    if canonical(name) == result {
                        return Ok((Operand::Place(place), type_id));
                    }
                }
                let variable = self.variable(name)?;
                let operand = if let Some(base) = variable.indirect {
                    Operand::Indirect {
                        base,
                        offset: 0,
                        type_id: variable.type_id,
                        volatile: variable.volatile,
                        inbounds: false,
                    }
                } else {
                    Operand::Place(variable.place)
                };
                Ok((operand, variable.type_id))
            }
            Expr::Apply { name, arguments, .. } => {
                let variable = self.array(name)?;
                let element = variable.element.expect("an array has an element type");
                let has_descriptor = variable.descriptor.is_some() || variable.descriptor_place.is_some();
                if has_descriptor && variable.bounds.is_empty() {
                    let descriptor = self.descriptor_pointer(&variable)?;
                    let pointer = self.descriptor_element(descriptor, element, arguments, variable.descriptor_data)?;
                    self.note_access(pointer, name, &variable, arguments);
                    return Ok((
                        Operand::Indirect {
                            base: pointer,
                            offset: 0,
                            type_id: element,
                            volatile: false,
                            inbounds: true,
                        },
                        element,
                    ));
                }
                if arguments.len() != variable.bounds.len() {
                    return self.fail(format!("`{name}` is used with a different number of subscripts than it was dimensioned with; DIM {name}(...) says how many it has"));
                }
                let mut indices = Vec::new();
                for index in arguments {
                    let (mut operand, type_id) = self.subscript(index)?;
                    if !matches!(type_id, INTEGER | LONG | SINGLE | DOUBLE | BYTE) {
                        return self.fail(format!("array {name} subscript is not numeric"));
                    }
                    let type_id = if matches!(type_id, SINGLE | DOUBLE | BYTE) {
                        operand = self.convert(operand, type_id, INTEGER)?;
                        INTEGER
                    } else {
                        type_id
                    };
                    if self.options.checked_arrays {
                        let (lower, upper) = variable.bounds[indices.len()];
                        let long = |value: i64| Operand::Constant(LONG, Number::Integer(value));
                        self.subscript_checked(operand.clone(), type_id, long(lower), long(upper - lower + 1))?;
                    }
                    indices.push(operand);
                }
                Ok((Operand::Element(variable.place, indices), element))
            }
            Expr::Index { base, indices, .. } => {
                let (pointer, element) = self.indexed(base, indices)?;
                Ok((
                    Operand::Indirect { base: pointer, offset: 0, type_id: element, volatile: false, inbounds: true },
                    element,
                ))
            }
            Expr::Field { .. } => {
                let (base, offset, type_id) = self.projection(expression)?;
                let operand = match base {
                    ProjectionBase::Place(place, indices) => Operand::Projection { place, indices, offset, type_id },
                    ProjectionBase::Indirect(base, volatile, inbounds) => {
                        Operand::Indirect { base, offset, type_id, volatile, inbounds }
                    }
                };
                Ok((operand, type_id))
            }
            _ => self.fail("assignment target is not a variable or array element"),
        }
    }

    fn projection(
        &mut self,
        expression: &Expr,
    ) -> Result<(ProjectionBase, usize, u32), SemanticError> {
        if let Some((name, arguments)) = self.record_call(expression) {
            let record = self.detached_call(name, arguments, expression.span())?.remove(0);
            return self.projection(&record);
        }
        match expression {
            Expr::Name(name, _) => {
                let variable = self.variable(name)?;
                let base = variable
                    .indirect
                    .map(|base| ProjectionBase::Indirect(base, variable.volatile, false))
                    .unwrap_or_else(|| ProjectionBase::Place(variable.place, Vec::new()));
                Ok((base, 0, variable.type_id))
            }
            Expr::Apply { name, arguments, .. } => {
                let variable = self.array(name)?;
                let element = variable.element.expect("an array has an element type");
                let has_descriptor = variable.descriptor.is_some() || variable.descriptor_place.is_some();
                if has_descriptor && variable.bounds.is_empty() {
                    let descriptor = self.descriptor_pointer(&variable)?;
                    let pointer = self.descriptor_element(descriptor, element, arguments, variable.descriptor_data)?;
                    self.note_access(pointer, name, &variable, arguments);
                    return Ok((ProjectionBase::Indirect(pointer, false, true), 0, element));
                }
                if arguments.len() != variable.bounds.len() {
                    return self.fail(format!("`{name}` is used with a different number of subscripts than it was dimensioned with; DIM {name}(...) says how many it has"));
                }
                let mut indices = Vec::new();
                for index in arguments {
                    let (mut operand, type_id) = self.subscript(index)?;
                    if !matches!(type_id, INTEGER | LONG | SINGLE | DOUBLE | BYTE) {
                        return self.fail(format!("array {name} subscript is not numeric"));
                    }
                    let type_id = if matches!(type_id, SINGLE | DOUBLE | BYTE) {
                        operand = self.convert(operand, type_id, INTEGER)?;
                        INTEGER
                    } else {
                        type_id
                    };
                    if self.options.checked_arrays {
                        let (lower, upper) = variable.bounds[indices.len()];
                        let long = |value: i64| Operand::Constant(LONG, Number::Integer(value));
                        self.subscript_checked(operand.clone(), type_id, long(lower), long(upper - lower + 1))?;
                    }
                    indices.push(operand);
                }
                Ok((ProjectionBase::Place(variable.place, indices), 0, element))
            }
            Expr::Index { base, indices, .. } => {
                let (pointer, element) = self.indexed(base, indices)?;
                Ok((ProjectionBase::Indirect(pointer, false, true), 0, element))
            }
            Expr::Field { base, name, .. } => {
                let (base, offset, base_type) = self.projection(base)?;
                let udt = self
                    .udts
                    .values()
                    .find(|udt| udt.type_id == base_type)
                    .ok_or_else(
                        || SemanticError {
                            message: format!("field {name} is selected from non-record {}", self.name(base_type)),
                        },
                    )?;
                let field = udt
                    .fields
                    .get(canonical(name))
                    .cloned()
                    .ok_or_else(
                        || SemanticError {
                            message: format!("{} has no field {name}", self.name(base_type)),
                        },
                    )?;
                Ok((base, offset + field.offset, field.type_id))
            }
            _ => self.fail("internal error: a field base is not stored in a place"),
        }
    }

    fn indexed(
        &mut self,
        base: &Expr,
        indices: &[Expr],
    ) -> Result<(u32, u32), SemanticError> {
        let (projection, offset, array_type) = self.projection(base)?;
        let array = self
            .types
            .iter()
            .find(|one| one.id == array_type)
            .cloned()
            .ok_or_else(|| SemanticError { message: "unknown array type".into() })?;
        let Some(element) = array.element else {
            return self.fail(format!("{} is not an array", self.name(array_type)));
        };
        if indices.len() != array.bounds.len() {
            return self.fail(format!("{} has the wrong number of subscripts", array.name));
        }
        let location = match projection {
            ProjectionBase::Place(place, root_indices) => {
                Operand::Projection { place, indices: root_indices, offset, type_id: array_type }
            }
            ProjectionBase::Indirect(base, volatile, inbounds) => {
                Operand::Indirect { base, offset, type_id: array_type, volatile, inbounds }
            }
        };
        let array_pointer_type = self.pointer_type(array_type);
        let array_pointer = self.value(array_pointer_type);
        self.emit("address", vec![array_pointer], vec![location]);

        let dimensions: Vec<_> = self
            .record_dimensions(indices.len())
            .into_iter()
            .map(|dimension| (&indices[dimension], &array.bounds[dimension]))
            .collect();
        let mut linear = None;
        for (index, (lower, upper)) in dimensions {
            let (mut index, mut index_type) = self.subscript(index)?;
            if matches!(index_type, SINGLE | DOUBLE | BYTE) {
                index = self.convert(index, index_type, INTEGER)?;
                index_type = INTEGER;
            }
            let adjusted = self.value(index_type);
            self.emit("sub", vec![adjusted], vec![index, Operand::Constant(index_type, Number::Integer(*lower))]);
            linear = Some(if let Some(previous) = linear {
                let multiplied = self.value(index_type);
                self.emit(
                    "mul",
                    vec![multiplied],
                    vec![previous, Operand::Constant(index_type, Number::Integer(upper - lower + 1))],
                );
                let combined = self.value(index_type);
                self.emit("add", vec![combined], vec![Operand::Value(multiplied), Operand::Value(adjusted)]);
                Operand::Value(combined)
            } else {
                Operand::Value(adjusted)
            });
        }
        let linear = linear.expect("array has at least one dimension");
        let index_type = match linear {
            Operand::Value(value) => self
                .values
                .iter()
                .find_map(|(id, type_id)| (*id == value).then_some(*type_id))
                .expect("fresh index value"),
            _ => unreachable!(),
        };
        let bytes = self.value(index_type);
        self.emit(
            "mul",
            vec![bytes],
            vec![linear, Operand::Constant(index_type, Number::Integer(self.width(element) as i64))],
        );
        let element_pointer_type = self.pointer_type(element);
        let pointer = self.value(element_pointer_type);
        self.emit("ptr_offset", vec![pointer], vec![Operand::Value(array_pointer), Operand::Value(bytes)]);
        Ok((pointer, element))
    }

    /// The array `variable`, named `name` in this procedure, as the placement
    /// model knows it.
    fn array_identity(
        &self,
        name: &str,
        variable: &Variable,
    ) -> placement::Array {
        let procedure = self.procedure_key.clone();
        let formal = variable.descriptor_place.is_none() && variable.descriptor.is_some();
        match self.usage.formals.get(&(procedure.clone(), array_key(name))) {
            Some(&position) if formal => placement::Array::Formal(procedure, position),
            _ => placement::Array::Local(procedure, array_key(name)),
        }
    }

    fn note_access(
        &mut self,
        pointer: u32,
        name: &str,
        variable: &Variable,
        subscripts: &[Expr],
    ) {
        let array = self.array_identity(name, variable);
        let (mut names, composite) = placement::subscripts(subscripts);
        // A named constant is no register.
        names.retain(|name| {
            !self.constants.contains_key(name.as_str()) && !self.constants.contains_key(&name.to_ascii_lowercase())
        });
        let procedure = self.procedure_key.clone();
        self.usage.accesses.push(placement::Access { procedure, pointer, array, names, composite });
    }

    fn descriptor_element(
        &mut self,
        descriptor: u32,
        element: u32,
        indices: &[Expr],
        address: &'static str,
    ) -> Result<u32, SemanticError> {
        if indices.is_empty() {
            return self.fail("array element requires at least one subscript");
        }
        // Where there is one space every array is one run of memory a pointer
        // reaches: its origin pointer and the subscripts' offset, as
        // wide as an element number may be.
        let address = if self.options.one_space() { "flat" } else { address };
        let pointer_type = match address {
            "near" | "flat" => self.pointer_type(element),
            "split_far" => self.far_pointer_type(element),
            _ => self.whole_pointer_type(element),
        };
        let offset_type = if matches!(address, "near" | "split_far") { INTEGER } else { LONG };
        // Evaluate every subscript, in source order, before reading any
        // descriptor field: a subscript can call a function that REDIMs.
        let mut subscripts = Vec::new();
        for index in indices {
            // A subscript is an INTEGER, as BC passes one.
            let (index, index_type) = self.subscript(index)?;
            let index = self.convert(index, index_type, INTEGER)?;
            subscripts.push(self.convert(index, INTEGER, offset_type)?);
        }
        if self.options.checked_arrays {
            self.descriptor_checked(descriptor, &subscripts, offset_type)?;
        }
        // A huge array's offset at +0Ah wraps at 64K, so its lower bounds
        // are subtracted here and its elements counted from the data at +0.
        let huge = address == "split_huge";
        let linear = Some(self.element_number(descriptor, &subscripts, offset_type, huge)?);
        let bytes = self.value(offset_type);
        self.emit(
            "mul",
            vec![bytes],
            vec![
                linear.expect("non-empty indices"),
                Operand::Constant(offset_type, Number::Integer(self.width(element) as i64)),
            ],
        );
        // Evaluate subscripts before reading descriptor fields. A subscript
        // can call a function, and that call may REDIM an aliased descriptor.
        let pointer = if address == "split_far" {
            // In the ordinary QB/PDS/VBDOS memory model AD+0Ah is already
            // adjusted for every declared lower bound. BC adds the scaled
            // subscript to that 16-bit offset and retains AD+2 as the selector;
            // it does not normalize this as a huge pointer. /AH arrays need a
            // distinct descriptor/address policy when that dialect option is
            // introduced rather than changing this default-memory-model rule.
            let layout = self.ad();
            let selector =
                self.descriptor_field(descriptor, layout.selector.expect("a far array has a selector"), INTEGER);
            let adjusted = self.descriptor_field(descriptor, layout.origin, INTEGER);
            let offset = self.value(INTEGER);
            self.emit("add", vec![offset], vec![Operand::Value(adjusted), Operand::Value(bytes)]);
            self.tag_last(Tag::ElementOffset { descriptor, origin: Some(adjusted) });
            let pointer = self.value(pointer_type);
            self.emit("concat", vec![pointer], vec![Operand::Value(selector), Operand::Value(offset)]);
            pointer
        } else {
            let data = self.descriptor_data_pointer(descriptor, pointer_type, address);
            let pointer = self.value(pointer_type);
            self.emit("ptr_offset", vec![pointer], vec![Operand::Value(data), Operand::Value(bytes)]);
            // Only a near pointer is the +0Ah offset itself; a whole pointer
            // is +0's offset and selector.
            let origin = matches!(address, "near" | "flat").then_some(data);
            self.tag_last(Tag::ElementOffset { descriptor, origin });
            pointer
        };
        Ok(pointer)
    }

    /// /D: ERROR 9, Subscript out of range, unless the array is allocated
    /// and each subscript is within its dimension, as B$HARY checks.
    fn descriptor_checked(
        &mut self,
        descriptor: u32,
        subscripts: &[Operand],
        offset_type: u32,
    ) -> Result<(), SemanticError> {
        // Without elements the selector is 0, or the data pointer where there
        // is none.
        let layout = self.ad();
        let (probe, probe_type) = match layout.selector {
            Some(at) => (self.descriptor_field(descriptor, at, INTEGER), INTEGER),
            None => {
                let pointer_type = self.pointer_type(VOID);
                (self.descriptor_field(descriptor, layout.data, pointer_type), pointer_type)
            }
        };
        let unallocated = self.computed(
            "eq",
            BOOLEAN,
            vec![Operand::Value(probe), Operand::Constant(probe_type, Number::Integer(0))],
        );
        self.raise_if(unallocated, 9)?;
        for (record, dimension) in self.record_dimensions(subscripts.len()).into_iter().enumerate() {
            let word = self.word_type();
            let lower = self.descriptor_field(descriptor, self.ad().lower(record), word);
            let lower = self.convert(Operand::Value(lower), word, LONG)?;
            // A count is unsigned: 8000h is 32768 elements, not -32768.
            let unsigned = integer_type(self.width(word), false);
            let count = self.descriptor_field(descriptor, self.ad().count(record), unsigned);
            let count = self.convert(Operand::Value(count), unsigned, LONG)?;
            self.subscript_checked(subscripts[dimension].clone(), offset_type, lower, count)?;
        }
        Ok(())
    }

    /// ERROR 9 unless `subscript` of `type_id` less `lower` is below `count`,
    /// both LONG, the offset compared unsigned.
    fn subscript_checked(
        &mut self,
        subscript: Operand,
        type_id: u32,
        lower: Operand,
        count: Operand,
    ) -> Result<(), SemanticError> {
        let subscript = self.convert(subscript, type_id, LONG)?;
        // One unsigned compare: a negative offset is above any count below
        // 2^31, as clang's EmitBoundsCheckImpl compares (CGExpr.cpp).
        let from = self.computed("sub", LONG, vec![subscript, lower]);
        let from = self.convert(from, LONG, UNSIGNED_LONG)?;
        let count = self.convert(count, LONG, UNSIGNED_LONG)?;
        let outside = self.computed("aboveeq", BOOLEAN, vec![from, count]);
        self.raise_if(outside, 9)
    }

    /// An array subscript's value and numeric type.
    /// An array subscript. A sized integer widens to INTEGER or LONG.
    fn subscript(
        &mut self,
        index: &Expr,
    ) -> Result<(Operand, u32), SemanticError> {
        let line = index.span().line;
        let (mut index, mut index_type) = self.expression(index)?;
        if sized_integer(index_type) {
            let widened = if integer_width(index_type) == 1 { INTEGER } else { LONG };
            index = self.convert(index, index_type, widened)?;
            index_type = widened;
        }
        if !matches!(index_type, INTEGER | LONG | SINGLE | DOUBLE | BYTE) {
            return self.fail(format!(
                "line {} array subscript is {} rather than numeric",
                line,
                self.name(index_type)
            ));
        }
        Ok((index, index_type))
    }

    /// The element number of `subscripts`, one per source dimension, from
    /// the descriptor's counts: record 0's subscript is the most significant.
    /// The lower bounds are in the adjusted offset at +0Ah, else `lower`
    /// subtracts each.
    fn element_number(
        &mut self,
        descriptor: u32,
        subscripts: &[Operand],
        offset_type: u32,
        lower: bool,
    ) -> Result<Operand, SemanticError> {
        let mut linear: Option<Operand> = None;
        for (record, dimension) in self.record_dimensions(subscripts.len()).into_iter().enumerate() {
            let mut subscript = subscripts[dimension].clone();
            if lower {
                let word = self.word_type();
                let bound = self.descriptor_field(descriptor, self.ad().lower(record), word);
                let bound = self.convert(Operand::Value(bound), word, offset_type)?;
                let from = self.value(offset_type);
                self.emit("sub", vec![from], vec![subscript, bound]);
                subscript = Operand::Value(from);
            }
            linear = Some(match linear {
                None => subscript,
                Some(previous) => {
                    let word = self.word_type();
                    let count = self.descriptor_field(descriptor, self.ad().count(record), word);
                    let count = self.convert(Operand::Value(count), word, offset_type)?;
                    let multiplied = self.value(offset_type);
                    self.emit("mul", vec![multiplied], vec![previous, count]);
                    let combined = self.value(offset_type);
                    self.emit("add", vec![combined], vec![Operand::Value(multiplied), subscript]);
                    Operand::Value(combined)
                }
            });
        }
        Ok(linear.expect("an element has a subscript"))
    }

    fn descriptor_data_pointer(
        &mut self,
        descriptor: u32,
        pointer_type: u32,
        address: &'static str,
    ) -> u32 {
        let key = (descriptor, pointer_type, address);
        if let Some(data) = self.descriptor_bases.get(&key) {
            return *data;
        }
        // A near STRING-array descriptor carries only its already-adjusted
        // data offset at +0Ah. Whole-pointer descriptor policies, when added,
        // use their explicit pointer at +0 instead.
        let layout = self.ad();
        let data = self.descriptor_field(
            descriptor,
            if matches!(address, "near" | "flat") { layout.origin } else { layout.data },
            pointer_type,
        );
        self.descriptor_bases.insert(key, data);
        data
    }

    fn descriptor_field(
        &mut self,
        descriptor: u32,
        offset: usize,
        type_id: u32,
    ) -> u32 {
        let key = (descriptor, offset, type_id);
        if let Some(value) = self.descriptor_fields.get(&key) {
            return *value;
        }
        let value = self.value(type_id);
        self.emit(
            "load",
            vec![value],
            vec![Operand::Indirect { base: descriptor, offset, type_id, volatile: false, inbounds: false }],
        );
        if let Some(field) = Slot::at(&self.ad(), offset) {
            self.tag_last(Tag::DescriptorField { descriptor, field });
        }
        self.descriptor_fields.insert(key, value);
        value
    }

    /// A count, a length or a position as the program and the runtime pass it:
    /// a constant of the word type.
    fn count(
        &self,
        value: i64,
    ) -> Operand {
        Operand::Constant(self.word_type(), Number::Integer(value))
    }

    /// The largest count: BC's omitted MID$ length, a signed word's largest
    /// value.
    fn largest_count(&self) -> i64 {
        let bits = 8 * self.options.near() as u32;
        if bits >= 64 { i64::MAX } else { (1i64 << (bits - 1)) - 1 }
    }

    /// The type of a descriptor's count, lower bound and element size: a signed
    /// word of the target.
    fn word_type(&self) -> u32 {
        if self.options.one_space() { integer_type(self.options.near(), true) } else { INTEGER }
    }

    /// Where an array descriptor keeps what.
    fn ad(&self) -> AdLayout {
        AdLayout::of(&self.options)
    }

    fn invalidate_descriptor_cache(&mut self) {
        self.descriptor_bases.clear();
        self.descriptor_fields.clear();
    }

    fn descriptor_pointer(
        &mut self,
        variable: &Variable,
    ) -> Result<u32, SemanticError> {
        if let Some(value) = variable.descriptor {
            return Ok(value);
        }
        let place = variable
            .descriptor_place
            .ok_or_else(|| SemanticError { message: "array has no descriptor identity".into() })?;
        let descriptor_type =
            self.places.iter().find_map(|one| (one.id == place).then_some(one.type_id)).ok_or_else(|| {
                SemanticError { message: "array descriptor place is not visible in this procedure".into() }
            })?;
        let pointer_type = self.pointer_type(descriptor_type);
        let pointer = self.value(pointer_type);
        self.emit("address", vec![pointer], vec![Operand::Place(place)]);
        Ok(pointer)
    }

    /// The runtime entry that reads a string item into a string of `width`
    /// bytes (0: a variable one). The Microsoft runtimes' B$RDSD takes
    /// both; the llrm C runtime keeps B$RDSD for the variable string, so a
    /// program without a fixed-string READ links nothing more, and reads a
    /// fixed one with B$RDFS.
    fn read_string_entry(
        &self,
        width: usize,
    ) -> &'static str {
        if width > 0 && self.runtime == "llrm" { "B$RDFS" } else { "B$RDSD" }
    }

    fn string_width(
        &self,
        type_id: u32,
    ) -> Option<usize> {
        let type_ = self.types.iter().find(|one| one.id == type_id)?;
        (type_id == STRING || (type_.kind == "opaque" && type_.name.starts_with("string*")))
            .then_some(if type_id == STRING { 0 } else { type_.width })
    }

    fn far_address(
        &mut self,
        place: Operand,
        type_id: u32,
    ) -> u32 {
        if let Operand::Place(place_id) = &place {
            let far_static = self
                .places
                .iter()
                .find(|one| one.id == *place_id && one.storage == "static")
                .and_then(|one| self.data.iter().find(|data| data.id == one.symbol))
                .is_some_and(|data| matches!(data.address, "far" | "huge"));
            if far_static {
                // A far object's offset and selector are independent HIR
                // values. VBDOS records the shared FSL_CONST selector in a
                // relocated DGROUP word; loading that word keeps the segment
                // fact explicit without teaching MIR or the backend a BASIC
                // literal convention.
                let offset_type = self.pointer_type(type_id);
                let near = self.value(offset_type);
                self.emit("address", vec![near], vec![place.clone()]);
                let offset = self.value(INTEGER);
                self.emit("pointer_offset", vec![offset], vec![Operand::Value(near)]);
                let selector_place = self.far_string_segment_place();
                let selector = self.value(INTEGER);
                self.emit("load", vec![selector], vec![Operand::Place(selector_place)]);
                let pointer_type = self.far_pointer_type(type_id);
                let address = self.value(pointer_type);
                self.emit("concat", vec![address], vec![Operand::Value(selector), Operand::Value(offset)]);
                return address;
            }
        }
        if let Operand::Indirect { base, offset, .. } = &place {
            if self
                .values
                .iter()
                .find_map(|(id, pointer)| (*id == *base).then_some(*pointer))
                .is_some_and(|pointer| self.width(pointer) == 4)
            {
                if *offset == 0 {
                    return *base;
                }
                let pointer_type = self.far_pointer_type(type_id);
                let address = self.value(pointer_type);
                self.emit(
                    "ptr_offset",
                    vec![address],
                    vec![Operand::Value(*base), Operand::Constant(LONG, Number::Integer(*offset as i64))],
                );
                return address;
            }
        }
        let pointer_type = self.far_pointer_type(type_id);
        let address = self.value(pointer_type);
        self.emit("address", vec![address], vec![place]);
        address
    }

    fn far_string_segment_place(&mut self) -> u32 {
        let symbol = self.far_string_segment_symbol.expect("far string payload has a selector word");
        if let Some(place) = self.places.iter().find(|place| place.storage == "static" && place.symbol == symbol) {
            return place.id;
        }
        let place = self.next_place;
        self.next_place += 1;
        self.places.push(Place {
            volatile: false,
            id: place,
            name: "$fslSegment".into(),
            type_id: INTEGER,
            offset: 0,
            extent: 2,
            storage: "static",
            symbol,
        });
        place
    }

    fn near_string_address(
        &mut self,
        place: Operand,
    ) -> Operand {
        if let Operand::Indirect { base, offset: 0, .. } = &place {
            // Where far pointers are near ones a 4-byte descriptor pointer is
            // the near pointer.
            if !self.options.one_space()
                && self
                    .values
                    .iter()
                    .find_map(|(id, pointer)| (*id == *base).then_some(*pointer))
                    .is_some_and(|pointer| self.width(pointer) == 4)
            {
                // VBDOS array descriptors carry a whole data pointer, but
                // dynamic STRING descriptors are allocated in the near string
                // arena. BC deliberately passes only the computed offset to
                // SASS/FLEN/SCMP (common.bas 0066..0076 and 01e7..01f9).
                let offset = self.value(INTEGER);
                self.emit("pointer_offset", vec![offset], vec![Operand::Value(*base)]);
                return Operand::Value(offset);
            }
        }
        let pointer_type = self.pointer_type(STRING);
        let address = self.value(pointer_type);
        self.emit("address", vec![address], vec![place]);
        Operand::Value(address)
    }

    /// The text of a CONST's string value; BC takes only a literal.
    fn string_constant(
        &self,
        expression: &Expr,
    ) -> Option<String> {
        match expression {
            Expr::Literal(Literal::String(text), _) => Some(text.clone()),
            _ => None,
        }
    }

    /// A use of a string constant is its literal.
    fn string_constant_use(
        &self,
        expression: &Expr,
    ) -> Option<Expr> {
        let Expr::Name(name, span) = expression else { return None };
        let text = self.string_constants.get(canonical(name))?;
        Some(Expr::Literal(Literal::String(text.clone()), *span))
    }

    fn string_assignment(
        &mut self,
        destination: Operand,
        destination_type: u32,
        source: &Expr,
    ) -> Result<(), SemanticError> {
        let constant_source = self.string_constant_use(source);
        let source = constant_source.as_ref().unwrap_or(source);
        let destination_width = self
            .string_width(destination_type)
            .ok_or_else(|| SemanticError { message: "string assignment destination lost its type".into() })?;
        if destination_width == 0 {
            // Dynamic string expressions are represented by the near address
            // of their four-byte descriptor.  This is also exactly what the
            // measured string runtimes return in AX.  Keep that expression
            // value distinct from the descriptor object itself: treating a
            // STRING value as four returned bytes would invent an AX:DX ABI.
            let destination_address = self.near_string_address(destination);
            let source_address = self.string_descriptor(source)?;
            self.emit_runtime_call("B$SASS", Vec::new(), vec![source_address, destination_address]);
            return Ok(());
        }
        let destination = self.far_address(destination, destination_type);
        let descriptor_result = match source {
            Expr::Name(name, _) => self.bare_function_type(name) == Some(STRING),
            Expr::Apply { name, .. } => {
                self.intrinsic(name).is_some_and(|intrinsic| intrinsic.result == ResultClass::String)
                    || self.signatures.get(canonical(name)).is_some_and(|signature| signature.result == Some(STRING))
            }
            Expr::Binary { op: Binary::Add, left, right, .. } => self.string_syntax(left) && self.string_syntax(right),
            // Far-string runtimes (VBDOS): BC hands B$ASSN the literal's
            // descriptor with a source length of 0, as for any string value;
            // the bytes-and-length form reads the wrong bytes there.
            Expr::Literal(Literal::String(text), _) => {
                !text.is_empty() && llrm_qbruntime::semantics::descriptor(&self.runtime, self.options.near()).is_none()
            }
            _ => false,
        };
        if descriptor_result {
            let descriptor = self.string_descriptor(source)?;
            let source = self.far_descriptor(descriptor)?;
            self.emit_runtime_call(
                "B$ASSN",
                Vec::new(),
                vec![source, self.count(0), Operand::Value(destination), self.count(destination_width as i64)],
            );
            self.filled(2, destination_width);
            return Ok(());
        }
        let (source_place, source_type, source_width) = match source {
            Expr::Literal(Literal::String(text), _) if !text.is_empty() => {
                let (_, payload, payload_type) = self.string_literal_places(text)?;
                (Operand::Place(payload), payload_type, text.len())
            }
            Expr::Literal(Literal::String(text), _) => {
                let descriptor = self.string_literal(text)?;
                (Operand::Place(descriptor), STRING, 0)
            }
            _ => {
                let (place, type_id) = self.destination(source)?;
                let width = self
                    .string_width(type_id)
                    .ok_or_else(
                        || SemanticError {
                            message: "string assignment source is not a string place".into(),
                        },
                    )?;
                (place, type_id, width)
            }
        };
        let source = self.far_address(source_place, source_type);
        self.emit_runtime_call(
            "B$ASSN",
            Vec::new(),
            vec![
                Operand::Value(source),
                self.count(source_width as i64),
                Operand::Value(destination),
                self.count(destination_width as i64),
            ],
        );
        self.filled(2, destination_width);
        Ok(())
    }

    fn mid_assignment(
        &mut self,
        arguments: &[Expr],
        source: &Expr,
    ) -> Result<(), SemanticError> {
        if !(2..=3).contains(&arguments.len()) {
            return self.fail("MID$ assignment expects a destination, start, and optional length");
        }
        let (destination, destination_type) = self.destination(&arguments[0])?;
        let destination_width = self
            .string_width(destination_type)
            .ok_or_else(|| SemanticError { message: "MID$ assignment destination must be a string".into() })?;
        let destination = self.far_address(destination, destination_type);
        let source = self.string_descriptor(source)?;
        let (start, start_type) = self.expression(&arguments[1])?;
        let word = self.word_type();
        let start = self.convert(start, start_type, word)?;
        let maximum = if let Some(length) = arguments.get(2) {
            let (length, length_type) = self.expression(length)?;
            self.convert(length, length_type, word)?
        } else {
            self.count(self.largest_count())
        };
        self.emit_runtime_call(
            "B$SMID",
            Vec::new(),
            vec![Operand::Value(destination), self.count(destination_width as i64), source, maximum, start],
        );
        Ok(())
    }

    fn far_descriptor(
        &mut self,
        descriptor: Operand,
    ) -> Result<Operand, SemanticError> {
        let Operand::Value(descriptor) = descriptor else {
            return self.fail("internal error: a string descriptor is not a value");
        };
        let symbol = self.next_data;
        self.next_data += 1;
        self.data.push(DataObject {
            align: 1,
            id: symbol,
            name: format!("$ds{symbol}"),
            bytes: vec![0, 0],
            readonly: true,
            relocations: Vec::new(),
            linkage: "internal",
            address: "near",
            common: false,
        });
        let place = self.next_place;
        self.next_place += 1;
        self.places.push(Place {
            volatile: false,
            id: place,
            name: format!("$ds{symbol}"),
            type_id: INTEGER,
            offset: 0,
            extent: 2,
            storage: "static",
            symbol,
        });
        let anchor_type = self.far_pointer_type(INTEGER);
        let anchor = self.value(anchor_type);
        self.emit("address", vec![anchor], vec![Operand::Place(place)]);
        let segment = self.value(INTEGER);
        self.emit("pointer_segment", vec![segment], vec![Operand::Value(anchor)]);
        let offset = self.value(INTEGER);
        self.emit("pointer_offset", vec![offset], vec![Operand::Value(descriptor)]);
        let pointer_type = self.far_pointer_type(STRING);
        let far = self.value(pointer_type);
        self.emit("concat", vec![far], vec![Operand::Value(segment), Operand::Value(offset)]);
        Ok(Operand::Value(far))
    }

    /// The descriptor of no string. Offset 0 of the 16-bit data segment holds
    /// zeros, so BC passes 0; where there is one space, address 0 is
    /// whatever the machine keeps there, and the empty literal's descriptor
    /// stands in.
    fn null_descriptor(
        &mut self,
        span: Span,
    ) -> Result<Operand, SemanticError> {
        if self.options.one_space() {
            return self.string_descriptor(&Expr::Literal(Literal::String(String::new()), span));
        }
        Ok(Operand::Constant(INTEGER, Number::Integer(0)))
    }

    fn string_descriptor(
        &mut self,
        expression: &Expr,
    ) -> Result<Operand, SemanticError> {
        if let Some(literal) = self.string_constant_use(expression) {
            return self.string_descriptor(&literal);
        }
        if let Expr::Slice { base, start, end, step, span } = expression {
            let call = slice_call("SLICE$", base, start, end, step, Vec::new(), *span);
            return self.string_descriptor(&call);
        }
        if let Expr::Conditional { condition, then, otherwise, .. } = expression {
            let arms = self.arms(condition, then, otherwise, true)?;
            let pointer_type = self.pointer_type(STRING);
            return self.join(arms, pointer_type);
        }
        if let Expr::Unary { op: Unary::Grouped, operand, .. } = expression {
            return self.string_descriptor(operand);
        }
        if let Expr::Name(name, _) = expression {
            if let Some(intrinsic) = self.intrinsic(name) {
                if intrinsic.accepts(0) {
                    if let Lowering::RuntimeString(callee) = intrinsic.lowering {
                        let pointer_type = self.pointer_type(STRING);
                        let result = self.value(pointer_type);
                        self.emit_runtime_call(callee, vec![result], Vec::new());
                        return Ok(Operand::Value(result));
                    }
                }
            }
            if self.intrinsic(name).is_some_and(|intrinsic| intrinsic.lowering == Lowering::CommandLine) {
                let pointer_type = self.pointer_type(STRING);
                let result = self.value(pointer_type);
                self.emit_runtime_call("B$FCMD", vec![result], Vec::new());
                return Ok(Operand::Value(result));
            }
            if self.bare_function_type(name) == Some(STRING) {
                let Some((result, _)) = self.call(name, &[], true)? else {
                    unreachable!("STRING function has a result")
                };
                return Ok(result);
            }
        }
        if let Expr::Binary { op: Binary::Add, left, right, .. } = expression {
            if self.string_syntax(left) && self.string_syntax(right) {
                let left = self.string_descriptor(left)?;
                let right = self.string_descriptor(right)?;
                let pointer_type = self.pointer_type(STRING);
                let result = self.value(pointer_type);
                self.emit_runtime_call("B$SCAT", vec![result], vec![left, right]);
                return Ok(Operand::Value(result));
            }
        }
        if let Expr::Apply { name, arguments, .. } = expression {
            let intrinsic = self.intrinsic(name);
            let name = canonical(name);
            if let Some(intrinsic) = intrinsic {
                if !intrinsic.accepts(arguments.len()) {
                    return self.fail(format!(
                        "{}$ expects {}",
                        name,
                        arity_description(intrinsic.min_arity, intrinsic.max_arity)
                    ));
                }
            }
            if intrinsic.is_some_and(|one| one.lowering == Lowering::FormatField) {
                return self.format_field(arguments);
            }
            if intrinsic.is_some_and(|one| one.lowering == Lowering::VarptrString) {
                return self.varptr_string(arguments);
            }
            let runtime = intrinsic.and_then(|intrinsic| match intrinsic.lowering {
                Lowering::RuntimeString(callee) => Some(callee),
                Lowering::Character => Some("B$FCHR"),
                Lowering::Mid => Some("B$FMID"),
                Lowering::Left => Some("B$LEFT"),
                Lowering::Right => Some("B$RGHT"),
                _ => None,
            });
            if let Some(callee) = runtime {
                let mut operands = Vec::new();
                match intrinsic.unwrap().lowering {
                    Lowering::Character => {
                        let (value, type_id) = self.expression(&arguments[0])?;
                        operands.push(self.convert(value, type_id, INTEGER)?);
                    }
                    Lowering::Mid => {
                        operands.push(self.string_descriptor(&arguments[0])?);
                        let word = self.word_type();
                        let (start, start_type) = self.expression(&arguments[1])?;
                        operands.push(self.convert(start, start_type, word)?);
                        if let Some(length) = arguments.get(2) {
                            let (length, length_type) = self.expression(length)?;
                            operands.push(self.convert(length, length_type, word)?);
                        } else {
                            // BC spells the omitted count as the largest
                            // positive INTEGER; FMID clips it to the source.
                            operands.push(self.count(self.largest_count()));
                        }
                    }
                    Lowering::Left | Lowering::Right => {
                        operands.push(self.string_descriptor(&arguments[0])?);
                        let (length, length_type) = self.expression(&arguments[1])?;
                        let word = self.word_type();
                        operands.push(self.convert(length, length_type, word)?);
                    }
                    Lowering::RuntimeString(_) => {
                        operands.push(self.string_descriptor(&arguments[0])?);
                    }
                    _ => unreachable!("runtime was selected from this lowering"),
                }
                let pointer_type = self.pointer_type(STRING);
                let result = self.value(pointer_type);
                self.emit_runtime_call(callee, vec![result], operands);
                return Ok(Operand::Value(result));
            }
            if intrinsic.is_some_and(|one| one.lowering == Lowering::StringFill) {
                let (length, length_type) = self.expression(&arguments[0])?;
                let word = self.word_type();
                let length = self.convert(length, length_type, word)?;
                let (callee, repeated) = if self.string_syntax(&arguments[1]) {
                    ("B$STRS", self.string_descriptor(&arguments[1])?)
                } else {
                    let (value, type_id) = self.expression(&arguments[1])?;
                    ("B$STRI", self.convert(value, type_id, INTEGER)?)
                };
                let pointer_type = self.pointer_type(STRING);
                let result = self.value(pointer_type);
                self.emit_runtime_call(callee, vec![result], vec![length, repeated]);
                return Ok(Operand::Value(result));
            }
            if intrinsic.is_some_and(|one| one.lowering == Lowering::InputText) {
                // INPUT$(n [, [#]channel]): n characters from the keyboard, or
                // from a file; B$FINP(count, channel), 0 the keyboard.
                let (count, count_type) = self.expression(&arguments[0])?;
                let count = self.convert(count, count_type, INTEGER)?;
                let channel = match arguments.get(1) {
                    Some(channel) => {
                        let (channel, channel_type) = self.expression(channel)?;
                        self.convert(channel, channel_type, INTEGER)?
                    }
                    None => Operand::Constant(INTEGER, Number::Integer(0)),
                };
                let pointer_type = self.pointer_type(STRING);
                let result = self.value(pointer_type);
                self.emit_runtime_call("B$FINP", vec![result], vec![count, channel]);
                return Ok(Operand::Value(result));
            }
            if intrinsic.is_some_and(|one| one.lowering == Lowering::Space) {
                let (count, type_id) = self.expression(&arguments[0])?;
                let word = self.word_type();
                let count = self.convert(count, type_id, word)?;
                let pointer_type = self.pointer_type(STRING);
                let result = self.value(pointer_type);
                self.emit_runtime_call("B$SPAC", vec![result], vec![count]);
                return Ok(Operand::Value(result));
            }
            if intrinsic.is_some_and(|one| one.lowering == Lowering::Environ) {
                let (callee, argument) = if self.string_syntax(&arguments[0]) {
                    ("B$FEVS", self.string_descriptor(&arguments[0])?)
                } else {
                    let (value, type_id) = self.expression(&arguments[0])?;
                    ("B$FEVI", self.convert(value, type_id, INTEGER)?)
                };
                let pointer_type = self.pointer_type(STRING);
                let result = self.value(pointer_type);
                self.emit_runtime_call(callee, vec![result], vec![argument]);
                return Ok(Operand::Value(result));
            }
            if intrinsic.is_some_and(|one| one.lowering == Lowering::Directory) {
                // VBDOS uses the same FDR1 entry for a new search and for
                // continuation: a descriptor starts a search, while the null
                // descriptor spells DIR$("").  The result is a temporary
                // near string descriptor in AX, like the other string
                // functions.  Keep the filesystem/heap effects on the call.
                let argument = match &arguments[0] {
                    Expr::Literal(Literal::String(text), span) if text.is_empty() => self.null_descriptor(*span)?,
                    expression => self.string_descriptor(expression)?,
                };
                let pointer_type = self.pointer_type(STRING);
                let result = self.value(pointer_type);
                self.emit_runtime_call("B$FDR1", vec![result], vec![argument]);
                return Ok(Operand::Value(result));
            }
            if intrinsic.is_some_and(|one| one.lowering == Lowering::StringNumber) {
                let (mut operand, type_id) = self.numeric_argument(&arguments[0])?;
                let callee = match type_id {
                    INTEGER | BOOLEAN | BYTE => "B$STI2",
                    LONG => "B$STI4",
                    SINGLE => "B$STR4",
                    DOUBLE => "B$STR8",
                    CURRENCY => "B$STCY",
                    _ => return self.fail("STR$ requires a numeric argument"),
                };
                if matches!(type_id, SINGLE | DOUBLE | CURRENCY) {
                    // Runtime STR4/STR8 consume the declared 4/8-byte value,
                    // not the frontend's extended-precision evaluation value.
                    let stored = self.temporary(type_id)?;
                    self.emit("store", Vec::new(), vec![Operand::Place(stored), operand]);
                    operand = Operand::Place(stored);
                }
                let pointer_type = self.pointer_type(STRING);
                let result = self.value(pointer_type);
                self.emit_runtime_call(callee, vec![result], vec![operand]);
                return Ok(Operand::Value(result));
            }
            if intrinsic.is_some_and(|one| {
                matches!(
                    one.lowering,
                    Lowering::PackInteger
                        | Lowering::PackLong
                        | Lowering::PackSingle
                        | Lowering::PackDouble
                        | Lowering::PackCurrency
                )
            }) {
                let lowering = intrinsic.unwrap().lowering;
                let (target, callee) = match lowering {
                    Lowering::PackInteger => (INTEGER, "B$FMKI"),
                    Lowering::PackLong => (LONG, "B$FMKL"),
                    Lowering::PackSingle => (SINGLE, if self.options.mbf { "B$FMSF" } else { "B$FMKS" }),
                    Lowering::PackDouble => (DOUBLE, if self.options.mbf { "B$FMDF" } else { "B$FMKD" }),
                    Lowering::PackCurrency => (CURRENCY, "B$FMKC"),
                    _ => unreachable!("matched binary packer"),
                };
                let (operand, type_id) = self.expression(&arguments[0])?;
                let mut operand = self.convert(operand, type_id, target)?;
                if matches!(target, SINGLE | DOUBLE | CURRENCY) {
                    // The runtime copies the declared 4/8-byte representation,
                    // not the frontend's extended-precision evaluation value.
                    let stored = self.temporary(target)?;
                    self.emit("store", Vec::new(), vec![Operand::Place(stored), operand]);
                    operand = Operand::Place(stored);
                }
                let pointer_type = self.pointer_type(STRING);
                let result = self.value(pointer_type);
                self.emit_runtime_call(callee, vec![result], vec![operand]);
                return Ok(Operand::Value(result));
            }
            if let Some(callee) = intrinsic.and_then(|one| match one.lowering {
                Lowering::RadixText(callee) => Some(callee),
                _ => None,
            }) {
                let (operand, type_id) = self.expression(&arguments[0])?;
                // BC hands the routine a LONG whose high word is zero for an
                // INTEGER: HEX$(-1%) is FFFF, not FFFFFFFF.
                let (operand, type_id) = if type_id == INTEGER {
                    (self.convert(operand, INTEGER, UNSIGNED_INTEGER)?, UNSIGNED_INTEGER)
                } else {
                    (operand, type_id)
                };
                let operand = self.convert(operand, type_id, LONG)?;
                let pointer_type = self.pointer_type(STRING);
                let result = self.value(pointer_type);
                self.emit_runtime_call(callee, vec![result], vec![operand]);
                return Ok(Operand::Value(result));
            }
            if self.signatures.get(name).is_some_and(|signature| signature.result == Some(STRING)) {
                let Some((result, _)) = self.call(name, arguments, true)? else {
                    unreachable!("STRING function has a result")
                };
                return Ok(result);
            }
        }

        let (place, type_id) = match expression {
            Expr::Literal(Literal::String(text), _) => (Operand::Place(self.string_literal(text)?), STRING),
            _ => self.destination(expression)?,
        };
        let width = self
            .string_width(type_id)
            .ok_or_else(|| SemanticError { message: "string expression requires a string operand".into() })?;
        if width == 0 {
            return Ok(self.near_string_address(place));
        }

        // A fixed string has bytes but no descriptor.  B$LDFS is the measured
        // runtime bridge: far byte address + length -> temporary descriptor
        // address in AX.  The temporary then composes with every descriptor-
        // accepting string routine without exposing machine registers in HIR.
        let address = self.far_address(place, type_id);
        let pointer_type = self.pointer_type(STRING);
        let result = self.value(pointer_type);
        self.emit_runtime_call("B$LDFS", vec![result], vec![Operand::Value(address), self.count(width as i64)]);
        Ok(Operand::Value(result))
    }

    /// A STRING argument by reference; a fixed-length lvalue's place and
    /// type too, which BC assigns back from the temporary after the call.
    fn byref_string_argument(
        &mut self,
        expression: &Expr,
    ) -> Result<(Operand, Passing, Option<(Operand, u32)>), SemanticError> {
        // A genuine dynamic STRING lvalue already owns a stable descriptor,
        // so ordinary BYREF aliasing passes that descriptor directly. A
        // literal, fixed string, concatenation, or string-function result is
        // different: its descriptor is a runtime temporary, and routines such
        // as FLEN/FASC may consume that temporary. BC first assigns such an
        // expression to a frame-owned STRING descriptor before passing it to
        // a user procedure (D_SURF LS_INIT 012f..013f and LS_ANIMATE
        // 02a2..02c8). This is lifetime materialization, not a runtime-call
        // special case.
        let lvalue = match expression {
            Expr::Name(name, _) if self.intrinsic(name).is_none() && !self.signatures.contains_key(canonical(name)) => {
                Some(self.destination(expression)?)
            }
            Expr::Apply { name, .. }
                if self.intrinsic(name).is_none()
                    && !self.signatures.contains_key(canonical(name))
                    && self.variables.contains_key(&self.array_key(name)) =>
            {
                Some(self.destination(expression)?)
            }
            Expr::Field { .. } | Expr::Index { .. } => Some(self.destination(expression)?),
            _ => None,
        };
        if let Some((place, type_id)) = &lvalue {
            if self.string_width(*type_id) == Some(0) {
                let passing = self.passed(place);
                return Ok((self.near_string_address(place.clone()), passing, None));
            }
        }

        let source = self.string_descriptor(expression)?;
        let temporary = self.owned_string_temporary()?;
        let destination = self.near_string_address(Operand::Place(temporary));
        self.emit_runtime_call("B$SASS", Vec::new(), vec![source, destination.clone()]);
        Ok((destination, Passing::Temporary, lvalue))
    }

    /// Each dimension's lower and upper bound, evaluated where the DIM or
    /// REDIM runs.
    fn bounds(
        &mut self,
        declaration: &Declaration,
    ) -> Result<Vec<(Operand, Operand)>, SemanticError> {
        let mut bounds = Vec::new();
        for bound in &declaration.bounds {
            let lower = match &bound.lower {
                Some(lower) => self.bound(lower)?,
                None => Operand::Constant(INTEGER, Number::Integer(self.option_base)),
            };
            let upper = self.bound(&bound.upper)?;
            bounds.push((lower, upper));
        }
        Ok(bounds)
    }

    /// One array bound as an INTEGER; a constant one, `-50` included, as a
    /// constant.
    fn bound(
        &mut self,
        expression: &Expr,
    ) -> Result<Operand, SemanticError> {
        if let Ok((_, Number::Integer(value))) = self.constant(expression) {
            if i16::try_from(value).is_ok() {
                return Ok(Operand::Constant(INTEGER, Number::Integer(value)));
            }
        }
        let (value, type_id) = self.expression(expression)?;
        self.convert(value, type_id, INTEGER)
    }

    /// Whether every bound of `declaration` is a constant; a DIM with a
    /// variable bound is a dynamic array, dimensioned where the DIM runs.
    fn constant_bounds(
        &self,
        declaration: &Declaration,
    ) -> bool {
        declaration
            .bounds
            .iter()
            .all(|one| one.lower.iter().chain([&one.upper]).all(|bound| self.constant(bound).is_ok()))
    }

    /// REDIM, or REDIM PRESERVE: PDS 7.1 BC passes B$RDMP the operands B$RDIM
    /// takes.
    fn redim(
        &mut self,
        declaration: &Declaration,
        preserve: bool,
    ) -> Result<(), SemanticError> {
        if !declaration.array || declaration.bounds.is_empty() {
            return self.fail(format!("REDIM {} requires bounds", declaration.name));
        }
        let variable = self.array(&declaration.name)?;
        if variable.rank.is_some_and(|rank| rank != declaration.bounds.len()) {
            return self.fail(format!("{}: wrong number of dimensions", declaration.name));
        }
        if variable.descriptor_place.is_some_and(|place| self.static_shapes.contains_key(&place)) {
            return self.fail(format!("{} is static: array already dimensioned", declaration.name));
        }
        let element = variable.element.expect("an array has an element type");
        let inferred = suffix(&declaration.name);
        let selected = declaration.type_name.as_ref().or(inferred.as_ref());
        let same_element = if matches!(selected, Some(TypeName::String)) {
            match &declaration.fixed_length {
                Some(length) => {
                    let width = self.constant_integer(length)?;
                    width > 0 && self.string_width(element) == Some(width as usize)
                }
                None => element == STRING,
            }
        } else {
            self.named_type(&declaration.name, declaration.type_name.as_ref())? == element
        };
        if !same_element {
            return self.fail(format!("REDIM changes the element type of {}", declaration.name));
        }
        let bounds = self.bounds(declaration)?;
        let stated = bounds.clone();
        let descriptor = self.descriptor_pointer(&variable)?;
        let (operands, records) = self.dimensioned(bounds, element, descriptor);
        self.emit_runtime_call(if preserve { "B$RDMP" } else { "B$RDIM" }, Vec::new(), operands);
        if let Some(held) = bounds::Held::of(&variable) {
            self.holds(held, Some(stated));
        }
        self.tag_last(Tag::Reallocate(Shape { frame: false, name: String::new(), descriptor, records, element }));
        Ok(())
    }

    fn expression(
        &mut self,
        expression: &Expr,
    ) -> Result<(Operand, u32), SemanticError> {
        if let Some(literal) = self.string_constant_use(expression) {
            return self.expression(&literal);
        }
        match expression {
            Expr::Omitted(_) => self.fail("omitted argument used as an expression"),
            Expr::Literal(Literal::Integer(value, type_name), _) => {
                let type_id = type_id(Some(type_name))?;
                Ok((Operand::Constant(type_id, Number::Integer(*value)), type_id))
            }
            Expr::Literal(Literal::Real(value, type_name), _) => {
                let type_id = type_id(Some(type_name))?;
                Ok((self.floating_literal(value, type_id)?, type_id))
            }
            Expr::Literal(Literal::String(_), _) => self.fail("a string expression cannot be used here"),
            Expr::Name(name, _) => {
                if self.intrinsic(name).is_some_and(|intrinsic| intrinsic.accepts(0)) {
                    return self
                        .builtin(name, &[])?
                        .ok_or_else(|| SemanticError { message: format!("intrinsic {name} has no value") });
                }
                if let Some((type_id, value)) = self.constants.get(canonical(name)).cloned() {
                    let operand = match value {
                        Number::Integer(value) => Operand::Constant(type_id, Number::Integer(value)),
                        Number::Real(value) => self.floating_literal(&value, type_id)?,
                    };
                    return Ok((operand, type_id));
                }
                if self.bare_function_type(name).is_some() {
                    return self
                        .call(name, &[], true)?
                        .ok_or_else(|| SemanticError { message: format!("SUB {name} does not produce a value") });
                }
                let variable = self.variable(name)?;
                let result = self.value(variable.type_id);
                let source = if let Some(base) = variable.indirect {
                    Operand::Indirect {
                        base,
                        offset: 0,
                        type_id: variable.type_id,
                        volatile: variable.volatile,
                        inbounds: false,
                    }
                } else {
                    Operand::Place(variable.place)
                };
                self.emit("load", vec![result], vec![source]);
                Ok((Operand::Value(result), variable.type_id))
            }
            Expr::Apply { .. } => {
                if let Expr::Apply { name, arguments, .. } = expression {
                    if let Some(result) = self.builtin(name, arguments)? {
                        return Ok(result);
                    }
                    if self.signatures.contains_key(canonical(name)) {
                        return self
                            .call(name, arguments, true)?
                            .ok_or_else(|| SemanticError { message: format!("SUB {name} does not produce a value") });
                    }
                }
                let (place, type_id) = self.destination(expression)?;
                let result = self.value(type_id);
                self.emit("load", vec![result], vec![place]);
                Ok((Operand::Value(result), type_id))
            }
            Expr::Index { .. } => {
                let (place, type_id) = self.destination(expression)?;
                let result = self.value(type_id);
                self.emit("load", vec![result], vec![place]);
                Ok((Operand::Value(result), type_id))
            }
            Expr::Field { .. } => {
                if let Some(name) = dotted_name(expression) {
                    if let Some((type_id, value)) = self.constants.get(canonical(&name)) {
                        return Ok((Operand::Constant(*type_id, value.clone()), *type_id));
                    }
                }
                let (place, type_id) = self.destination(expression)?;
                let result = self.value(type_id);
                self.emit("load", vec![result], vec![place]);
                Ok((Operand::Value(result), type_id))
            }
            Expr::Unary { op, operand, .. } => {
                let (mut operand, mut type_id) = self.expression(operand)?;
                if matches!(op, Unary::Positive | Unary::Grouped) {
                    return Ok((operand, type_id));
                }
                if integer_width(type_id) == 1 {
                    operand = self.convert(operand, type_id, INTEGER)?;
                    type_id = INTEGER;
                }
                let operation = match op {
                    Unary::Negative if matches!(type_id, SINGLE | DOUBLE) => "fneg",
                    Unary::Negative => "neg",
                    Unary::Not => "not",
                    Unary::Positive | Unary::Grouped => unreachable!(),
                    Unary::ByValue | Unary::Segmented => {
                        return self.unsupported("BYVAL and SEG on the arguments of this call");
                    }
                };
                if *op == Unary::Not && !integral(type_id) {
                    return self.fail("NOT requires an integral operand");
                }
                if self.options.checked_overflow && *op == Unary::Negative && matches!(type_id, INTEGER | LONG) {
                    // Only the most negative value has no negation.
                    let minimum = if type_id == INTEGER { -32768 } else { -2147483648 };
                    let lowest = self.computed(
                        "eq",
                        BOOLEAN,
                        vec![operand.clone(), Operand::Constant(type_id, Number::Integer(minimum))],
                    );
                    self.raise_if(lowest, 6)?;
                }
                let result = self.value(type_id);
                if *op == Unary::Negative {
                    let negated = match &operand {
                        Operand::Value(literal) => match self.literal_values.get(literal) {
                            Some((_, Number::Real(text))) => Some(Number::Real(format!("-{text}"))),
                            _ => None,
                        },
                        Operand::Constant(_, Number::Integer(value)) => value.checked_neg().map(Number::Integer),
                        _ => None,
                    };
                    if let Some(negated) = negated {
                        self.literal_values.insert(result, (type_id, negated));
                    }
                }
                self.emit(operation, vec![result], vec![operand]);
                Ok((Operand::Value(result), type_id))
            }
            Expr::Binary { op, left, right, .. } => self.binary(*op, left, right),
            Expr::Conditional { condition, then, otherwise, .. } => {
                let arms = self.arms(condition, then, otherwise, false)?;
                let type_id = common_type(arms[0].2, arms[1].2, Binary::Add)?;
                Ok((self.join(arms, type_id)?, type_id))
            }
            Expr::In { needle, haystack, negated, .. } => Ok((self.membership(needle, haystack, *negated)?, BOOLEAN)),
            Expr::Chain { first, rest, .. } => Ok((self.chain(first, rest)?, BOOLEAN)),
            Expr::Slice { .. } => self.fail("a slice is a string, not a number"),
        }
    }

    /// Each arm of `then IF condition ELSE otherwise` evaluated in its own
    /// block, which stays open for `join`: (block, value, type).
    fn arms(
        &mut self,
        condition: &Expr,
        then: &Expr,
        otherwise: &Expr,
        string: bool,
    ) -> Result<[(u32, Operand, u32); 2], SemanticError> {
        let yes = self.new_block();
        let no = self.new_block();
        self.condition(condition, yes, no, true)?;
        let arm = |this: &mut Self, block: u32, arm: &Expr| {
            this.select_block(block);
            let (value, type_id) =
                if string { (this.string_descriptor(arm)?, this.pointer_type(STRING)) } else { this.expression(arm)? };
            Ok::<_, SemanticError>((this.blocks[this.current_block].id, value, type_id))
        };
        Ok([arm(self, yes, then)?, arm(self, no, otherwise)?])
    }

    /// Each arm's value as `type_id`, meeting in one block.
    fn join(
        &mut self,
        arms: [(u32, Operand, u32); 2],
        type_id: u32,
    ) -> Result<Operand, SemanticError> {
        let place = self.compiler_temporary("$choice", type_id)?;
        let done = self.new_block();
        for (block, value, from) in arms {
            self.select_block(block);
            let value = self.convert(value, from, type_id)?;
            self.emit("store", Vec::new(), vec![Operand::Place(place), value]);
            self.terminate("jump", Vec::new(), vec![done])?;
        }
        self.select_block(done);
        let result = self.value(type_id);
        self.emit("load", vec![result], vec![Operand::Place(place)]);
        Ok(Operand::Value(result))
    }

    /// A BOOLEAN that `decide` settles: it branches to the first block it
    /// is given for true, the second for false.
    fn decided(
        &mut self,
        decide: impl FnOnce(&mut Self, u32, u32) -> Result<(), SemanticError>,
    ) -> Result<Operand, SemanticError> {
        let place = self.compiler_temporary("$truth", BOOLEAN)?;
        let yes = self.new_block();
        let no = self.new_block();
        let done = self.new_block();
        decide(self, yes, no)?;
        for (block, truth) in [(yes, -1), (no, 0)] {
            self.select_block(block);
            self.emit(
                "store",
                Vec::new(),
                vec![Operand::Place(place), Operand::Constant(BOOLEAN, Number::Integer(truth))],
            );
            self.terminate("jump", Vec::new(), vec![done])?;
        }
        self.select_block(done);
        let result = self.value(BOOLEAN);
        self.emit("load", vec![result], vec![Operand::Place(place)]);
        Ok(Operand::Value(result))
    }

    /// `a < b <= c`: each comparison runs only while those before it held.
    fn chain(
        &mut self,
        first: &Expr,
        rest: &[(Binary, Expr)],
    ) -> Result<Operand, SemanticError> {
        self.decided(|this, yes, no| {
            let mut left = this.once(first)?;
            for (index, (op, right)) in rest.iter().enumerate() {
                let last = index + 1 == rest.len();
                let right = if last { right.clone() } else { this.once(right)? };
                let (held, _) = this.binary(*op, &left, &right)?;
                let next = if last { yes } else { this.new_block() };
                this.terminate("branch", vec![held], vec![next, no])?;
                this.select_block(next);
                left = right;
            }
            Ok(())
        })
    }

    /// `needle IN haystack`, stopping at the first match.
    fn membership(
        &mut self,
        needle: &Expr,
        haystack: &Haystack,
        negated: bool,
    ) -> Result<Operand, SemanticError> {
        let span = needle.span();
        let apply = |name: &str, arguments: Vec<Expr>| Expr::Apply { name: name.into(), arguments, span };
        let found_missing = |yes: u32, no: u32| if negated { (no, yes) } else { (yes, no) };
        let container = match haystack {
            Haystack::Values(values) => {
                return self.decided(|this, yes, no| {
                    let (found, missing) = found_missing(yes, no);
                    let needle = this.once(needle)?;
                    for value in values {
                        let (hit, _) = this.binary(Binary::Eq, &needle, value)?;
                        let next = this.new_block();
                        this.terminate("branch", vec![hit], vec![found, next])?;
                        this.select_block(next);
                    }
                    this.terminate("jump", Vec::new(), vec![missing])
                });
            }
            Haystack::Container(container) => container.as_ref(),
        };
        if let Some(array) = self.array_name(container) {
            let array = array.to_owned();
            return self.decided(|this, yes, no| {
                let (found, missing) = found_missing(yes, no);
                let needle = this.once(needle)?;
                let whole = Expr::Name(array.clone(), span);
                let upper = this.once(&apply("UBOUND", vec![whole.clone()]))?;
                let (lower, _) = this.expression(&apply("LBOUND", vec![whole]))?;
                let (index_place, index) = this.hidden(INTEGER)?;
                this.emit("store", Vec::new(), vec![Operand::Place(index_place), lower]);
                let test = this.new_block();
                let body = this.new_block();
                let step = this.new_block();
                this.terminate("jump", Vec::new(), vec![test])?;
                this.select_block(test);
                let (within, _) = this.binary(Binary::LessEqual, &index, &upper)?;
                this.terminate("branch", vec![within], vec![body, missing])?;
                this.select_block(body);
                let (hit, _) = this.binary(Binary::Eq, &needle, &apply(&array, vec![index.clone()]))?;
                this.terminate("branch", vec![hit], vec![found, step])?;
                this.select_block(step);
                let one = Expr::Literal(Literal::Integer(1, TypeName::Integer), span);
                let (next, next_type) = this.binary(Binary::Add, &index, &one)?;
                let next = this.convert(next, next_type, INTEGER)?;
                this.emit("store", Vec::new(), vec![Operand::Place(index_place), next]);
                this.terminate("jump", Vec::new(), vec![test])
            });
        }
        if !self.string_syntax(container) {
            return self.fail("IN needs a list of values, a string or an array");
        }
        let position = apply("INSTR", vec![container.clone(), needle.clone()]);
        let zero = Expr::Literal(Literal::Integer(0, TypeName::Integer), span);
        let op = if negated { Binary::Eq } else { Binary::NotEqual };
        Ok(self.binary(op, &position, &zero)?.0)
    }

    /// `a, b = x, y` evaluates every value, then assigns left to right;
    /// `a, b = f(…)` calls a FUNCTION `AS (…)` for its results.
    fn tuple_assignment(
        &mut self,
        targets: &[Expr],
        value: &Expr,
        span: Span,
    ) -> Result<(), SemanticError> {
        // One target is a plain assignment the grammar could not parse.
        if let [target] = targets {
            if !matches!(value, Expr::Apply { name, .. } if name == TUPLE) {
                return self.statement_list(&[Statement::Assign {
                    target: target.clone(),
                    value: value.clone(),
                    span,
                }]);
            }
        }
        // `RETURN f(…)` from a FUNCTION `AS (…)` parenthesizes its value.
        let value = match value {
            Expr::Unary { op: Unary::Grouped, operand, .. } => operand,
            value => value,
        };
        let call = match value {
            Expr::Apply { name, arguments, .. } if name != TUPLE => Some((name, arguments.as_slice())),
            Expr::Name(name, _) => Some((name, &[][..])),
            _ => None,
        };
        let values = match (value, call) {
            (Expr::Apply { arguments, .. }, None) => {
                let mut held = Vec::new();
                for value in arguments {
                    held.push(self.snapshot(value)?);
                }
                held
            }
            (_, Some((name, arguments)))
                if matches!(
                    self.detached_results.get(canonical(name)),
                    Some(TypeName::Tuple(_))
                ) =>
            {
                self.detached_call(name, arguments, span)?
            }
            _ => return self.fail("a tuple takes several values or a FUNCTION AS (…)"),
        };
        if values.len() != targets.len() {
            return self.fail(format!("{} targets for {} values", targets.len(), values.len()));
        }
        for (target, value) in targets.iter().zip(values) {
            self.statement_list(&[Statement::Assign { target: target.clone(), value, span }])?;
        }
        Ok(())
    }

    /// Calls a FUNCTION whose results come back through hidden parameters,
    /// into temporaries it returns in order.
    fn detached_call(
        &mut self,
        name: &str,
        arguments: &[Expr],
        span: Span,
    ) -> Result<Vec<Expr>, SemanticError> {
        let types = match &self.detached_results[canonical(name)] {
            TypeName::Tuple(types) => types.clone(),
            record => vec![record.clone()],
        };
        let mut results = Vec::new();
        for type_name in types {
            let type_id = self.resolve_type(Some(&type_name))?;
            results.push(if type_id == STRING {
                self.hidden_variable(TypeName::String, span)?
            } else if matches!(type_name, TypeName::Named(_)) && self.udts.values().any(|udt| udt.type_id == type_id) {
                // A record FUNCTION that sets no field returns zeros, as a
                // QB FUNCTION that sets no result returns zero.
                let record = self.hidden_variable(type_name, span)?;
                let (place, _) = self.destination(&record)?;
                self.zero_aggregate(place, self.width(type_id))?;
                record
            } else {
                // A path that returns nothing leaves zero, as in QB.
                let (place, result) = self.hidden(type_id)?;
                let zero = if matches!(type_id, SINGLE | DOUBLE) {
                    self.floating_literal("0.0", type_id)?
                } else {
                    Operand::Constant(type_id, Number::Integer(0))
                };
                self.emit("store", Vec::new(), vec![Operand::Place(place), zero]);
                result
            });
        }
        let mut passed = arguments.to_vec();
        passed.extend(results.iter().cloned());
        self.call(name, &passed, false)?;
        Ok(results)
    }

    /// `a() = f(…)` moves: `a` is erased and the FUNCTION `AS t()` fills it
    /// through its hidden parameter, or fills a temporary when its
    /// arguments name `a`. `a() = b()` copies.
    fn array_assignment(
        &mut self,
        target: &str,
        value: &Expr,
        span: Span,
    ) -> Result<(), SemanticError> {
        let whole = |name: &str| Expr::Apply { name: name.into(), arguments: Vec::new(), span };
        let variable = self.array(target)?;
        if variable.descriptor_place.is_some_and(|place| self.static_shapes.contains_key(&place)) {
            return self.fail(format!("{target} is static; assign only to a dynamic array"));
        }
        if let Some((name, arguments)) = self.array_call(value) {
            if arguments.iter().any(|argument| mentions(argument, target)) {
                let element = variable.element.expect("an array has an element type");
                let temporary = self.hidden_array(element, span)?;
                let mut passed = arguments.to_vec();
                passed.push(whole(&temporary));
                self.call(name, &passed, false)?;
                self.array_copy(target, &temporary, span)?;
                return self.statement_list(&[Statement::Erase(vec![whole(&temporary)])]);
            }
            self.statement_list(&[Statement::Erase(vec![whole(target)])])?;
            let mut passed = arguments.to_vec();
            passed.push(whole(target));
            self.call(name, &passed, false)?;
            return Ok(());
        }
        let Some(source) = self.array_name(value) else {
            return self.fail("an array takes an array or a FUNCTION AS t()");
        };
        let source = source.to_owned();
        self.array_copy(target, &source, span)
    }

    /// Redimensions one-dimensional `target` to `source`'s bounds and
    /// copies each element.
    fn array_copy(
        &mut self,
        target: &str,
        source: &str,
        span: Span,
    ) -> Result<(), SemanticError> {
        if canonical(target) == canonical(source) {
            return Ok(());
        }
        let element = self.array(source)?.element.expect("an array has an element type");
        if self.array(target)?.element != Some(element) {
            return self.fail(format!("{source} and {target} hold different types"));
        }
        let (type_name, fixed_length) = self.element_type_name(element);
        let apply = |name: &str, arguments: Vec<Expr>| Expr::Apply { name: name.into(), arguments, span };
        let upper = apply("UBOUND", vec![Expr::Name(source.into(), span)]);
        self.redim(
            &Declaration {
                name: target.into(),
                type_name: Some(type_name),
                array: true,
                bounds: vec![crate::syntax::Bound { lower: None, upper: upper.clone() }],
                fixed_length,
                shared: false,
                dynamic: true,
                volatile: false,
                span,
            },
            false,
        )?;
        let (_, index) = self.hidden(INTEGER)?;
        let zero = Expr::Literal(Literal::Integer(0, TypeName::Integer), span);
        let copy = Statement::Assign {
            target: apply(target, vec![index.clone()]),
            value: apply(source, vec![index.clone()]),
            span,
        };
        self.for_statement(&index, &zero, &upper, None, &[copy])
    }

    /// The TypeName, and fixed length, that declare `element`.
    fn element_type_name(
        &self,
        element: u32,
    ) -> (TypeName, Option<Expr>) {
        let span = Span { line: 0, start: 0, end: 0 };
        if let Some(width) = self.string_width(element) {
            let fixed = (width > 0).then(|| Expr::Literal(Literal::Integer(width as i64, TypeName::Integer), span));
            return (TypeName::String, fixed);
        }
        match self.udts.iter().find(|(_, udt)| udt.type_id == element) {
            Some((name, _)) => (TypeName::Named(name.clone()), None),
            None => (type_name(element), None),
        }
    }

    /// A dynamic array of `element` no source can name.
    fn hidden_array(
        &mut self,
        element: u32,
        span: Span,
    ) -> Result<String, SemanticError> {
        let name = format!("{EACH}HELD{}", self.next_place);
        let (type_name, fixed_length) = self.element_type_name(element);
        self.declare_as(
            &Declaration {
                name: name.clone(),
                type_name: Some(type_name),
                array: true,
                bounds: Vec::new(),
                fixed_length,
                shared: false,
                dynamic: true,
                volatile: false,
                span,
            },
            self.implicit_storage,
        )?;
        Ok(name)
    }

    /// A call of a FUNCTION `AS t()`: its name and arguments.
    fn array_call<'e>(
        &self,
        expression: &'e Expr,
    ) -> Option<(&'e str, &'e [Expr])> {
        let (name, arguments) = match expression {
            Expr::Apply { name, arguments, .. } => (name, arguments.as_slice()),
            Expr::Name(name, _) => (name, &[][..]),
            _ => return None,
        };
        matches!(
            self.detached_results.get(canonical(name)),
            Some(TypeName::Array(_))
        )
            .then_some((name.as_str(), arguments))
    }

    /// A call of a FUNCTION `AS record`: its name and arguments.
    fn record_call<'e>(
        &self,
        expression: &'e Expr,
    ) -> Option<(&'e str, &'e [Expr])> {
        let (name, arguments) = match expression {
            Expr::Apply { name, arguments, .. } => (name, arguments.as_slice()),
            Expr::Name(name, _) => (name, &[][..]),
            _ => return None,
        };
        matches!(
            self.detached_results.get(canonical(name)),
            Some(TypeName::Named(_))
        )
            .then_some((name.as_str(), arguments))
    }

    /// `expression`'s value now, in a name no later assignment changes.
    fn snapshot(
        &mut self,
        expression: &Expr,
    ) -> Result<Expr, SemanticError> {
        if matches!(expression, Expr::Literal(..)) {
            return Ok(expression.clone());
        }
        if self.string_syntax(expression) {
            let copy = self.hidden_variable(TypeName::String, expression.span())?;
            let (place, type_id) = self.destination(&copy)?;
            self.string_assignment(place, type_id, expression)?;
            return Ok(copy);
        }
        let (value, type_id) = self.expression(expression)?;
        self.hold_value(value, type_id)
    }

    /// `expression` as one that can be evaluated again with the same value
    /// and no effects: a literal or variable as it is, anything else held.
    fn once(
        &mut self,
        expression: &Expr,
    ) -> Result<Expr, SemanticError> {
        match expression {
            Expr::Literal(..) => return Ok(expression.clone()),
            Expr::Name(name, _) if self.bare_function_type(name).is_none() => return Ok(expression.clone()),
            _ => {}
        }
        self.snapshot(expression)
    }

    /// A variable no source can name.
    fn hidden_variable(
        &mut self,
        type_name: TypeName,
        span: Span,
    ) -> Result<Expr, SemanticError> {
        let name = format!("{EACH}HELD{}", self.next_place);
        self.declare_as(
            &Declaration {
                name: name.clone(),
                type_name: Some(type_name),
                array: false,
                bounds: Vec::new(),
                fixed_length: None,
                shared: false,
                dynamic: false,
                volatile: false,
                span,
            },
            self.implicit_storage,
        )?;
        Ok(Expr::Name(name, span))
    }

    /// The array a whole-array reference names: `a()`, or `a` where no
    /// scalar `a` exists.
    fn array_name<'e>(
        &self,
        expression: &'e Expr,
    ) -> Option<&'e str> {
        match expression {
            Expr::Apply { name, arguments, .. } if arguments.is_empty() => Some(name.as_str()),
            Expr::Name(name, _) if !self.variables.contains_key(&self.variable_key(name)) => Some(name.as_str()),
            _ => None,
        }
        .filter(|name| self.array(name).is_ok())
    }

    /// An f-string field's text: a string as it is, a number as Python's
    /// `str()` writes it, or either laid out by its format spec.
    fn format_field(
        &mut self,
        arguments: &[Expr],
    ) -> Result<Operand, SemanticError> {
        use format_spec::{Class, Layout};
        let value = &arguments[0];
        let span = value.span();
        let spec = match arguments.get(1) {
            Some(Expr::Literal(Literal::String(spec), _)) => Some(spec.as_str()),
            _ => None,
        };
        let text = |text: String| Expr::Literal(Literal::String(text), span);
        let integer = |value: i64| Expr::Literal(Literal::Integer(value, TypeName::Integer), span);
        let apply =
            |name: &str, arguments: Vec<Expr>| Expr::Apply { name: format!("{PRELUDE_PREFIX}{name}"), arguments, span };
        let class = if self.string_syntax(value) {
            Class::Text
        } else {
            // Evaluated once, into a name the prelude call can take.
            let (operand, type_id) = self.expression(value)?;
            if !(integral(type_id) || matches!(type_id, SINGLE | DOUBLE)) || type_id == BOOLEAN {
                return self.fail("an f-string field is not a string or a number");
            }
            let place = self.hold_value(operand, type_id)?;
            return self.format_number(place, type_id, spec.unwrap_or_default(), span);
        };
        let Some(spec) = spec else {
            return self.string_descriptor(value);
        };
        let layout = format_spec::parse(spec)
            .and_then(|spec| format_spec::layout(&spec, class))
            .or_else(|message| self.fail(message))?;
        let Layout::Text { fill, align, width, precision } = layout else { unreachable!("a string's layout is text") };
        self.string_descriptor(&apply(
            "TEXT$",
            vec![
                value.clone(),
                text(fill.into()),
                text(align.into()),
                integer(width.into()),
                integer(precision.into()),
            ],
        ))
    }

    /// A number, held in `place`, laid out by `spec`.
    fn format_number(
        &mut self,
        place: Expr,
        type_id: u32,
        spec: &str,
        span: Span,
    ) -> Result<Operand, SemanticError> {
        use format_spec::{Class, Layout};
        let class = if integral(type_id) { Class::Integer } else { Class::Float };
        let text = |text: String| Expr::Literal(Literal::String(text), span);
        let integer = |value: i64| Expr::Literal(Literal::Integer(value, TypeName::Integer), span);
        let apply =
            |name: &str, arguments: Vec<Expr>| Expr::Apply { name: format!("{PRELUDE_PREFIX}{name}"), arguments, span };
        let layout = format_spec::parse(spec)
            .and_then(|spec| format_spec::layout(&spec, class))
            .or_else(|message| self.fail(message))?;
        let call = match layout {
            Layout::Text { .. } => unreachable!("a number's layout is numeric"),
            Layout::Plain { sign, fill, align, width, separator } => {
                let repr = apply("REPR$", vec![place, integer(-i64::from(type_id == SINGLE))]);
                apply(
                    "NUMERIC$",
                    vec![
                        repr,
                        text(sign.into()),
                        text(fill.into()),
                        text(align.into()),
                        integer(width.into()),
                        text(separator),
                    ],
                )
            }
            Layout::Format { kind, sign, alternate, zeroless, fill, align, width, separator, precision } => apply(
                "FORMAT$",
                vec![
                    place,
                    text(kind),
                    text(sign.into()),
                    integer(-i64::from(alternate)),
                    integer(-i64::from(zeroless)),
                    text(fill.into()),
                    text(align.into()),
                    integer(width.into()),
                    text(separator),
                    integer(precision.into()),
                ],
            ),
        };
        self.string_descriptor(&call)
    }

    /// `target` with each subscript that could change between two readings
    /// replaced by a held copy of its value.
    fn stable_target(
        &mut self,
        target: &Expr,
    ) -> Result<Expr, SemanticError> {
        Ok(match target {
            Expr::Apply { name, arguments, span } => Expr::Apply {
                name: name.clone(),
                arguments: arguments.iter().map(|one| self.stable_subscript(one)).collect::<Result<_, _>>()?,
                span: *span,
            },
            Expr::Index { base, indices, span } => Expr::Index {
                base: Box::new(self.stable_target(base)?),
                indices: indices.iter().map(|one| self.stable_subscript(one)).collect::<Result<_, _>>()?,
                span: *span,
            },
            Expr::Field { base, name, span } => {
                Expr::Field { base: Box::new(self.stable_target(base)?), name: name.clone(), span: *span }
            }
            other => other.clone(),
        })
    }

    fn stable_subscript(
        &mut self,
        index: &Expr,
    ) -> Result<Expr, SemanticError> {
        if matches!(index, Expr::Literal(..)) {
            return Ok(index.clone());
        }
        let (operand, type_id) = self.expression(index)?;
        self.hold_value(operand, type_id)
    }

    /// `operand` stored in a fresh variable, as a name only the compiler
    /// can spell, so an expression built around it evaluates it once.
    fn hold_value(
        &mut self,
        operand: Operand,
        type_id: u32,
    ) -> Result<Expr, SemanticError> {
        let (place, held) = self.hidden(type_id)?;
        self.emit("store", Vec::new(), vec![Operand::Place(place), operand]);
        Ok(held)
    }

    /// A compiler temporary that expressions can name.
    fn hidden(
        &mut self,
        type_id: u32,
    ) -> Result<(u32, Expr), SemanticError> {
        let place = self.compiler_temporary("$held", type_id)?;
        let name = format!("$HELD{place}");
        self.variables.insert(
            name.clone(),
            Variable {
                volatile: false,
                place,
                type_id,
                element: None,
                bounds: Vec::new(),
                rank: None,
                indirect: None,
                descriptor: None,
                descriptor_place: None,
                descriptor_data: "none",
            },
        );
        Ok((place, Expr::Name(name, crate::syntax::Span { line: 0, start: 0, end: 0 })))
    }

    /// A numeric value for a runtime routine or intrinsic, which knows only
    /// Microsoft's types: a sized integer widens to one holding its value.
    fn numeric_argument(
        &mut self,
        expression: &Expr,
    ) -> Result<(Operand, u32), SemanticError> {
        let (operand, type_id) = self.expression(expression)?;
        if !sized_integer(type_id) {
            return Ok((operand, type_id));
        }
        let widened = microsoft_type(type_id);
        Ok((self.convert(operand, type_id, widened)?, widened))
    }

    /// Where a runtime reader writes `place`: the place itself, or for a sized
    /// integer a Microsoft-typed temporary that [`Self::unstage`] stores back.
    #[allow(clippy::type_complexity)]
    fn staged_destination(
        &mut self,
        place: Operand,
        type_id: u32,
    ) -> Result<(Operand, u32, Option<(Operand, u32)>), SemanticError> {
        if !sized_integer(type_id) {
            return Ok((place, type_id, None));
        }
        let staged_type = microsoft_type(type_id);
        let staged = self.temporary(staged_type)?;
        Ok((Operand::Place(staged), staged_type, Some((place, type_id))))
    }

    fn unstage(
        &mut self,
        staged: Operand,
        staged_type: u32,
        original: Option<(Operand, u32)>,
    ) -> Result<(), SemanticError> {
        let Some((place, type_id)) = original else {
            return Ok(());
        };
        let value = self.value(staged_type);
        self.emit("load", vec![value], vec![staged]);
        let value = self.convert(Operand::Value(value), staged_type, type_id)?;
        self.emit("store", Vec::new(), vec![place, value]);
        Ok(())
    }

    /// VARPTR$: B$VARP(address, type) makes the string of the variable's type
    /// byte and its address.
    fn varptr_string(
        &mut self,
        arguments: &[Expr],
    ) -> Result<Operand, SemanticError> {
        let (place, type_id) = self.destination(&arguments[0])?;
        let code = match type_id {
            INTEGER => 2,
            STRING => 3,
            SINGLE => 4,
            DOUBLE => 8,
            LONG => 0x14,
            _ => return self.fail("VARPTR$ takes a variable of a simple type"),
        };
        let pointer = self.far_address(place, type_id);
        let word = if self.options.one_space() { integer_type(self.options.near(), true) } else { INTEGER };
        let address = self.value(word);
        self.emit("pointer_offset", vec![address], vec![Operand::Value(pointer)]);
        let result_type = self.pointer_type(STRING);
        let result = self.value(result_type);
        self.emit_runtime_call(
            "B$VARP",
            vec![result],
            vec![Operand::Value(address), Operand::Constant(INTEGER, Number::Integer(code))],
        );
        Ok(Operand::Value(result))
    }

    fn builtin(
        &mut self,
        name: &str,
        arguments: &[Expr],
    ) -> Result<Option<(Operand, u32)>, SemanticError> {
        if name == ON_SELECTOR {
            let (value, type_id) = self.expression(&arguments[0])?;
            let value = self.convert(value, type_id, INTEGER)?;
            let number = |value: i64| Operand::Constant(INTEGER, Number::Integer(value));
            let low = self.computed("lt", BOOLEAN, vec![value.clone(), number(0)]);
            self.raise_if(low, 5)?;
            let high = self.computed("gt", BOOLEAN, vec![value.clone(), number(255)]);
            self.raise_if(high, 5)?;
            return Ok(Some((value, INTEGER)));
        }
        let Some(intrinsic) = self.intrinsic(name) else {
            return Ok(None);
        };
        let name = canonical(name);
        if !intrinsic.accepts(arguments.len()) {
            return self
                .fail(format!("{name} expects {}", arity_description(intrinsic.min_arity, intrinsic.max_arity)));
        }
        if matches!(
            intrinsic.lowering,
            Lowering::ErrorNumber | Lowering::ErrorLine
        ) {
            let number = intrinsic.lowering == Lowering::ErrorNumber;
            let type_id = if number { INTEGER } else { LONG };
            let result = self.value(type_id);
            self.emit_runtime_call(if number { "B$FERR" } else { "B$FERL" }, vec![result], Vec::new());
            return Ok(Some((Operand::Value(result), type_id)));
        }
        if matches!(
            intrinsic.lowering,
            Lowering::LowerBound | Lowering::UpperBound
        ) {
            let array_name = match &arguments[0] {
                Expr::Name(name, _) => name,
                Expr::Apply { name, arguments, .. } if arguments.is_empty() => name,
                _ => return self.fail(format!("{name} requires a bare array name")),
            };
            let variable = self.array(array_name)?;
            if intrinsic.lowering == Lowering::LowerBound && self.dialect.zero_based_arrays() {
                return Ok(Some((Operand::Constant(INTEGER, Number::Integer(0)), INTEGER)));
            }
            let dimension = if let Some(dimension) = arguments.get(1) {
                let (dimension, type_id) = self.expression(dimension)?;
                self.convert(dimension, type_id, INTEGER)?
            } else {
                Operand::Constant(INTEGER, Number::Integer(1))
            };
            let upper = intrinsic.lowering == Lowering::UpperBound;
            let result = self.array_bound(&variable, dimension, upper)?;
            let word = self.word_type();
            return Ok(Some((self.convert(result, INTEGER, word)?, word)));
        }
        if let Lowering::RuntimeInteger(routine) = intrinsic.lowering {
            let mut operands = Vec::new();
            for argument in arguments {
                let (operand, type_id) = self.expression(argument)?;
                operands.push(self.convert(operand, type_id, INTEGER)?);
            }
            let result = self.value(INTEGER);
            self.emit_runtime_call(routine, vec![result], operands);
            return Ok(Some((Operand::Value(result), INTEGER)));
        }
        if intrinsic.lowering == Lowering::HeapFree {
            if self.string_syntax(&arguments[0]) {
                // FRE has two source-level overloads. VBDOS selects FRSD for
                // strings and passes the near descriptor address; its empty
                // literal has the canonical null descriptor address used by
                // BC itself. Numeric selectors use the distinct FRI2 entry.
                let selector = match &arguments[0] {
                    Expr::Literal(Literal::String(text), _) if text.is_empty() => {
                        Operand::Constant(INTEGER, Number::Integer(0))
                    }
                    expression => self.string_descriptor(expression)?,
                };
                let result = self.value(LONG);
                self.emit_runtime_call("B$FRSD", vec![result], vec![selector]);
                return Ok(Some((Operand::Value(result), LONG)));
            }
            let (selector, selector_type) = self.expression(&arguments[0])?;
            let selector = self.convert(selector, selector_type, INTEGER)?;
            let result = self.value(LONG);
            self.emit_runtime_call("B$FRI2", vec![result], vec![selector]);
            return Ok(Some((Operand::Value(result), LONG)));
        }
        if let Lowering::FileQuery(routine) = intrinsic.lowering {
            let (file, file_type) = self.expression(&arguments[0])?;
            let file = self.convert(file, file_type, INTEGER)?;
            let result = self.value(LONG);
            self.emit_runtime_call(routine, vec![result], vec![file]);
            return Ok(Some((Operand::Value(result), LONG)));
        }
        if intrinsic.lowering == Lowering::FileAttribute {
            // B$FATR(channel, field): field 1 is the file's mode, 2 its DOS
            // handle.
            let mut operands = Vec::new();
            for argument in &arguments[..2] {
                let (value, value_type) = self.expression(argument)?;
                operands.push(self.convert(value, value_type, INTEGER)?);
            }
            let result = self.value(LONG);
            self.emit_runtime_call("B$FATR", vec![result], operands);
            return Ok(Some((Operand::Value(result), LONG)));
        }
        if intrinsic.lowering == Lowering::Timer {
            // All three Microsoft runtimes return AX = near address of a
            // runtime-owned SINGLE, not the value itself. Keep the load
            // explicit so TIMER remains an effectful clock read in HIR.
            let pointer_type = self.pointer_type(SINGLE);
            let pointer = self.value(pointer_type);
            self.emit_runtime_call("B$TIMR", vec![pointer], Vec::new());
            let result = self.value(SINGLE);
            self.emit(
                "load",
                vec![result],
                vec![Operand::Indirect { base: pointer, offset: 0, type_id: SINGLE, volatile: false, inbounds: false }],
            );
            return Ok(Some((Operand::Value(result), SINGLE)));
        }
        if intrinsic.lowering == Lowering::DateSerial {
            // B$DTSR(year, month, day) returns AX = near address of an R8,
            // the serial date.
            let mut operands = Vec::new();
            for argument in &arguments[..3] {
                let (value, value_type) = self.expression(argument)?;
                operands.push(self.convert(value, value_type, INTEGER)?);
            }
            let pointer_type = self.pointer_type(DOUBLE);
            let pointer = self.value(pointer_type);
            self.emit_runtime_call("B$DTSR", vec![pointer], operands);
            let result = self.value(DOUBLE);
            self.emit(
                "load",
                vec![result],
                vec![Operand::Indirect { base: pointer, offset: 0, type_id: DOUBLE, volatile: false, inbounds: false }],
            );
            return Ok(Some((Operand::Value(result), DOUBLE)));
        }
        if intrinsic.lowering == Lowering::Random {
            // VBDOS random.asm returns AX = near address of its current R4
            // value. RND1 consumes one SINGLE selector; RND0 consumes none.
            let operands = if let Some(argument) = arguments.first() {
                let (selector, selector_type) = self.expression(argument)?;
                let selector = self.convert(selector, selector_type, SINGLE)?;
                // HIR evaluates floats as extended values. The runtime ABI
                // consumes the declared R4 representation, so materialize
                // that rounding boundary before argument physicalization.
                let place = self.temporary(SINGLE)?;
                self.emit("store", Vec::new(), vec![Operand::Place(place), selector]);
                vec![Operand::Place(place)]
            } else {
                Vec::new()
            };
            let pointer_type = self.pointer_type(SINGLE);
            let pointer = self.value(pointer_type);
            self.emit_runtime_call(if operands.is_empty() { "B$RND0" } else { "B$RND1" }, vec![pointer], operands);
            let result = self.value(SINGLE);
            self.emit(
                "load",
                vec![result],
                vec![Operand::Indirect { base: pointer, offset: 0, type_id: SINGLE, volatile: false, inbounds: false }],
            );
            return Ok(Some((Operand::Value(result), SINGLE)));
        }
        if matches!(
            intrinsic.lowering,
            Lowering::ToInteger | Lowering::ToLong | Lowering::ToSingle | Lowering::ToDouble | Lowering::ToCurrency
        ) {
            let target = match intrinsic.lowering {
                Lowering::ToInteger => INTEGER,
                Lowering::ToLong => LONG,
                Lowering::ToSingle => SINGLE,
                Lowering::ToDouble => DOUBLE,
                Lowering::ToCurrency => CURRENCY,
                _ => unreachable!(),
            };
            let (operand, source) = self.numeric_argument(&arguments[0])?;
            if !matches!(source, INTEGER | LONG | SINGLE | DOUBLE | BOOLEAN | CURRENCY) {
                return self.fail(format!(
                    "`{name}` needs a number here, but was given text; use VAL(text$) to turn text into a number"
                ));
            }
            if source == target {
                return Ok(Some((operand, target)));
            }
            let converted = self.convert(operand, source, target)?;
            return Ok(Some((converted, target)));
        }
        if let Lowering::ToIntegral { width, signed } = intrinsic.lowering {
            let (operand, source) = self.expression(&arguments[0])?;
            if !(integral(source) || matches!(source, SINGLE | DOUBLE)) {
                return self.fail(format!(
                    "`{name}` needs a number here, but was given text; use VAL(text$) to turn text into a number"
                ));
            }
            let target = integer_type(width.into(), signed);
            return Ok(Some((self.convert(operand, source, target)?, target)));
        }
        if matches!(
            intrinsic.lowering,
            Lowering::PointerOffset | Lowering::PointerSegment
        ) {
            let (place, type_id) = self.destination(&arguments[0])?;
            let pointer = self.far_address(place, type_id);
            // One space: an address is as wide as a pointer, and the segment is
            // always 0.
            let result_type = if self.options.one_space() && intrinsic.lowering == Lowering::PointerOffset {
                integer_type(self.options.near(), true)
            } else {
                INTEGER
            };
            let result = self.value(result_type);
            self.emit(
                if intrinsic.lowering == Lowering::PointerSegment { "pointer_segment" } else { "pointer_offset" },
                vec![result],
                vec![Operand::Value(pointer)],
            );
            return Ok(Some((Operand::Value(result), result_type)));
        }
        if intrinsic.lowering == Lowering::VarptrString {
            let result = self.varptr_string(arguments)?;
            let result_type = self.pointer_type(STRING);
            return Ok(Some((result, result_type)));
        }
        if intrinsic.lowering == Lowering::StringAddress {
            // B$SADD(descriptor): where the characters are.
            let descriptor = self.string_descriptor(&arguments[0])?;
            let word = if self.options.one_space() { integer_type(self.options.near(), true) } else { INTEGER };
            let result = self.value(word);
            self.emit_runtime_call("B$SADD", vec![result], vec![descriptor]);
            return Ok(Some((Operand::Value(result), word)));
        }
        if intrinsic.lowering == Lowering::StringSegment {
            // B$SSEG(descriptor): the segment of the characters.
            let descriptor = self.string_descriptor(&arguments[0])?;
            let result = self.value(INTEGER);
            self.emit_runtime_call("B$SSEG", vec![result], vec![descriptor]);
            return Ok(Some((Operand::Value(result), INTEGER)));
        }
        if matches!(intrinsic.lowering, Lowering::Abs | Lowering::Sqrt) {
            let (mut operand, mut type_id) = self.numeric_argument(&arguments[0])?;
            if intrinsic.lowering == Lowering::Abs && matches!(type_id, INTEGER | LONG | BOOLEAN) {
                // Signed absolute value without control flow: (x xor
                // sign)-sign. As on the target integer
                // instructions, MIN wraps to itself.
                let sign = self.value(type_id);
                self.emit(
                    "sar",
                    vec![sign],
                    vec![
                        operand.clone(),
                        Operand::Constant(type_id, Number::Integer((self.width(type_id) * 8 - 1) as i64)),
                    ],
                );
                let toggled = self.value(type_id);
                self.emit("xor", vec![toggled], vec![operand, Operand::Value(sign)]);
                let result = self.value(type_id);
                self.emit("sub", vec![result], vec![Operand::Value(toggled), Operand::Value(sign)]);
                return Ok(Some((Operand::Value(result), type_id)));
            }
            if intrinsic.lowering == Lowering::Sqrt && matches!(type_id, INTEGER | LONG | BOOLEAN | BYTE) {
                operand = self.convert(operand, type_id, SINGLE)?;
                type_id = SINGLE;
            }
            if !matches!(type_id, SINGLE | DOUBLE) {
                return self.fail(format!(
                    "`{name}` needs a number here, but was given text; use VAL(text$) to turn text into a number"
                ));
            }
            let result = self.value(type_id);
            self.emit(if intrinsic.lowering == Lowering::Abs { "fabs" } else { "fsqrt" }, vec![result], vec![operand]);
            return Ok(Some((Operand::Value(result), type_id)));
        }
        if intrinsic.lowering == Lowering::Sign {
            let (operand, type_id) = self.numeric_argument(&arguments[0])?;
            if !matches!(type_id, INTEGER | LONG | SINGLE | DOUBLE | BOOLEAN | BYTE) {
                return self
                    .fail("`SGN` needs a number here, but was given text; use VAL(text$) to turn text into a number");
            }
            let zero = if matches!(type_id, SINGLE | DOUBLE) {
                self.floating_literal("0", type_id)?
            } else {
                Operand::Constant(type_id, Number::Integer(0))
            };
            let below = self.value(BOOLEAN);
            self.emit("lt", vec![below], vec![operand.clone(), zero.clone()]);
            let above = self.value(BOOLEAN);
            self.emit("gt", vec![above], vec![operand, zero]);
            let below = self.convert(Operand::Value(below), BOOLEAN, type_id)?;
            let above = self.convert(Operand::Value(above), BOOLEAN, type_id)?;
            let result = self.value(type_id);
            self.emit(
                if matches!(type_id, SINGLE | DOUBLE) { "fsub" } else { "sub" },
                vec![result],
                vec![below, above],
            );
            return Ok(Some((Operand::Value(result), type_id)));
        }
        if matches!(
            intrinsic.lowering,
            Lowering::Sin | Lowering::Cos | Lowering::Tan
        ) {
            let (mut operand, mut type_id) = self.numeric_argument(&arguments[0])?;
            if matches!(type_id, INTEGER | LONG | BOOLEAN) {
                operand = self.convert(operand, type_id, SINGLE)?;
                type_id = SINGLE;
            }
            if !matches!(type_id, SINGLE | DOUBLE) {
                return self.fail(format!(
                    "`{name}` needs a number here, but was given text; use VAL(text$) to turn text into a number"
                ));
            }
            let operand = self.argument_checked("fsin", operand, type_id)?;
            let result = self.value(type_id);
            if intrinsic.lowering == Lowering::Tan {
                let sine = self.value(type_id);
                let cosine = self.value(type_id);
                self.emit("fsin", vec![sine], vec![operand.clone()]);
                self.emit("fcos", vec![cosine], vec![operand]);
                self.emit("fdiv", vec![result], vec![Operand::Value(sine), Operand::Value(cosine)]);
            } else {
                self.emit(
                    if intrinsic.lowering == Lowering::Sin { "fsin" } else { "fcos" },
                    vec![result],
                    vec![operand],
                );
            }
            return Ok(Some((Operand::Value(result), type_id)));
        }
        if intrinsic.lowering == Lowering::Atan {
            let (mut operand, mut type_id) = self.numeric_argument(&arguments[0])?;
            if matches!(type_id, INTEGER | LONG | BOOLEAN) {
                operand = self.convert(operand, type_id, SINGLE)?;
                type_id = SINGLE;
            }
            if !matches!(type_id, SINGLE | DOUBLE) {
                return self
                    .fail("`ATN` needs a number here, but was given text; use VAL(text$) to turn text into a number");
            }
            let result = self.value(type_id);
            self.emit("fatan", vec![result], vec![operand]);
            return Ok(Some((Operand::Value(result), type_id)));
        }
        if matches!(intrinsic.lowering, Lowering::Log | Lowering::Exp) {
            let (mut operand, mut type_id) = self.numeric_argument(&arguments[0])?;
            if matches!(type_id, INTEGER | LONG | BOOLEAN | BYTE) {
                operand = self.convert(operand, type_id, SINGLE)?;
                type_id = SINGLE;
            }
            if !matches!(type_id, SINGLE | DOUBLE) {
                return self.fail(format!(
                    "`{name}` needs a number here, but was given text; use VAL(text$) to turn text into a number"
                ));
            }
            let operand = self.argument_checked(
                if intrinsic.lowering == Lowering::Log { "fln" } else { "fexp" },
                operand,
                type_id,
            )?;
            let result = self.value(type_id);
            let op = if intrinsic.lowering == Lowering::Log { "fln" } else { "fexp" };
            self.emit(op, vec![result], vec![operand]);
            return Ok(Some((Operand::Value(result), type_id)));
        }
        if intrinsic.lowering == Lowering::Floor {
            if let Expr::Binary { op: Binary::Divide, left, right, .. } = &arguments[0] {
                if let Ok((right_type, Number::Integer(divisor))) = self.constant(right) {
                    if matches!(right_type, INTEGER | BOOLEAN | BYTE) && (1..=i16::MAX as i64).contains(&divisor) {
                        let mut numerator_expression = left.as_ref();
                        let mut additive = None;
                        if let Expr::Binary { op, left: base, right: constant, .. } = left.as_ref() {
                            if matches!(op, Binary::Add | Binary::Subtract) {
                                if let Ok((constant_type, Number::Integer(value))) = self.constant(constant) {
                                    if matches!(constant_type, INTEGER | BOOLEAN | BYTE) {
                                        numerator_expression = base;
                                        additive = Some(if *op == Binary::Subtract {
                                            narrow(-value, INTEGER)
                                        } else {
                                            narrow(value, INTEGER)
                                        });
                                    }
                                }
                            }
                        }
                        let (numerator, numerator_type) = self.expression(numerator_expression)?;
                        if matches!(numerator_type, INTEGER | BOOLEAN | BYTE) {
                            // INTEGER operands are exact in QB's SINGLE
                            // division.
                            // Keep floor(n / positive-constant) integral until
                            // the declared SINGLE
                            // result boundary: q + (-1 when the
                            // truncated division left a negative remainder).
                            let numerator = self.convert(numerator, numerator_type, INTEGER)?;
                            let numerator = if let Some(additive) = additive {
                                // Preserve INTEGER wrap while avoiding the same
                                // `x + step` shape as a surrounding FOR latch.
                                // (c - 1) - NOT x is x + c modulo 2^16.
                                let inverted = self.value(INTEGER);
                                self.emit("not", vec![inverted], vec![numerator]);
                                let adjusted = self.value(INTEGER);
                                self.emit(
                                    "sub",
                                    vec![adjusted],
                                    vec![
                                        Operand::Constant(INTEGER, Number::Integer(narrow(additive - 1, INTEGER))),
                                        Operand::Value(inverted),
                                    ],
                                );
                                Operand::Value(adjusted)
                            } else {
                                numerator
                            };
                            let quotient = self.value(INTEGER);
                            let remainder = self.value(INTEGER);
                            self.emit(
                                "divmod",
                                vec![quotient, remainder],
                                vec![numerator.clone(), Operand::Constant(INTEGER, Number::Integer(divisor))],
                            );
                            let negative = self.value(BOOLEAN);
                            self.emit(
                                "lt",
                                vec![negative],
                                vec![numerator, Operand::Constant(INTEGER, Number::Integer(0))],
                            );
                            let has_remainder = self.value(BOOLEAN);
                            self.emit(
                                "ne",
                                vec![has_remainder],
                                vec![Operand::Value(remainder), Operand::Constant(INTEGER, Number::Integer(0))],
                            );
                            let correction = self.value(BOOLEAN);
                            self.emit(
                                "and",
                                vec![correction],
                                vec![Operand::Value(negative), Operand::Value(has_remainder)],
                            );
                            let correction = self.convert(Operand::Value(correction), BOOLEAN, INTEGER)?;
                            let floor = self.value(INTEGER);
                            self.emit("add", vec![floor], vec![Operand::Value(quotient), correction]);
                            let result = self.convert(Operand::Value(floor), INTEGER, SINGLE)?;
                            return Ok(Some((result, SINGLE)));
                        }

                        // The left operand has already been evaluated. Rebuild
                        // the ordinary floating division once rather than
                        // evaluating an effectful expression a second time.
                        let common = common_type(numerator_type, right_type, Binary::Divide)?;
                        let numerator = self.convert(numerator, numerator_type, common)?;
                        // the `+ c` set aside above belongs to the numerator
                        let numerator = if let Some(additive) = additive {
                            let step =
                                self.convert(Operand::Constant(INTEGER, Number::Integer(additive)), INTEGER, common)?;
                            let sum = self.value(common);
                            self.emit("fadd", vec![sum], vec![numerator, step]);
                            Operand::Value(sum)
                        } else {
                            numerator
                        };
                        let denominator =
                            self.convert(Operand::Constant(right_type, Number::Integer(divisor)), right_type, common)?;
                        let divided = self.value(common);
                        self.emit("fdiv", vec![divided], vec![numerator, denominator]);
                        return self.floor_float(Operand::Value(divided), common).map(Some);
                    }
                }
            }
            let (operand, type_id) = self.numeric_argument(&arguments[0])?;
            if matches!(type_id, INTEGER | LONG | BOOLEAN) {
                return Ok(Some((operand, type_id)));
            }
            if !matches!(type_id, SINGLE | DOUBLE) {
                return self
                    .fail("`INT` needs a number here, but was given text; use VAL(text$) to turn text into a number");
            }
            return self.floor_float(operand, type_id).map(Some);
        }
        if intrinsic.lowering == Lowering::Truncate {
            let (operand, type_id) = self.numeric_argument(&arguments[0])?;
            if matches!(type_id, INTEGER | LONG | BOOLEAN | BYTE) {
                return Ok(Some((operand, type_id)));
            }
            if !matches!(type_id, SINGLE | DOUBLE) {
                return self
                    .fail("`FIX` needs a number here, but was given text; use VAL(text$) to turn text into a number");
            }
            // trunc(x) is floor(x), plus one where x is negative and not
            // whole: -1 AND -1 is -1 in QB, and subtracting it adds one.
            let (floor, _) = self.floor_float(operand.clone(), type_id)?;
            let zero = self.floating_literal("0", type_id)?;
            let negative = self.value(BOOLEAN);
            self.emit("lt", vec![negative], vec![operand.clone(), zero]);
            let fractional = self.value(BOOLEAN);
            self.emit("lt", vec![fractional], vec![floor.clone(), operand]);
            let both = self.value(BOOLEAN);
            self.emit("and", vec![both], vec![Operand::Value(negative), Operand::Value(fractional)]);
            let adjustment = self.convert(Operand::Value(both), BOOLEAN, type_id)?;
            let result = self.value(type_id);
            self.emit("fsub", vec![result], vec![floor, adjustment]);
            return Ok(Some((Operand::Value(result), type_id)));
        }
        if intrinsic.lowering == Lowering::PortIn {
            let port = self.unsigned_word(&arguments[0])?;
            let byte = self.value(BYTE);
            self.emit("port_in", vec![byte], vec![port]);
            let result = self.convert(Operand::Value(byte), BYTE, INTEGER)?;
            return Ok(Some((result, INTEGER)));
        }
        if intrinsic.lowering == Lowering::Peek {
            let offset = self.address_word(&arguments[0])?;
            let pointer = self.segment_pointer(offset);
            let byte = self.value(BYTE);
            self.emit(
                "load",
                vec![byte],
                // PEEK reads the memory every time: interrupts and hardware
                // change it.
                vec![Operand::Indirect { base: pointer, offset: 0, type_id: BYTE, volatile: true, inbounds: false }],
            );
            let result = self.convert(Operand::Value(byte), BYTE, INTEGER)?;
            return Ok(Some((result, INTEGER)));
        }
        if intrinsic.lowering == Lowering::Pmap {
            // PMAP(expr, funct): BC passes the SINGLE and the function code and
            // reads the result back through the pointer in AX, as RND does.
            let (value, value_type) = self.expression(&arguments[0])?;
            let value = self.stored_float_argument(value, value_type, SINGLE)?;
            let (function, function_type) = self.expression(&arguments[1])?;
            let function = self.convert(function, function_type, INTEGER)?;
            let pointer_type = self.pointer_type(SINGLE);
            let pointer = self.value(pointer_type);
            self.emit_runtime_call("B$PMAP", vec![pointer], vec![value, function]);
            let result = self.value(SINGLE);
            self.emit(
                "load",
                vec![result],
                vec![Operand::Indirect { base: pointer, offset: 0, type_id: SINGLE, volatile: false, inbounds: false }],
            );
            return Ok(Some((Operand::Value(result), SINGLE)));
        }
        if intrinsic.lowering == Lowering::Point {
            let (x, x_type) = self.expression(&arguments[0])?;
            let (y, y_type) = self.expression(&arguments[1])?;
            let result = self.value(INTEGER);
            if matches!(x_type, SINGLE | DOUBLE) || matches!(y_type, SINGLE | DOUBLE) {
                let x = self.stored_float_argument(x, x_type, SINGLE)?;
                let y = self.stored_float_argument(y, y_type, SINGLE)?;
                self.emit_runtime_call("B$PNR4", vec![result], vec![x, y]);
            } else {
                let x = self.convert(x, x_type, INTEGER)?;
                let y = self.convert(y, y_type, INTEGER)?;
                self.emit_runtime_call("B$PNI2", vec![result], vec![x, y]);
            }
            return Ok(Some((Operand::Value(result), INTEGER)));
        }
        if intrinsic.lowering == Lowering::Length {
            let produced_string = matches!(
                &arguments[0],
                Expr::Apply { name, .. }
                    if self.intrinsic(name)
                        .is_some_and(|intrinsic| intrinsic.result == ResultClass::String)
            ) || matches!(&arguments[0], Expr::Literal(Literal::String(_), _))
                || (self.place_syntax_type(&arguments[0]).is_none() && self.string_syntax(&arguments[0]));
            let word = self.word_type();
            if produced_string {
                let address = self.string_descriptor(&arguments[0])?;
                let result = self.value(word);
                self.emit_runtime_call("B$FLEN", vec![result], vec![address]);
                return Ok(Some((Operand::Value(result), word)));
            }
            let (_, type_id) = self.destination(&arguments[0])?;
            if self.string_width(type_id).is_some() {
                let address = self.string_descriptor(&arguments[0])?;
                let result = self.value(word);
                self.emit_runtime_call("B$FLEN", vec![result], vec![address]);
                return Ok(Some((Operand::Value(result), word)));
            }
            let type_ = self.types.iter().find(|one| one.id == type_id).cloned().expect("known LEN type");
            return Ok(Some((self.count(type_.width as i64), word)));
        }
        if intrinsic.lowering == Lowering::Asc {
            let address = self.string_descriptor(&arguments[0])?;
            let result = self.value(INTEGER);
            self.emit_runtime_call("B$FASC", vec![result], vec![address]);
            return Ok(Some((Operand::Value(result), INTEGER)));
        }
        if intrinsic.lowering == Lowering::Instr {
            let (callee, operands) = if arguments.len() == 2 {
                ("B$INS2", vec![self.string_descriptor(&arguments[0])?, self.string_descriptor(&arguments[1])?])
            } else {
                let (start, start_type) = self.expression(&arguments[0])?;
                let word = self.word_type();
                (
                    "B$INS3",
                    vec![
                        self.convert(start, start_type, word)?,
                        self.string_descriptor(&arguments[1])?,
                        self.string_descriptor(&arguments[2])?,
                    ],
                )
            };
            let word = self.word_type();
            let result = self.value(word);
            self.emit_runtime_call(callee, vec![result], operands);
            return Ok(Some((Operand::Value(result), word)));
        }
        if matches!(
            intrinsic.lowering,
            Lowering::UnpackInteger | Lowering::UnpackLong
        ) {
            let descriptor = self.string_descriptor(&arguments[0])?;
            let integer = intrinsic.lowering == Lowering::UnpackInteger;
            let type_id = if integer { INTEGER } else { LONG };
            let result = self.value(type_id);
            self.emit_runtime_call(if integer { "B$FCVI" } else { "B$FCVL" }, vec![result], vec![descriptor]);
            return Ok(Some((Operand::Value(result), type_id)));
        }
        if intrinsic.lowering == Lowering::UnpackCurrency {
            // B$FCVC answers the near address of the converted value, as B$FCVD
            // does.
            let descriptor = self.string_descriptor(&arguments[0])?;
            let pointer_type = self.pointer_type(CURRENCY);
            let pointer = self.value(pointer_type);
            self.emit_runtime_call("B$FCVC", vec![pointer], vec![descriptor]);
            let result = self.value(CURRENCY);
            self.emit(
                "load",
                vec![result],
                vec![Operand::Indirect {
                    base: pointer,
                    offset: 0,
                    type_id: CURRENCY,
                    volatile: false,
                    inbounds: false,
                }],
            );
            return Ok(Some((Operand::Value(result), CURRENCY)));
        }
        if matches!(
            intrinsic.lowering,
            Lowering::UnpackSingle | Lowering::UnpackDouble
        ) {
            let descriptor = self.string_descriptor(&arguments[0])?;
            let single = intrinsic.lowering == Lowering::UnpackSingle;
            let type_id = if single { SINGLE } else { DOUBLE };
            let callee = match (self.options.mbf, single) {
                (false, true) => "B$FCVS",
                (false, false) => "B$FCVD",
                (true, true) => "B$MCVS",
                (true, false) => "B$MCVD",
            };
            // strnum.asm returns AX = the near address of the converted value
            // in the runtime accumulator.  Keep the following load explicit:
            // the call does not return an x87 value, and the runtime-owned
            // memory write is observable to alias/effect analysis.
            let pointer_type = self.pointer_type(type_id);
            let pointer = self.value(pointer_type);
            self.emit_runtime_call(callee, vec![pointer], vec![descriptor]);
            let result = self.value(type_id);
            self.emit(
                "load",
                vec![result],
                vec![Operand::Indirect { base: pointer, offset: 0, type_id, volatile: false, inbounds: false }],
            );
            return Ok(Some((Operand::Value(result), type_id)));
        }
        if intrinsic.lowering == Lowering::Val {
            let descriptor = self.string_descriptor(&arguments[0])?;
            // FVAL returns AX = near address of the runtime's DOUBLE DAC,
            // not a floating value in x87 or an integer register. Keep that
            // indirection explicit so the ordinary load/convert pipeline sees
            // the numeric value and the call remains an effect boundary.
            let pointer_type = self.pointer_type(DOUBLE);
            let pointer = self.value(pointer_type);
            self.emit_runtime_call("B$FVAL", vec![pointer], vec![descriptor]);
            let result = self.value(DOUBLE);
            self.emit(
                "load",
                vec![result],
                vec![Operand::Indirect { base: pointer, offset: 0, type_id: DOUBLE, volatile: false, inbounds: false }],
            );
            return Ok(Some((Operand::Value(result), DOUBLE)));
        }
        self.fail(format!("{name} is valid, but this compiler cannot generate code for it yet"))
    }

    fn floor_float(
        &mut self,
        operand: Operand,
        type_id: u32,
    ) -> Result<(Operand, u32), SemanticError> {
        // INT is floor, while x87's current rounding is to nearest. For
        // rounded n, floor(x) is n + (x < n ? -1 : 0). FROUND keeps n a
        // float: through a LONG, INT(4000000000#) wrapped to -294967296.
        // QB booleans are -1/0 and supply the correction.
        let rounded = self.value(type_id);
        self.emit("fround", vec![rounded], vec![operand.clone()]);
        let integral = Operand::Value(rounded);
        let below = self.value(BOOLEAN);
        self.emit("lt", vec![below], vec![operand, integral.clone()]);
        let correction = self.convert(Operand::Value(below), BOOLEAN, type_id)?;
        let result = self.value(type_id);
        self.emit("fadd", vec![result], vec![integral, correction]);
        Ok((Operand::Value(result), type_id))
    }

    fn count_led_positional_arguments(
        &mut self,
        arguments: &[Expr],
    ) -> Result<Vec<Operand>, SemanticError> {
        let mut operands = Vec::new();
        for argument in arguments {
            if matches!(argument, Expr::Omitted(_)) {
                operands.push(Operand::Constant(INTEGER, Number::Integer(0)));
            } else {
                operands.push(Operand::Constant(INTEGER, Number::Integer(1)));
                let (value, type_id) = self.expression(argument)?;
                operands.push(self.convert(value, type_id, INTEGER)?);
            }
        }
        operands.push(Operand::Constant(INTEGER, Number::Integer(operands.len() as i64)));
        Ok(operands)
    }

    /// A graphics coordinate pair, absolute or (`STEP(x)`) relative to the last
    /// point, as the first or second of the statement. The runtime keeps
    /// the last point and takes the step from it.
    fn graphics_coordinate(
        &mut self,
        which: u8,
        x: &Expr,
        y: &Expr,
    ) -> Result<(), SemanticError> {
        let (x, step) = match x {
            Expr::Apply { name, arguments, .. } if name == STEP_MARK && arguments.len() == 1 => (&arguments[0], true),
            x => (x, false),
        };
        let kind = if step { 'S' } else { 'N' };
        let (x, x_type) = self.expression(x)?;
        let (y, y_type) = self.expression(y)?;
        if matches!(x_type, SINGLE | DOUBLE) || matches!(y_type, SINGLE | DOUBLE) {
            let x = self.stored_float_argument(x, x_type, SINGLE)?;
            let y = self.stored_float_argument(y, y_type, SINGLE)?;
            self.emit_runtime_call(&format!("B${kind}{which}R4"), Vec::new(), vec![x, y]);
        } else {
            let x = self.convert(x, x_type, INTEGER)?;
            let y = self.convert(y, y_type, INTEGER)?;
            self.emit_runtime_call(&format!("B${kind}{which}I2"), Vec::new(), vec![x, y]);
        }
        Ok(())
    }

    fn stored_float_argument(
        &mut self,
        value: Operand,
        source_type: u32,
        destination_type: u32,
    ) -> Result<Operand, SemanticError> {
        let value = self.convert(value, source_type, destination_type)?;
        let place = self.temporary(destination_type)?;
        self.emit("store", Vec::new(), vec![Operand::Place(place), value]);
        Ok(Operand::Place(place))
    }

    /// The far address GET/PUT starts at -- the array's data or the named
    /// element -- and the array's descriptor.
    /// A port number is a 16-bit word; a constant one stays constant so the
    /// target can see which device it names.
    /// An address or port, as QB's I4toU2 (qb/ir/exio.asm) takes it: coerced
    /// to LONG, then its low word, if the high word is all zeros or all ones.
    /// An address a program names to PEEK, POKE, BLOAD or BSAVE: the offset of
    /// a segment:offset pair, a word; where there is one space the whole
    /// address, as wide as a pointer.
    fn address_word(
        &mut self,
        expression: &Expr,
    ) -> Result<Operand, SemanticError> {
        if !self.options.one_space() {
            return self.unsigned_word(expression);
        }
        let (value, type_id) = self.expression(expression)?;
        let (value, type_id) = if matches!(type_id, SINGLE | DOUBLE) {
            (self.convert(value, type_id, LONG)?, LONG)
        } else {
            (value, type_id)
        };
        self.convert(value, type_id, integer_type(self.options.near(), true))
    }

    /// The byte pointer an address names: the offset from DEF SEG's paragraph.
    fn segment_pointer(
        &mut self,
        offset: Operand,
    ) -> u32 {
        // One address space: the address is the offset whole, no segment is
        // read.
        let (segment, offset) = if self.options.one_space() {
            let near = integer_type(self.options.near(), true);
            let place = self.def_segment_base_place();
            let base = self.value(near);
            self.emit("load", vec![base], vec![Operand::Place(place)]);
            let linear = self.value(near);
            self.emit("add", vec![linear], vec![Operand::Value(base), offset]);
            (Operand::Constant(INTEGER, Number::Integer(0)), Operand::Value(linear))
        } else {
            let segment_place = self.def_segment_place();
            let segment = self.value(INTEGER);
            self.emit("load", vec![segment], vec![Operand::Place(segment_place)]);
            self.tag_last(Tag::ReadSegment);
            (Operand::Value(segment), offset)
        };
        let pointer_type = self.far_pointer_type(BYTE);
        let pointer = self.value(pointer_type);
        self.emit("concat", vec![pointer], vec![segment, offset]);
        pointer
    }

    fn unsigned_word(
        &mut self,
        expression: &Expr,
    ) -> Result<Operand, SemanticError> {
        let (value, type_id) = self.expression(expression)?;
        let (value, type_id) = if matches!(type_id, SINGLE | DOUBLE) {
            (self.convert(value, type_id, LONG)?, LONG)
        } else {
            (value, type_id)
        };
        if let Operand::Constant(_, Number::Integer(value)) = value {
            if !(-65536..=65535).contains(&value) {
                return self.fail("Math overflow: this number is too large for its type; use a LONG (&) or a floating-point type (! or #)");
            }
            return Ok(Operand::Constant(INTEGER, Number::Integer(value as u16 as i16 as i64)));
        }
        self.convert(value, type_id, INTEGER)
    }

    fn graphics_array(
        &mut self,
        expression: &Expr,
    ) -> Result<Vec<Operand>, SemanticError> {
        let (name, element_named) = match expression {
            Expr::Name(name, _) => (name, false),
            Expr::Apply { name, arguments, .. } => (name, !arguments.is_empty()),
            _ => return self.fail("graphics GET/PUT requires an array"),
        };
        let variable = self.array(name)?;
        let descriptor = self.descriptor_pointer(&variable)?;
        let data = if element_named {
            let (place, type_id) = self.destination(expression)?;
            self.far_address(place, type_id)
        } else {
            let element = variable.element.expect("an array has an element type");
            let data_type = self.far_pointer_type(element);
            self.descriptor_field(descriptor, 0, data_type)
        };
        Ok(vec![Operand::Value(data), Operand::Value(descriptor)])
    }

    fn binary_memory_statement(
        &mut self,
        name: &str,
        arguments: &[Expr],
    ) -> Result<(), SemanticError> {
        if name == "BSAVE" {
            let [path, offset, length] = arguments else {
                return self.fail("BSAVE expects a path, offset, and length");
            };
            let path = self.string_descriptor(path)?;
            let offset = self.address_word(offset)?;
            let length = self.unsigned_word(length)?;
            self.emit_runtime_call("B$BSAV", Vec::new(), vec![path, offset, length]);
            self.tag_last(Tag::ReadSegment);
            return Ok(());
        }

        let (path, offset, supplied) = match arguments {
            [_] if self.options.one_space() => {
                return self.fail(
                    "BLOAD without an offset loads where the image says, a 16-bit segment and offset: give the address (BLOAD name, address)",
                );
            }
            [path] => (path, Operand::Constant(INTEGER, Number::Integer(0)), 0),
            [path, offset] => (path, self.address_word(offset)?, 1),
            _ => return self.fail("BLOAD expects a path and optional offset"),
        };
        let path = self.string_descriptor(path)?;
        self.emit_runtime_call(
            "B$BLOD",
            Vec::new(),
            vec![path, offset, Operand::Constant(INTEGER, Number::Integer(supplied))],
        );
        self.tag_last(Tag::ReadSegment);
        Ok(())
    }

    fn call(
        &mut self,
        name: &str,
        arguments: &[Expr],
        needs_result: bool,
    ) -> Result<Option<(Operand, u32)>, SemanticError> {
        let signature = self.signatures.get(canonical(name)).cloned().ok_or_else(|| SemanticError {
            message: format!("`{name}` is not a known procedure or runtime routine; DECLARE it, or check the spelling"),
        })?;
        if signature.parameters.len() != arguments.len() {
            return self.fail(format!(
                "`{name}` takes {} but this call gives {}; compare the call with its SUB or FUNCTION line",
                plural(signature.parameters.len(), "argument"),
                arguments.len()
            ));
        }
        let mut operands = Vec::new();
        let mut passing = Vec::new();
        let mut string_cleanups = Vec::new();
        let mut string_copybacks = Vec::new();
        let mut byref_copybacks = Vec::new();
        for (position, (argument, (parameter_type, by_value, segmented, array))) in
            arguments.iter().zip(&signature.parameters).enumerate()
        {
            if *segmented {
                if *array || *by_value {
                    return self.fail(format!("SEG parameter for {name} must be scalar BYREF"));
                }
                let (place, argument_type) = self.destination(argument)?;
                if *parameter_type != ANY && argument_type != *parameter_type {
                    return self.fail(format!("SEG argument type does not match {name}"));
                }
                passing.push(self.passed(&place));
                if let Operand::Indirect { base, offset: 0, .. } = &place {
                    let base_type =
                        self.values.iter().find_map(|(id, type_id)| (*id == *base).then_some(*type_id)).ok_or_else(
                            || SemanticError { message: format!("SEG argument for {name} has no pointer type") },
                        )?;
                    if self.width(base_type) == 4 {
                        operands.push(Operand::Value(*base));
                        continue;
                    }
                }
                let pointer_type = self.far_pointer_type(argument_type);
                let address = self.value(pointer_type);
                self.emit("address", vec![address], vec![place]);
                operands.push(Operand::Value(address));
                continue;
            }
            if *array {
                let (array_name, subscripts) = match argument {
                    Expr::Apply { name, arguments, .. } => (name, arguments.as_slice()),
                    Expr::Name(name, _) => (name, &[][..]),
                    _ => return self.fail(format!("array argument for {name} is not an array")),
                };
                if !subscripts.is_empty() {
                    return self.fail(format!("array argument for {name} must use empty parentheses"));
                }
                let variable = self.array(array_name)?;
                if *parameter_type != ANY && variable.element != Some(*parameter_type) {
                    return self.fail(format!("array argument type does not match {name}"));
                }
                let from = self.array_identity(array_name, &variable);
                self.usage.flows.push((from, placement::Array::Formal(array_key(name), position)));
                let descriptor = self.descriptor_pointer(&variable)?;
                operands.push(Operand::Value(descriptor));
                passing.push(Passing::Array(descriptor));
            } else if *parameter_type == STRING && self.string_syntax(argument) {
                // A source STRING formal receives a near descriptor address.
                // A BYREF formal must outlive any consuming string operation
                // inside the callee, so non-lvalues are first copied to an
                // owned descriptor. BYVAL retains the expression descriptor.
                operands.push(if *by_value {
                    passing.push(Passing::Value);
                    self.string_descriptor(argument)?
                } else {
                    let (operand, passed, fixed) = self.byref_string_argument(argument)?;
                    let cleanup = passed == Passing::Temporary;
                    passing.push(passed);
                    if let Some(fixed) = fixed {
                        string_copybacks.push((fixed, operand.clone()));
                    }
                    if cleanup {
                        string_cleanups.push(operand.clone());
                    }
                    operand
                });
            } else if *by_value {
                passing.push(Passing::Value);
                let (operand, argument_type) = self.expression(argument)?;
                let operand = self.convert(operand, argument_type, *parameter_type)?;
                if matches!(*parameter_type, SINGLE | DOUBLE) {
                    // HIR evaluates floating expressions in extended precision,
                    // while QB's procedure ABI passes the declared 4/8-byte
                    // representation by value. Make that rounding boundary
                    // explicit before late stack argument materialization.
                    let place = self.temporary(*parameter_type)?;
                    self.emit("store", Vec::new(), vec![Operand::Place(place), operand]);
                    operands.push(Operand::Place(place));
                } else {
                    operands.push(operand);
                }
            } else {
                let (place, argument_type) = match self.destination(argument) {
                    Ok(place) => {
                        passing.push(self.passed(&place.0));
                        place
                    }
                    Err(_) => {
                        passing.push(Passing::Temporary);
                        // BASIC materializes an addressable temporary when a
                        // BYREF actual is an expression rather than a place.
                        let (value, type_id) = self.expression(argument)?;
                        let value = self.convert(value, type_id, *parameter_type)?;
                        let place = self.temporary(*parameter_type)?;
                        self.emit("store", Vec::new(), vec![Operand::Place(place), value]);
                        (Operand::Place(place), *parameter_type)
                    }
                };
                if argument_type != *parameter_type {
                    return self.fail(format!("an argument of `{name}` has a different type from the parameter that receives it; pass a variable of exactly the parameter's type (for example an INTEGER variable for an INTEGER parameter)"));
                }
                match place {
                    Operand::Indirect { base, offset, type_id, volatile, inbounds } => {
                        let pointer_type =
                            self.values.iter().find_map(|(id, type_id)| (*id == base).then_some(*type_id)).ok_or_else(
                                || SemanticError { message: "BYREF indirect base has no pointer type".into() },
                            )?;
                        let original = Operand::Indirect { base, offset, type_id, volatile, inbounds };
                        if !self.options.one_space() && self.width(pointer_type) == 4 {
                            // Ordinary BASIC BYREF formals carry a near
                            // address. BC bridges a field in a far dynamic
                            // array with a near copy-in/copy-out slot; pushing
                            // the four-byte field pointer leaves two words on
                            // the stack after the callee's RETF n. Where far
                            // pointers are the near ones (a flat target) the
                            // four-byte pointer is the near address: no slot.
                            let temporary = self.temporary(*parameter_type)?;
                            let aggregate = self.udts.values().any(|record| record.type_id == *parameter_type)
                                || self.string_width(*parameter_type).is_some_and(|width| width != 0);
                            if aggregate {
                                self.aggregate_assignment(
                                    Operand::Place(temporary),
                                    original.clone(),
                                    self.width(*parameter_type),
                                )?;
                            } else {
                                let value = self.value(*parameter_type);
                                self.emit("load", vec![value], vec![original.clone()]);
                                self.emit("store", Vec::new(), vec![Operand::Place(temporary), Operand::Value(value)]);
                            }
                            let near = self.pointer_type(*parameter_type);
                            let address = self.value(near);
                            self.emit("address", vec![address], vec![Operand::Place(temporary)]);
                            operands.push(Operand::Value(address));
                            byref_copybacks.push((original, temporary, *parameter_type));
                            *passing.last_mut().expect("this argument's passing") = Passing::Copied(base);
                        } else if offset == 0 {
                            operands.push(Operand::Value(base));
                        } else {
                            let adjusted = self.value(pointer_type);
                            self.emit(
                                "ptr_offset",
                                vec![adjusted],
                                vec![Operand::Value(base), Operand::Constant(INTEGER, Number::Integer(offset as i64))],
                            );
                            operands.push(Operand::Value(adjusted));
                        }
                    }
                    place => {
                        let pointer_type = self.pointer_type(*parameter_type);
                        let address = self.value(pointer_type);
                        self.emit("address", vec![address], vec![place]);
                        operands.push(Operand::Value(address));
                    }
                }
            }
        }
        if signature.result.is_some_and(|type_id| matches!(type_id, SINGLE | DOUBLE)) && !signature.cdecl {
            // The hidden result slot is a caller local just as in BC output
            // (`lea ax,[bp-N] / push ax`). It is an ABI operand, not a
            // language parameter, so source arity remains unchanged.
            let type_id = signature.result.expect("checked above");
            let place = self.temporary(type_id)?;
            let pointer_type = self.pointer_type(type_id);
            let address = self.value(pointer_type);
            self.emit("address", vec![address], vec![Operand::Place(place)]);
            operands.push(Operand::Value(address));
        }
        let mut results = Vec::new();
        let result = signature
            .result
            .map(
                |type_id| {
                    // Like the string runtime functions, a source FUNCTION AS
                    // STRING returns a near descriptor address in AX. The
                    // declared STRING type describes the language result; it is
                    // not a four-byte register result.
                    let result_type = if type_id == STRING { self.pointer_type(STRING) } else { type_id };
                    let value = self.value(result_type);
                    results.push(value);
                    (Operand::Value(value), result_type)
                },
            );
        if needs_result && result.is_none() {
            return self.fail(format!("`{name}` is a SUB and gives back no value, so it cannot be used inside an expression; make it a FUNCTION, or call it on its own line"));
        }
        // BASIC's ordinary convention is Pascal: evaluate and push the first
        // formal first. DECLARE ... CDECL alone uses C's right-to-left stack
        // order and caller cleanup. VBDOS SYS's raw COM_TOKENIZE site makes
        // the distinction observable with four BYREF arguments.
        let order = if signature.cdecl { (0..operands.len()).rev().collect() } else { (0..operands.len()).collect() };
        self.emit_call_to(&signature.callee, results, operands, order, signature.cdecl, Some(signature.symbol));
        self.tag_last(Tag::Invoke { arguments: passing });
        // Pascal evaluates actuals left-to-right but BC copies aliased far
        // fields back from the last formal to the first.
        for (destination, temporary, type_id) in byref_copybacks.into_iter().rev() {
            let aggregate = self.udts.values().any(|record| record.type_id == type_id)
                || self.string_width(type_id).is_some_and(|width| width != 0);
            if aggregate {
                self.aggregate_assignment(destination, Operand::Place(temporary), self.width(type_id))?;
            } else {
                let value = self.value(type_id);
                self.emit("load", vec![value], vec![Operand::Place(temporary)]);
                self.emit("store", Vec::new(), vec![destination, Operand::Value(value)]);
            }
        }
        // A fixed-length string passed by reference goes as a STRING copy,
        // which BC assigns back to it with B$ASSN after the call.
        for ((destination, destination_type), descriptor) in string_copybacks.into_iter().rev() {
            let width = self.string_width(destination_type).expect("a fixed-length string");
            let target = self.far_address(destination, destination_type);
            let source = self.far_descriptor(descriptor)?;
            self.emit_runtime_call(
                "B$ASSN",
                Vec::new(),
                vec![source, self.count(0), Operand::Value(target), self.count(width as i64)],
            );
            self.filled(2, width);
        }
        // BC ends the lifetime of each descriptor it materialized solely for
        // this source call. B$STDL clears that owned descriptor without heap
        // compaction, so a returned STRING remains valid while the caller's
        // frame slots become reusable and cannot bleed into later locals.
        for descriptor in string_cleanups {
            self.emit_runtime_call("B$STDL", Vec::new(), vec![descriptor]);
        }
        Ok(result)
    }

    fn binary(
        &mut self,
        op: Binary,
        left: &Expr,
        right: &Expr,
    ) -> Result<(Operand, u32), SemanticError> {
        if op == Binary::Power {
            return self.power(left, right);
        }
        // BC folds a constant subexpression at compile time, to its type: a
        // SINGLE one is a SINGLE constant, as CONST's is. Run-time arithmetic
        // keeps the x87's precision. The folder is CONST's own.
        if matches!(
            op,
            Binary::Add | Binary::Subtract | Binary::Multiply | Binary::Divide
        ) {
            if let (Ok((left_type, left)), Ok((right_type, right))) = (self.constant(left), self.constant(right)) {
                if matches!(common_type(left_type, right_type, op), Ok(SINGLE | DOUBLE)) {
                    if let Ok((type_id, Number::Real(value))) = constant_binary(op, left_type, left, right_type, right)
                    {
                        return Ok((self.floating_literal(&value, type_id)?, type_id));
                    }
                }
            }
        }
        let comparison = matches!(
            op,
            Binary::Eq | Binary::NotEqual | Binary::Less | Binary::LessEqual | Binary::Greater | Binary::GreaterEqual
        );
        if comparison && self.string_syntax(left) && self.string_syntax(right) {
            let left = self.string_descriptor(left)?;
            let right = self.string_descriptor(right)?;
            let result = self.value(BOOLEAN);
            let operation = match op {
                Binary::Eq => "string_eq",
                Binary::NotEqual => "string_ne",
                Binary::Less => "string_lt",
                Binary::LessEqual => "string_le",
                Binary::Greater => "string_gt",
                Binary::GreaterEqual => "string_ge",
                _ => unreachable!(),
            };
            self.emit_string_compare(operation, result, left, right);
            return Ok((Operand::Value(result), BOOLEAN));
        }
        let (mut left_operand, mut left_type) = self.expression(left)?;
        let (mut right_operand, mut right_type) = self.expression(right)?;
        if left_type == CURRENCY || right_type == CURRENCY {
            return self.currency_binary(op, (left_operand, left_type), (right_operand, right_type));
        }
        let sized = sized_integer(left_type) || sized_integer(right_type);
        let narrow_divmod = !sized
            && matches!(op, Binary::Modulo | Binary::IntegerDivide)
            && !matches!(left_type, SINGLE | DOUBLE | LONG)
            && !matches!(right_type, SINGLE | DOUBLE | LONG);
        // Where the processor's divide faults on an overflowing quotient and
        // the runtime reports it as error 11, an INTEGER divide is the 16-bit
        // `idiv` BC emits and `-32768 \ -1` needs no check of ours. Not where
        // an ON ERROR handler is active (the trap names no statement to
        // RESUME: the runtime takes the first statement row after the fault's
        // address, and our block layout does not keep the rows in address
        // order; differential overflow-ops ran the divide again to the 120 s
        // limit), nor by the constant -1, which the optimizer turns into a
        // negation.
        let hardware_idiv = narrow_divmod
            && self.options.idiv_overflow_traps
            && !(self.handles_errors || self.module_handled)
            && !matches!(&right_operand, Operand::Constant(_, Number::Integer(-1)));
        let narrow_divmod = narrow_divmod && !hardware_idiv;
        let integral = matches!(
            op,
            Binary::And | Binary::Or | Binary::Xor | Binary::Eqv | Binary::Imp | Binary::Modulo | Binary::IntegerDivide
        );
        if integral && sized {
            // QB still rounds a floating operand to LONG; C's conversions
            // choose the rest.
            if matches!(left_type, SINGLE | DOUBLE) {
                left_operand = self.convert(left_operand, left_type, LONG)?;
                left_type = LONG;
            }
            if matches!(right_type, SINGLE | DOUBLE) {
                right_operand = self.convert(right_operand, right_type, LONG)?;
                right_type = LONG;
            }
        } else if integral {
            // QB rounds floating operands before every integral/logical
            // operator. Any floating operand selects LONG evaluation; BYTE is
            // promoted to INTEGER. Keep both conversions explicit in HIR.
            let target = if (matches!(op, Binary::Modulo | Binary::IntegerDivide) && !hardware_idiv)
                || matches!(left_type, SINGLE | DOUBLE)
                || matches!(right_type, SINGLE | DOUBLE)
                || left_type == LONG
                || right_type == LONG
            {
                LONG
            } else {
                INTEGER
            };
            left_operand = self.convert(left_operand, left_type, target)?;
            right_operand = self.convert(right_operand, right_type, target)?;
            left_type = target;
            right_type = target;
        }
        let common = common_type(left_type, right_type, op)?;
        let left_operand = self.convert(left_operand, left_type, common)?;
        let right_operand = self.convert(right_operand, right_type, common)?;
        if op == Binary::Imp {
            let temporary = self.value(common);
            self.emit("not", vec![temporary], vec![left_operand]);
            let combined = self.value(common);
            self.emit("or", vec![combined], vec![Operand::Value(temporary), right_operand]);
            return Ok((Operand::Value(combined), common));
        }
        if op == Binary::Eqv {
            let combined = self.value(common);
            self.emit("xor", vec![combined], vec![left_operand, right_operand]);
            let result = self.value(common);
            self.emit("not", vec![result], vec![Operand::Value(combined)]);
            return Ok((Operand::Value(result), common));
        }
        let result_type = if comparison {
            BOOLEAN
        } else if narrow_divmod {
            INTEGER
        } else {
            common
        };
        let result = self.value(if narrow_divmod { common } else { result_type });
        let operation = if matches!(common, SINGLE | DOUBLE) {
            match op {
                Binary::Add => "fadd",
                Binary::Subtract => "fsub",
                Binary::Multiply => "fmul",
                Binary::Divide => "fdiv",
                _ => binary_name(op),
            }
        } else if unsigned(common) {
            unsigned_name(op)
        } else {
            binary_name(op)
        };
        // BC's divide traps on a zero divisor and the error names the
        // statement; MIR's `sdiv` by zero is undefined, which -O2
        // deletes (`x% = 5 \ y%` with y% = 0 and x% unused printed on):
        // the zero divisor is an explicit ERROR 11 here, as
        // -fsanitize=integer-divide-by-zero made it.
        if matches!(op, Binary::Modulo | Binary::IntegerDivide) && !matches!(common, SINGLE | DOUBLE) {
            self.division_checked(&left_operand, &right_operand, common, narrow_divmod, true)?;
            if !narrow_divmod && !hardware_idiv {
                self.wrapped_division(op, operation, result, left_operand, right_operand, common)?;
                return Ok((Operand::Value(result), result_type));
            }
        }
        if self.options.checked_overflow
            && matches!(common, INTEGER | LONG)
            && (matches!(op, Binary::Add | Binary::Subtract) || (op == Binary::Multiply && common == INTEGER))
        {
            self.overflow_checked(operation, result, left_operand, right_operand, common)?;
            return Ok((Operand::Value(result), result_type));
        }
        self.emit(operation, vec![result], vec![left_operand, right_operand]);
        if narrow_divmod {
            let narrowed = self.value(INTEGER);
            self.emit("convert", vec![narrowed], vec![Operand::Value(result)]);
            Ok((Operand::Value(narrowed), result_type))
        } else {
            Ok((Operand::Value(result), result_type))
        }
    }

    /// An operator with a CURRENCY operand, by BC's rule: a float operand
    /// makes it a DOUBLE operation; otherwise `+ - * ` and the comparisons are
    /// CURRENCY's own (an integer operand scaled by 10000) and `/` is DOUBLE.
    fn currency_binary(
        &mut self,
        op: Binary,
        (left, left_type): (Operand, u32),
        (right, right_type): (Operand, u32),
    ) -> Result<(Operand, u32), SemanticError> {
        let comparison = matches!(
            op,
            Binary::Eq | Binary::NotEqual | Binary::Less | Binary::LessEqual | Binary::Greater | Binary::GreaterEqual
        );
        if !comparison && !matches!(
            op,
            Binary::Add | Binary::Subtract | Binary::Multiply | Binary::Divide
        ) {
            return self.unsupported("an operator on a CURRENCY value");
        }
        let floating =
            matches!(left_type, SINGLE | DOUBLE) || matches!(right_type, SINGLE | DOUBLE) || op == Binary::Divide;
        let common = if floating { DOUBLE } else { CURRENCY };
        let left = self.convert(left, left_type, common)?;
        let right = self.convert(right, right_type, common)?;
        if comparison {
            return Ok((self.computed(binary_name(op), BOOLEAN, vec![left, right]), BOOLEAN));
        }
        if floating {
            let operation = match op {
                Binary::Add => "fadd",
                Binary::Subtract => "fsub",
                Binary::Multiply => "fmul",
                _ => "fdiv",
            };
            return Ok((self.computed(operation, DOUBLE, vec![left, right]), DOUBLE));
        }
        if op == Binary::Multiply {
            return Ok((self.currency_product(left, right)?, CURRENCY));
        }
        // BC raises Overflow whatever /D says.
        let result = self.value(CURRENCY);
        self.overflow_checked(binary_name(op), result, left, right, CURRENCY)?;
        Ok((Operand::Value(result), CURRENCY))
    }

    /// `left * right / 10000` of two CURRENCY values as BC's `__aFcymul` gives
    /// it: the exact product rounded to even, and the integer indefinite,
    /// i64 minimum, where it does not fit, with no error. Neither 128 bits
    /// nor a call are needed: with a = a1*10000 + a0 and b = b1*10000 + b0
    /// the quotient is a1*b + a0*b1 + a0*b0/10000, whose sum may wrap and
    /// whose last term is the only fraction. A double estimate of the
    /// quotient says how many 2^64 the wrapped sum is off by.
    fn currency_product(
        &mut self,
        left: Operand,
        right: Operand,
    ) -> Result<Operand, SemanticError> {
        let constant = |value: i64| Operand::Constant(CURRENCY, Number::Integer(value));
        let scale = constant(10_000);
        let split = |this: &mut Self, value: Operand| {
            let high = this.computed("div", CURRENCY, vec![value.clone(), scale.clone()]);
            let multiple = this.computed("mul", CURRENCY, vec![high.clone(), scale.clone()]);
            (high, this.computed("sub", CURRENCY, vec![value, multiple]))
        };
        let (left_high, left_low) = split(self, left.clone());
        let (right_high, right_low) = split(self, right.clone());
        let wide = self.computed("mul", CURRENCY, vec![left_high, right.clone()]);
        let cross = self.computed("mul", CURRENCY, vec![left_low.clone(), right_high]);
        let sum = self.computed("add", CURRENCY, vec![wide, cross]);
        // the fraction: floor(low*low / 10000) joins the sum, the remainder in
        // [0, 10000) rounds it
        let fraction = self.computed("mul", CURRENCY, vec![left_low, right_low]);
        let quotient = self.computed("div", CURRENCY, vec![fraction.clone(), scale.clone()]);
        let multiple = self.computed("mul", CURRENCY, vec![quotient.clone(), scale.clone()]);
        let remainder = self.computed("sub", CURRENCY, vec![fraction, multiple]);
        let result = self.temporary(CURRENCY)?;
        let negative = self.computed("lt", BOOLEAN, vec![remainder.clone(), constant(0)]);
        let floor = self.computed("sub", CURRENCY, vec![quotient.clone(), constant(1)]);
        let rounded_down = self.conditional_value(negative.clone(), floor, quotient);
        let shifted = self.computed("add", CURRENCY, vec![remainder.clone(), scale.clone()]);
        let remainder = self.conditional_value(negative, shifted, remainder);
        let whole = self.computed("add", CURRENCY, vec![sum, rounded_down]);
        let odd = {
            let low_bit = self.computed("and", CURRENCY, vec![whole.clone(), constant(1)]);
            self.computed("ne", BOOLEAN, vec![low_bit, constant(0)])
        };
        let above = self.computed("gt", BOOLEAN, vec![remainder.clone(), constant(5_000)]);
        let tie = self.computed("eq", BOOLEAN, vec![remainder, constant(5_000)]);
        let tie_odd = self.computed("and", BOOLEAN, vec![tie, odd]);
        let up = self.computed("or", BOOLEAN, vec![above, tie_odd]);
        let bumped = self.computed("add", CURRENCY, vec![whole.clone(), constant(1)]);
        let value = self.conditional_value(up, bumped, whole);
        // overflow: the true quotient is `value` plus k * 2^64, and a double
        // knows k
        let left_double = self.computed("convert", DOUBLE, vec![left]);
        let right_double = self.computed("convert", DOUBLE, vec![right]);
        let factor = self.floating_literal("10000", DOUBLE)?;
        let product = self.computed("fmul", DOUBLE, vec![left_double, right_double]);
        let estimate = self.computed("fdiv", DOUBLE, vec![product, factor]);
        let wrapped = self.computed("convert", DOUBLE, vec![value.clone()]);
        let difference = self.computed("fsub", DOUBLE, vec![estimate, wrapped]);
        let modulus = self.floating_literal("18446744073709551616", DOUBLE)?;
        let count = self.computed("fdiv", DOUBLE, vec![difference, modulus]);
        let half = self.floating_literal("0.5", DOUBLE)?;
        let low = self.floating_literal("-0.5", DOUBLE)?;
        let above = self.computed("gt", BOOLEAN, vec![count.clone(), half]);
        let below = self.computed("lt", BOOLEAN, vec![count, low]);
        let overflowed = self.computed("or", BOOLEAN, vec![above, below]);
        let value = self.conditional_value(overflowed, constant(i64::MIN), value);
        self.emit("store", Vec::new(), vec![Operand::Place(result), value]);
        let loaded = self.value(CURRENCY);
        self.emit("load", vec![loaded], vec![Operand::Place(result)]);
        Ok(Operand::Value(loaded))
    }

    /// `then` where `condition` holds, else `otherwise`, through a cell.
    fn conditional_value(
        &mut self,
        condition: Operand,
        then: Operand,
        otherwise: Operand,
    ) -> Operand {
        let type_id = CURRENCY;
        let cell = self.temporary(type_id).expect("a CURRENCY cell");
        let (yes, no, join) = (self.new_block(), self.new_block(), self.new_block());
        self.terminate("branch", vec![condition], vec![yes, no]).expect("an open block");
        for (block, value) in [(yes, then), (no, otherwise)] {
            self.select_block(block);
            self.emit("store", Vec::new(), vec![Operand::Place(cell), value]);
            self.terminate("jump", Vec::new(), vec![join]).expect("an open block");
        }
        self.select_block(join);
        let loaded = self.value(type_id);
        self.emit("load", vec![loaded], vec![Operand::Place(cell)]);
        Operand::Value(loaded)
    }

    /// `operand` as BC's routine for `routine` takes it: ERROR where it is out
    /// of the range `intrinsics::ARGUMENT_CHECKS` gives. A float value does
    /// not cross a block, so it is kept in a cell and read again.
    fn argument_checked(
        &mut self,
        routine: &str,
        operand: Operand,
        type_id: u32,
    ) -> Result<Operand, SemanticError> {
        let Some(check) = intrinsics::argument_check(routine) else { return Ok(operand) };
        // The operand is compared where it is and read again after the branch:
        // a cell would round it to the variable's width (D-RFP5).
        let mut tested = operand.clone();
        if check.range == intrinsics::Range::AbsAbove {
            tested = self.computed("fabs", type_id, vec![tested]);
        }
        let bound = self.floating_literal(check.bound, type_id)?;
        let op = match check.range {
            intrinsics::Range::AtMost => "le",
            intrinsics::Range::AtLeast => "ge",
            intrinsics::Range::AbsAbove => "gt",
        };
        let truth = self.value(BOOLEAN);
        self.emit(op, vec![truth], vec![tested, bound]);
        self.raise_if(Operand::Value(truth), check.error)?;
        Ok(operand)
    }

    /// ERROR `number` where `condition` holds, raised as ERROR raises it.
    fn raise_if(
        &mut self,
        condition: Operand,
        number: i64,
    ) -> Result<(), SemanticError> {
        let raise = self.error_block();
        let next = self.new_block();
        self.terminate("branch", vec![condition], vec![raise, next])?;
        self.select_block(raise);
        self.emit_runtime_call("B$SERR", Vec::new(), vec![Operand::Constant(INTEGER, Number::Integer(number))]);
        self.terminate("unreachable", Vec::new(), Vec::new())?;
        self.select_block(next);
        Ok(())
    }

    /// `op` of `operands`, of `type_id`, as a value.
    fn computed(
        &mut self,
        op: &'static str,
        type_id: u32,
        operands: Vec<Operand>,
    ) -> Operand {
        let result = self.value(type_id);
        self.emit(op, vec![result], operands);
        Operand::Value(result)
    }

    /// ERROR 11, Division by zero, where BC's divide traps: a zero divisor,
    /// and for INTEGER operands (`narrow`, divided as LONG) -32768 by -1,
    /// whose quotient overflows the 16-bit divide. A LONG MIN by -1 wraps in
    /// BC's software divide.
    fn division_checked(
        &mut self,
        dividend: &Operand,
        divisor: &Operand,
        type_id: u32,
        narrow: bool,
        zero_too: bool,
    ) -> Result<(), SemanticError> {
        let constant = |operand: &Operand| match operand {
            Operand::Constant(_, Number::Integer(value)) => Some(*value),
            _ => None,
        };
        let long = |value: i64| Operand::Constant(type_id, Number::Integer(value));
        if zero_too && constant(divisor).is_none_or(|value| value == 0) {
            let zero = self.computed("eq", BOOLEAN, vec![divisor.clone(), long(0)]);
            self.raise_if(zero, 11)?;
        }
        if narrow
            && constant(divisor).is_none_or(|value| value == -1)
            && constant(dividend).is_none_or(|value| value == -32768)
        {
            // Both hold where (divisor + 1) | (dividend + 32768) is 0: INTEGER
            // operands, as LONG, overflow neither sum.
            let one = self.computed("add", type_id, vec![divisor.clone(), long(1)]);
            let low = self.computed("add", type_id, vec![dividend.clone(), long(32768)]);
            let either = self.computed("or", type_id, vec![one, low]);
            let both = self.computed("eq", BOOLEAN, vec![either, long(0)]);
            self.raise_if(both, 11)?;
        }
        Ok(())
    }

    /// ERROR 6, Overflow, where `value` of `from` does not fit INTEGER: BC's
    /// /D narrowing check.
    fn narrowing_checked(
        &mut self,
        value: &Operand,
        from: u32,
    ) -> Result<(), SemanticError> {
        let bound = |value: i64| Operand::Constant(from, Number::Integer(value));
        let low = self.computed("lt", BOOLEAN, vec![value.clone(), bound(-32768)]);
        self.raise_if(low, 6)?;
        let high = self.computed("gt", BOOLEAN, vec![value.clone(), bound(32767)]);
        self.raise_if(high, 6)
    }

    /// `operation` of `left` and `right`, INTEGER or LONG, into `result`,
    /// raising ERROR 6 where it overflows as BC's /D checks it: INTEGER
    /// computed as LONG and narrowed; LONG + and - by their operands' and
    /// result's signs. BC's LONG multiply is software and unchecked.
    fn overflow_checked(
        &mut self,
        operation: &'static str,
        result: u32,
        left: Operand,
        right: Operand,
        type_id: u32,
    ) -> Result<(), SemanticError> {
        if type_id == INTEGER {
            let left = self.convert(left, INTEGER, LONG)?;
            let right = self.convert(right, INTEGER, LONG)?;
            let wide = self.computed(operation, LONG, vec![left, right]);
            self.narrowing_checked(&wide, LONG)?;
            self.emit("convert", vec![result], vec![wide]);
            return Ok(());
        }
        self.emit(operation, vec![result], vec![left.clone(), right.clone()]);
        let sum = Operand::Value(result);
        // An add overflows where both operands' signs differ from the sum's;
        // a subtract where theirs differ and the left's differs from it.
        let (one, other) = if operation == "add" {
            (self.computed("xor", type_id, vec![left, sum.clone()]), self.computed("xor", type_id, vec![right, sum]))
        } else {
            (self.computed("xor", type_id, vec![left.clone(), right]), self.computed("xor", type_id, vec![left, sum]))
        };
        let signs = self.computed("and", type_id, vec![one, other]);
        let overflowed = self.computed("lt", BOOLEAN, vec![signs, Operand::Constant(type_id, Number::Integer(0))]);
        self.raise_if(overflowed, 6)
    }

    /// A LONG `dividend \ divisor` or MOD into `result` that wraps where
    /// the divisor is -1, as BC's software divide does, rather than trap
    /// in the processor's.
    fn wrapped_division(
        &mut self,
        op: Binary,
        operation: &'static str,
        result: u32,
        dividend: Operand,
        divisor: Operand,
        type_id: u32,
    ) -> Result<(), SemanticError> {
        // The processor traps only on LONG minimum divided by -1: any other
        // dividend, as any other divisor, has the processor's own answer.
        if matches!(
            divisor,
            Operand::Constant(_, Number::Integer(value)) if value != -1
        ) || matches!(
            dividend,
            Operand::Constant(_, Number::Integer(value)) if value != i64::from(i32::MIN)
        ) {
            self.emit(operation, vec![result], vec![dividend, divisor]);
            return Ok(());
        }
        let place = self.compiler_temporary("$quotient", type_id)?;
        let negative = self.value(BOOLEAN);
        self.emit("eq", vec![negative], vec![divisor.clone(), Operand::Constant(type_id, Number::Integer(-1))]);
        let (negated, divide, join) = (self.new_block(), self.new_block(), self.new_block());
        self.terminate("branch", vec![Operand::Value(negative)], vec![negated, divide])?;
        self.select_block(negated);
        let wrapped = if op == Binary::IntegerDivide {
            let value = self.value(type_id);
            self.emit("sub", vec![value], vec![Operand::Constant(type_id, Number::Integer(0)), dividend.clone()]);
            Operand::Value(value)
        } else {
            Operand::Constant(type_id, Number::Integer(0))
        };
        self.emit("store", Vec::new(), vec![Operand::Place(place), wrapped]);
        self.terminate("jump", Vec::new(), vec![join])?;
        self.select_block(divide);
        let quotient = self.value(type_id);
        self.emit(operation, vec![quotient], vec![dividend, divisor]);
        self.emit("store", Vec::new(), vec![Operand::Place(place), Operand::Value(quotient)]);
        self.terminate("jump", Vec::new(), vec![join])?;
        self.select_block(join);
        self.emit("load", vec![result], vec![Operand::Place(place)]);
        Ok(())
    }

    fn string_syntax(
        &self,
        expression: &Expr,
    ) -> bool {
        if self.string_constant_use(expression).is_some() {
            return true;
        }
        if let Expr::Unary { op: Unary::Grouped, operand, .. } = expression {
            return self.string_syntax(operand);
        }
        if self.place_syntax_type(expression).is_some_and(|type_id| self.string_width(type_id).is_some()) {
            return true;
        }
        match expression {
            Expr::Literal(Literal::String(_), _) => true,
            Expr::Name(name, _)
                if self.intrinsic(name).is_some_and(|intrinsic| intrinsic.result == ResultClass::String) =>
            {
                true
            }
            Expr::Name(name, _) if suffix(name) == Some(TypeName::String) => true,
            Expr::Name(name, _) => self.bare_function_type(name) == Some(STRING),
            Expr::Apply { name, .. }
                if self.intrinsic(name).is_some_and(|intrinsic| intrinsic.result == ResultClass::String) =>
            {
                true
            }
            Expr::Apply { name, .. } => {
                self.signatures.get(canonical(name)).is_some_and(|signature| signature.result == Some(STRING))
            }
            Expr::Binary { op: Binary::Add, left, right, .. } => self.string_syntax(left) && self.string_syntax(right),
            Expr::Conditional { then, otherwise, .. } => self.string_syntax(then) || self.string_syntax(otherwise),
            Expr::Slice { .. } => true,
            _ => false,
        }
    }

    fn bare_function_type(
        &self,
        name: &str,
    ) -> Option<u32> {
        if self.variables.contains_key(&self.variable_key(name)) {
            return None;
        }
        self.signatures
            .get(canonical(name))
            .and_then(|signature| signature.parameters.is_empty().then_some(signature.result).flatten())
    }

    fn place_syntax_type(
        &self,
        expression: &Expr,
    ) -> Option<u32> {
        if let Some((name, _)) = self.record_call(expression) {
            return self.resolve_type(Some(&self.detached_results[canonical(name)])).ok();
        }
        match expression {
            Expr::Name(name, _) => self.variables.get(&self.variable_key(name)).map(|one| one.type_id),
            Expr::Apply { name, .. } => self.variables.get(&self.array_key(name)).and_then(|one| one.element),
            Expr::Index { base, .. } => {
                let base = self.place_syntax_type(base)?;
                self.types.iter().find(|one| one.id == base)?.element
            }
            Expr::Field { base, name, .. } => {
                let base = self.place_syntax_type(base)?;
                self.udts.values().find(|one| one.type_id == base)?.fields.get(canonical(name)).map(|one| one.type_id)
            }
            _ => None,
        }
    }

    fn power(
        &mut self,
        left: &Expr,
        right: &Expr,
    ) -> Result<(Operand, u32), SemanticError> {
        if let Ok((exponent_type, exponent_number)) = self.constant(right) {
            let exponent_real = as_real(&exponent_number)?;
            if exponent_real.fract() == 0.0 && exponent_real >= i64::MIN as f64 && exponent_real <= i64::MAX as f64 {
                // An integral constant exponent is valid for a signed base.
                // Exponentiation by squaring keeps it entirely in HIR and
                // needs logarithmic multiplies; negative powers add one
                // reciprocal. This is QGL's pervasive signed `delta ^ 2`.
                let exponent = exponent_real as i64;
                let (base, base_type) = self.expression(left)?;
                let common = common_type(base_type, exponent_type, Binary::Power)?;
                let mut factor = self.convert(base, base_type, common)?;
                let mut result = None;
                let mut magnitude = exponent.unsigned_abs();
                while magnitude != 0 {
                    if magnitude & 1 != 0 {
                        result = Some(if let Some(product) = result {
                            let multiplied = self.value(common);
                            self.emit("fmul", vec![multiplied], vec![product, factor.clone()]);
                            Operand::Value(multiplied)
                        } else {
                            factor.clone()
                        });
                    }
                    magnitude >>= 1;
                    if magnitude != 0 {
                        // A self-multiply names one HIR value twice. Keep the
                        // two x87 operands distinct at the frontend boundary:
                        // the backend deliberately has no cross-block or
                        // duplicate-value float-stack repair tier.
                        let factor_place = self.temporary(common)?;
                        self.emit("store", Vec::new(), vec![Operand::Place(factor_place), factor]);
                        let left_factor = self.value(common);
                        self.emit("load", vec![left_factor], vec![Operand::Place(factor_place)]);
                        let right_factor = self.value(common);
                        self.emit("load", vec![right_factor], vec![Operand::Place(factor_place)]);
                        let squared = self.value(common);
                        self.emit(
                            "fmul",
                            vec![squared],
                            vec![Operand::Value(left_factor), Operand::Value(right_factor)],
                        );
                        factor = Operand::Value(squared);
                    }
                }
                let Some(result) = result else {
                    return Ok((self.floating_literal("1.0", common)?, common));
                };
                if exponent < 0 {
                    let one = self.floating_literal("1.0", common)?;
                    let reciprocal = self.value(common);
                    self.emit("fdiv", vec![reciprocal], vec![one, result]);
                    return Ok((Operand::Value(reciprocal), common));
                }
                return Ok((result, common));
            }
        }

        if self.options.without_extended_float {
            return self.library_power(left, right);
        }

        // x87 has no single POW instruction. Keep the mathematical structure
        // visible as log2(base), exponent multiply, exp2. That identity holds
        // for a positive base, which a constant one proves here.
        let Some((base_type, base)) =
            self.constant(left).ok().filter(|(_, base)| as_real(base).is_ok_and(|value| value > 0.0))
        else {
            return self.general_power(left, right);
        };
        let (exponent, exponent_type) = self.expression(right)?;
        let common = common_type(base_type, exponent_type, Binary::Power)?;
        let exponent = self.convert(exponent, exponent_type, common)?;

        // The renderer's pervasive 2^i case is exact. Strength-reduce every
        // positive integral power-of-two base generally, so no FLD/FYL2X is
        // left for a compile-time logarithm.
        let logarithm = match base {
            Number::Integer(value) if value > 0 && (value & (value - 1)) == 0 => {
                self.floating_literal(&(value.ilog2()).to_string(), common)?
            }
            base => {
                let base = match base {
                    Number::Integer(value) => Operand::Constant(base_type, Number::Integer(value)),
                    Number::Real(value) => self.floating_literal(&value, base_type)?,
                };
                let base = self.convert(base, base_type, common)?;
                let logarithm = self.value(common);
                self.emit("flog2", vec![logarithm], vec![base]);
                Operand::Value(logarithm)
            }
        };
        let product = self.value(common);
        self.emit("fmul", vec![product], vec![logarithm, exponent]);
        let product = self.argument_checked("fexp2", Operand::Value(product), common)?;
        let result = self.value(common);
        self.emit("fexp2", vec![result], vec![product]);
        Ok((Operand::Value(result), common))
    }

    /// `x ^ y` as a call to the runtime's `pow` (`B$LPOW`), which raises the
    /// errors of B$POW4 itself. Each operand goes through a DOUBLE cell as it
    /// is evaluated, so none crosses the other's blocks.
    fn library_power(
        &mut self,
        left: &Expr,
        right: &Expr,
    ) -> Result<(Operand, u32), SemanticError> {
        let (base, base_type) = self.expression(left)?;
        let base = self.convert(base, base_type, DOUBLE)?;
        let x = self.temporary(DOUBLE)?;
        self.emit("store", Vec::new(), vec![Operand::Place(x), base]);
        let (exponent, exponent_type) = self.expression(right)?;
        let common = common_type(base_type, exponent_type, Binary::Power)?;
        let exponent = self.convert(exponent, exponent_type, DOUBLE)?;
        let y = self.temporary(DOUBLE)?;
        self.emit("store", Vec::new(), vec![Operand::Place(y), exponent]);
        let pointer_type = self.pointer_type(DOUBLE);
        let pointer = self.value(pointer_type);
        self.emit_runtime_call("B$LPOW", vec![pointer], vec![Operand::Place(x), Operand::Place(y)]);
        let power = self.value(DOUBLE);
        self.emit(
            "load",
            vec![power],
            vec![Operand::Indirect { base: pointer, offset: 0, type_id: DOUBLE, volatile: false, inbounds: false }],
        );
        Ok((self.convert(Operand::Value(power), DOUBLE, common)?, common))
    }

    /// A DOUBLE rounded to the integer type `to` as the x87's `fist` does: to
    /// nearest, ties to even, and a value past the type the integer
    /// indefinite (its lowest value), with no error. A target without the x87
    /// leaves that conversion's overflow to its own `lrint`. The test is on the
    /// double, before the rounding: the highest value of the type is odd, so
    /// half past it rounds up and out, and the lowest is even, so half below it
    /// rounds in.
    fn indefinite_integer(
        &mut self,
        operand: Operand,
        to: u32,
    ) -> Result<Operand, SemanticError> {
        let Some(range) = integer_range(to).filter(|range| *range.start() < 0) else {
            return self.convert(operand, DOUBLE, to);
        };
        let top = self.floating_literal(&format!("{}.5", range.end()), DOUBLE)?;
        let bottom = self.floating_literal(&format!("{}.5", range.start()), DOUBLE)?;
        let above = self.computed("ge", BOOLEAN, vec![operand.clone(), top]);
        let below = self.computed("lt", BOOLEAN, vec![operand.clone(), bottom]);
        let past = self.computed("or", BOOLEAN, vec![above, below]);
        let rounded = self.convert(operand, DOUBLE, to)?;
        let wide = self.computed("convert", CURRENCY, vec![rounded]);
        let chosen = self.conditional_value(past, Operand::Constant(CURRENCY, Number::Integer(*range.start())), wide);
        let narrow = self.value(to);
        self.emit("convert", vec![narrow], vec![chosen]);
        Ok(Operand::Value(narrow))
    }

    /// A DOUBLE scaled to CURRENCY by the runtime (`B$LFPC`), which does what
    /// the x87 does for B$FPCY with integers: the product rounded to 64 bits,
    /// then to the nearest integer, ties to even.
    fn library_scaled_float(
        &mut self,
        operand: Operand,
    ) -> Result<Operand, SemanticError> {
        let x = self.temporary(DOUBLE)?;
        self.emit("store", Vec::new(), vec![Operand::Place(x), operand]);
        let pointer_type = self.pointer_type(CURRENCY);
        let pointer = self.value(pointer_type);
        self.emit_runtime_call("B$LFPC", vec![pointer], vec![Operand::Place(x)]);
        let scaled = self.value(CURRENCY);
        self.emit(
            "load",
            vec![scaled],
            vec![Operand::Indirect { base: pointer, offset: 0, type_id: CURRENCY, volatile: false, inbounds: false }],
        );
        Ok(Operand::Value(scaled))
    }

    /// `x ^ y` over B$POW4's whole domain, measured under BC 4.5: 2^.5 is
    /// 1.414214, -2^3 is -8, 0^0 is 1, 0^2 is 0; 0^-1 and -8^(1/3) raise
    /// error 5. A float value neither crosses a block nor is read twice, so
    /// each block reloads x and y from their cells.
    fn general_power(
        &mut self,
        left: &Expr,
        right: &Expr,
    ) -> Result<(Operand, u32), SemanticError> {
        let (base, base_type) = self.expression(left)?;
        let (exponent, exponent_type) = self.expression(right)?;
        let common = common_type(base_type, exponent_type, Binary::Power)?;
        let base = self.convert(base, base_type, common)?;
        let exponent = self.convert(exponent, exponent_type, common)?;
        let [x, y, result] = [self.temporary(common)?, self.temporary(common)?, self.temporary(common)?];
        self.emit("store", Vec::new(), vec![Operand::Place(x), base]);
        self.emit("store", Vec::new(), vec![Operand::Place(y), exponent]);
        let load = |this: &mut Self, place: u32| {
            let value = this.value(common);
            this.emit("load", vec![value], vec![Operand::Place(place)]);
            Operand::Value(value)
        };
        let compare = |this: &mut Self, op: &'static str, place: u32, literal: &str| {
            let left = load(this, place);
            let right = this.floating_literal(literal, common)?;
            let truth = this.value(BOOLEAN);
            this.emit(op, vec![truth], vec![left, right]);
            Ok::<_, SemanticError>(Operand::Value(truth))
        };
        // exp2(y * log2(magnitude)) into `result`.
        let exponential = |this: &mut Self, negate_base: bool| -> Result<(), SemanticError> {
            let mut magnitude = load(this, x);
            if negate_base {
                let negated = this.value(common);
                this.emit("fneg", vec![negated], vec![magnitude]);
                magnitude = Operand::Value(negated);
            }
            let logarithm = this.value(common);
            this.emit("flog2", vec![logarithm], vec![magnitude]);
            let exponent = load(this, y);
            let product = this.value(common);
            this.emit("fmul", vec![product], vec![Operand::Value(logarithm), exponent]);
            let product = this.argument_checked("fexp2", Operand::Value(product), common)?;
            let power = this.value(common);
            this.emit("fexp2", vec![power], vec![product]);
            this.emit("store", Vec::new(), vec![Operand::Place(result), Operand::Value(power)]);
            Ok(())
        };
        let positive = self.new_block();
        let not_positive = self.new_block();
        let zero = self.new_block();
        let zero_not_positive = self.new_block();
        let negative = self.new_block();
        let negative_integral = self.new_block();
        let odd = self.new_block();
        let illegal = self.error_block();
        let join = self.new_block();
        let constant = |this: &mut Self, literal: &str| -> Result<(), SemanticError> {
            let value = this.floating_literal(literal, common)?;
            this.emit("store", Vec::new(), vec![Operand::Place(result), value]);
            this.terminate("jump", Vec::new(), vec![join])
        };

        let truth = compare(self, "gt", x, "0")?;
        self.terminate("branch", vec![truth], vec![positive, not_positive])?;
        self.select_block(positive);
        exponential(self, false)?;
        self.terminate("jump", Vec::new(), vec![join])?;

        self.select_block(not_positive);
        let truth = compare(self, "eq", x, "0")?;
        self.terminate("branch", vec![truth], vec![zero, negative])?;
        self.select_block(zero);
        let truth = compare(self, "gt", y, "0")?;
        let zero_result = self.new_block();
        self.terminate("branch", vec![truth], vec![zero_result, zero_not_positive])?;
        self.select_block(zero_result);
        constant(self, "0")?;
        self.select_block(zero_not_positive);
        let truth = compare(self, "eq", y, "0")?;
        let one_result = self.new_block();
        self.terminate("branch", vec![truth], vec![one_result, illegal])?;
        self.select_block(one_result);
        constant(self, "1")?;

        // A negative base needs an integral exponent; its parity is the sign.
        self.select_block(negative);
        let exponent = load(self, y);
        let whole = self.convert(exponent, common, LONG)?;
        let whole_cell = self.temporary(LONG)?;
        self.emit("store", Vec::new(), vec![Operand::Place(whole_cell), whole]);
        let whole = self.value(LONG);
        self.emit("load", vec![whole], vec![Operand::Place(whole_cell)]);
        let back = self.convert(Operand::Value(whole), LONG, common)?;
        let exponent = load(self, y);
        let truth = self.value(BOOLEAN);
        self.emit("eq", vec![truth], vec![back, exponent]);
        self.terminate("branch", vec![Operand::Value(truth)], vec![negative_integral, illegal])?;
        self.select_block(negative_integral);
        exponential(self, true)?;
        let whole = self.value(LONG);
        self.emit("load", vec![whole], vec![Operand::Place(whole_cell)]);
        let parity = self.value(LONG);
        self.emit("and", vec![parity], vec![Operand::Value(whole), Operand::Constant(LONG, Number::Integer(1))]);
        let truth = self.value(BOOLEAN);
        self.emit("ne", vec![truth], vec![Operand::Value(parity), Operand::Constant(LONG, Number::Integer(0))]);
        self.terminate("branch", vec![Operand::Value(truth)], vec![odd, join])?;
        self.select_block(odd);
        let magnitude = load(self, result);
        let negated = self.value(common);
        self.emit("fneg", vec![negated], vec![magnitude]);
        self.emit("store", Vec::new(), vec![Operand::Place(result), Operand::Value(negated)]);
        self.terminate("jump", Vec::new(), vec![join])?;

        self.select_block(illegal);
        self.emit_runtime_call("B$SERR", Vec::new(), vec![Operand::Constant(INTEGER, Number::Integer(5))]);
        self.terminate("unreachable", Vec::new(), Vec::new())?;

        self.select_block(join);
        Ok((load(self, result), common))
    }

    /// A constant becomes CURRENCY's scaled integer, as BC folds it; anything
    /// else needs the runtime's conversions, which are not attached yet.
    fn currency_conversion(
        &mut self,
        operand: Operand,
        from: u32,
        to: u32,
    ) -> Result<Operand, SemanticError> {
        const SCALE: i64 = 10_000;
        let operand = match operand {
            Operand::Value(value) if self.literal_values.contains_key(&value) => {
                Operand::Constant(from, self.literal_values[&value].1.clone())
            }
            other => other,
        };
        let scaled = match (&operand, to) {
            (Operand::Constant(_, Number::Integer(value)), CURRENCY) if integral(from) => value.checked_mul(SCALE),
            (Operand::Constant(_, Number::Real(text)), CURRENCY) if matches!(from, SINGLE | DOUBLE) => {
                // BC converts the float, not its text: 1.00005 is a SINGLE just
                // under the half.
                let value = parse_real(text)?;
                Some(scaled_float(if from == SINGLE { f64::from(value as f32) } else { value }))
            }
            _ => return self.currency_runtime_conversion(operand, from, to),
        };
        match scaled {
            Some(value) => Ok(Operand::Constant(CURRENCY, Number::Integer(value))),
            None => self.fail("Overflow"),
        }
    }

    /// A conversion of a value known only at run time: BC's B$I2CY..B$CYFP
    /// are an integer scaling by 10000 and, for a float, that scaling in the
    /// extended format and a round to nearest even with the x87 fist, whose
    /// overflow is the integer indefinite and no error.
    fn currency_runtime_conversion(
        &mut self,
        operand: Operand,
        from: u32,
        to: u32,
    ) -> Result<Operand, SemanticError> {
        let scale = |this: &mut Self| this.floating_literal("10000", DOUBLE);
        if to == CURRENCY {
            if integral(from) {
                let wide = self.value(CURRENCY);
                self.emit("convert", vec![wide], vec![operand]);
                let factor = Operand::Constant(CURRENCY, Number::Integer(10_000));
                return Ok(self.computed("mul", CURRENCY, vec![Operand::Value(wide), factor]));
            }
            if matches!(from, SINGLE | DOUBLE) {
                let operand = self.convert(operand, from, DOUBLE)?;
                if self.options.without_extended_float {
                    return self.library_scaled_float(operand);
                }
                let wide = self.computed("convert", EXTENDED, vec![operand]);
                // A SINGLE holds 10000 exactly, and a 4-byte constant is the
                // pin's pool entry for it where a 10-byte one
                // is not.
                let factor = self.floating_literal("10000", SINGLE)?;
                let factor = self.computed("convert", EXTENDED, vec![factor]);
                let scaled = self.computed("fmul", EXTENDED, vec![wide, factor]);
                return Ok(self.computed("convert", CURRENCY, vec![scaled]));
            }
        } else if from == CURRENCY && (integral(to) || matches!(to, SINGLE | DOUBLE)) {
            let wide = self.computed("convert", DOUBLE, vec![operand]);
            let factor = scale(self)?;
            let quotient = self.computed("fdiv", DOUBLE, vec![wide, factor]);
            if integral(to) && self.options.without_extended_float {
                return self.indefinite_integer(quotient, to);
            }
            return if to == DOUBLE { Ok(quotient) } else { self.convert(quotient, DOUBLE, to) };
        }
        self.fail(format!("cannot convert {} to {} here", self.name(from), self.name(to)))
    }

    fn convert(
        &mut self,
        operand: Operand,
        from: u32,
        to: u32,
    ) -> Result<Operand, SemanticError> {
        if from == to {
            return Ok(operand);
        }
        if from == CURRENCY || to == CURRENCY {
            return self.currency_conversion(operand, from, to);
        }
        let numeric = |type_id| integral(type_id) || matches!(type_id, SINGLE | DOUBLE);
        let allowed = numeric(from) && numeric(to);
        if !allowed {
            return self.fail(format!("cannot convert {} to {} here", self.name(from), self.name(to)));
        }
        if let Operand::Constant(_, Number::Integer(mut value)) = operand {
            if unsigned(to) && integral(from) && integer_width(from) == integer_width(to) {
                // `&HFFFF` is INTEGER -1: to an unsigned type of its width it
                // is the bit pattern it spells.
                value = narrow(value, to);
            }
            if let Some(range) = integer_range(to) {
                if !range.contains(&value) {
                    return self.fail("Math overflow: this number is too large for its type; use a LONG (&) or a floating-point type (! or #)");
                }
                return Ok(Operand::Constant(to, Number::Integer(value)));
            }
        }
        if integer_width(to) == 1 && matches!(from, SINGLE | DOUBLE) {
            // BC rounds to INTEGER (B$FIS2) and keeps the low byte.
            let integer = self.convert(operand, from, INTEGER)?;
            return self.convert(integer, INTEGER, to);
        }
        if integral(from) && matches!(to, SINGLE | DOUBLE) {
            let place = self.temporary(from)?;
            self.emit("store", Vec::new(), vec![Operand::Place(place), operand]);
            let result = self.value(to);
            self.emit("convert", vec![result], vec![Operand::Place(place)]);
            return Ok(Operand::Value(result));
        }
        if self.options.checked_overflow && from == LONG && to == INTEGER {
            self.narrowing_checked(&operand, LONG)?;
        }
        let result = self.value(to);
        self.emit("convert", vec![result], vec![operand]);
        Ok(Operand::Value(result))
    }

    fn array(
        &self,
        name: &str,
    ) -> Result<Variable, SemanticError> {
        self.refuse_other_suffix(name, "()")?;
        match self.variables.get(&self.array_key(name)) {
            Some(variable) => Ok(variable.clone()),
            None => {
                self.refuse_keyword(name)?;
                self.fail(format!("{name} is not an array"))
            }
        }
    }

    /// The intrinsic `name` names, as spelled; none for a keyword the table
    /// lacks, so it is refused rather than read as another's.
    fn intrinsic(
        &self,
        name: &str,
    ) -> Option<&'static intrinsics::Intrinsic> {
        if intrinsics::unsupported(name, self.dialect) {
            return None;
        }
        intrinsics::find(canonical(name), self.dialect)
    }

    /// Refuses a function keyword the table lacks: read as a variable, it
    /// compiled silently to 0 or an empty string (#78).
    fn refuse_keyword(
        &self,
        name: &str,
    ) -> Result<(), SemanticError> {
        if intrinsics::unsupported(name, self.dialect) {
            return self.unsupported(name);
        }
        Ok(())
    }

    /// BC: `x%` after `DIM x AS LONG` is a Duplicate definition, not another
    /// variable; so is `a%(1)` after `DIM a(5) AS LONG`. `marker` is the
    /// namespace's: "" for scalars, "()" for arrays.
    fn refuse_other_suffix(
        &self,
        name: &str,
        marker: &str,
    ) -> Result<(), SemanticError> {
        let Some(sign) = suffix(name).map(|_| &name[canonical(name).len()..]) else { return Ok(()) };
        let declared = self.variables.get(&format!("{}{marker}", canonical(name)));
        match declared.map(|one| (one.element, one.type_id)) {
            Some((element, type_id)) if type_suffix(element.unwrap_or(type_id)) != sign => {
                self.fail("Duplicate definition")
            }
            _ => Ok(()),
        }
    }

    fn variable(
        &mut self,
        name: &str,
    ) -> Result<Variable, SemanticError> {
        self.refuse_keyword(name)?;
        self.refuse_other_suffix(name, "")?;
        let key = self.variable_key(name);
        self.seen.insert(key.clone());
        if let Some(variable) = self.variables.get(&key) {
            return Ok(variable.clone());
        }
        if self.dialect.explicit_declarations() {
            return self.fail(format!("Variable not defined: `{name}` has not been declared; check the spelling, or DIM it (OPTION EXPLICIT requires every variable to be declared)"));
        }
        let declaration = Declaration {
            name: key.clone(),
            type_name: None,
            array: false,
            bounds: Vec::new(),
            fixed_length: None,
            shared: false,
            dynamic: false,
            volatile: false,
            span: crate::syntax::Span { line: 0, start: 0, end: 0 },
        };
        self.declare_as(&declaration, self.implicit_storage)?;
        Ok(self.variables[&key].clone())
    }

    fn constant(
        &self,
        expression: &Expr,
    ) -> Result<(u32, Number), SemanticError> {
        match expression {
            Expr::Omitted(_) => self.fail("omitted argument used as a constant expression"),
            Expr::Conditional { .. } | Expr::In { .. } | Expr::Chain { .. } | Expr::Slice { .. } => {
                self.fail("not a constant expression")
            }
            Expr::Literal(Literal::Integer(value, type_name), _) => {
                Ok((type_id(Some(type_name))?, Number::Integer(*value)))
            }
            Expr::Literal(Literal::Real(value, type_name), _) => {
                Ok((type_id(Some(type_name))?, Number::Real(value.clone())))
            }
            Expr::Literal(Literal::String(_), _) => self.fail("string constant expressions are runtime-only"),
            Expr::Name(name, _) => self
                .constants
                .get(canonical(name))
                .cloned()
                .ok_or_else(|| SemanticError { message: format!("unknown constant {name}") }),
            Expr::Field { .. } => {
                let Some(name) = dotted_name(expression) else { return self.fail("not a constant expression") };
                self.constants
                    .get(canonical(&name))
                    .cloned()
                    .ok_or_else(|| SemanticError { message: format!("unknown constant {name}") })
            }
            Expr::Unary { op, operand, .. } => {
                let (type_id, value) = self.constant(operand)?;
                match (op, value) {
                    (Unary::Positive | Unary::Grouped, value) => Ok((type_id, value)),
                    (Unary::Negative, Number::Integer(value)) => {
                        Ok((type_id, Number::Integer(narrow(-value, type_id))))
                    }
                    (Unary::Negative, Number::Real(value)) => Ok((type_id, real(-parse_real(&value)?, type_id))),
                    (Unary::Not, Number::Integer(value)) => Ok((type_id, Number::Integer(narrow(!value, type_id)))),
                    (Unary::Not, Number::Real(_)) => self.fail("NOT requires an integral constant"),
                    (Unary::ByValue | Unary::Segmented, _) => self.fail("BYVAL and SEG are not constants"),
                }
            }
            Expr::Binary { op, left, right, .. } => {
                let (left_type, left) = self.constant(left)?;
                let (right_type, right) = self.constant(right)?;
                constant_binary(*op, left_type, left, right_type, right)
            }
            Expr::Apply { .. } | Expr::Index { .. } => {
                self.fail("function call or subscript is not a constant expression")
            }
        }
    }

    fn constant_integer(
        &self,
        expression: &Expr,
    ) -> Result<i64, SemanticError> {
        match self.constant(expression)? {
            (_, Number::Integer(value)) => Ok(value),
            _ => self.fail("array bound is not an integer constant"),
        }
    }

    fn value(
        &mut self,
        type_id: u32,
    ) -> u32 {
        let id = self.next_value;
        self.next_value += 1;
        self.values.push((id, type_id));
        id
    }

    fn temporary(
        &mut self,
        type_id: u32,
    ) -> Result<u32, SemanticError> {
        self.compiler_temporary("$arg", type_id)
    }

    /// `value` kept for a block the statement jumps to: a constant is the same
    /// there, and anything else is stored in a cell and loaded
    /// again (a value is its block's).
    fn carried(
        &mut self,
        value: Operand,
        type_id: u32,
    ) -> Result<Carried, SemanticError> {
        if matches!(value, Operand::Constant(..)) {
            return Ok(Carried::Constant(value));
        }
        let cell = self.temporary(type_id)?;
        self.emit("store", Vec::new(), vec![Operand::Place(cell), value]);
        Ok(Carried::Cell(cell))
    }

    /// What `carried` kept, in the block now selected.
    fn reloaded(
        &mut self,
        carried: &Carried,
        type_id: u32,
    ) -> Operand {
        match carried {
            Carried::Constant(value) => value.clone(),
            Carried::Cell(cell) => {
                let value = self.value(type_id);
                self.emit("load", vec![value], vec![Operand::Place(*cell)]);
                Operand::Value(value)
            }
        }
    }

    fn compiler_temporary(
        &mut self,
        prefix: &str,
        type_id: u32,
    ) -> Result<u32, SemanticError> {
        let extent = self.width(type_id);
        // A by-reference argument temporary is passed by address. In the
        // module block it would make the whole block escape, and every call
        // would then be taken to write the loop limits and the rest of it.
        let storage =
            if self.implicit_storage == "module" && prefix == "$arg" { "static" } else { self.implicit_storage };
        if storage != "static" && self.beyond_segment(self.data_offset + extent) {
            return self
                .fail(format!("a temporary value does not fit: the stack frame ({} KiB) is full", self.segment_kib()));
        }
        let (offset, symbol) = if storage == "static" && self.implicit_storage == "module" {
            // One object for them all, so neighbouring constants still store
            // as one wider move.
            if let Some(block) = self.data.iter_mut().find(|object| object.name.starts_with("$arguments")) {
                let offset = block.bytes.len();
                block.bytes.resize(offset + extent, 0);
                (offset as isize, block.id)
            } else {
                let symbol = self.next_data;
                self.next_data += 1;
                self.data.push(DataObject {
                    align: 1,
                    id: symbol,
                    name: format!("$arguments${}", self.next_place),
                    bytes: vec![0; extent],
                    readonly: false,
                    relocations: Vec::new(),
                    linkage: "internal",
                    address: "near",
                    common: false,
                });
                (0, symbol)
            }
        } else if storage == "static" {
            let symbol = self.next_data;
            self.next_data += 1;
            self.data.push(DataObject {
                align: 1,
                id: symbol,
                name: format!("{prefix}${}", self.next_place),
                bytes: vec![0; extent],
                readonly: false,
                relocations: Vec::new(),
                linkage: "internal",
                address: "near",
                common: false,
            });
            (0, symbol)
        } else {
            (self.place_offset(storage, extent), if storage == "local" { 0 } else { 1 })
        };
        let id = self.next_place;
        self.next_place += 1;
        self.places.push(Place {
            volatile: false,
            id,
            name: format!("{prefix}{id}"),
            type_id,
            offset,
            extent,
            storage,
            symbol,
        });
        if storage != "static" {
            self.data_offset += extent;
            self.reserve_module_data(storage);
        }
        Ok(id)
    }

    fn owned_string_temporary(&mut self) -> Result<u32, SemanticError> {
        let extent = self.width(STRING);
        if self.beyond_segment(self.data_offset + extent) {
            return self.fail(format!(
                "a STRING argument does not fit: the temporary storage ({} KiB) is full",
                self.segment_kib()
            ));
        }
        let storage = self.implicit_storage;
        let id = self.next_place;
        self.next_place += 1;
        self.places.push(Place {
            volatile: false,
            id,
            name: format!("$stringArg{id}"),
            type_id: STRING,
            offset: self.place_offset(storage, extent),
            extent,
            storage,
            symbol: if storage == "local" { 0 } else { 1 },
        });
        self.data_offset += extent;
        self.reserve_module_data(storage);
        Ok(id)
    }

    /// The linear base DEF SEG names at one address space: a program-owned
    /// cell, zero until a DEF SEG stores to it.
    fn def_segment_base_place(&mut self) -> u32 {
        let near = integer_type(self.options.near(), true);
        let extent = self.options.near();
        let symbol = if let Some(symbol) = self.def_segment_base_symbol {
            symbol
        } else {
            let symbol = self.next_data;
            self.next_data += 1;
            self.data.push(DataObject {
                align: extent as u32,
                id: symbol,
                name: "$defSegBase".into(),
                bytes: vec![0; extent],
                readonly: false,
                relocations: Vec::new(),
                linkage: "internal",
                address: "near",
                common: false,
            });
            self.def_segment_base_symbol = Some(symbol);
            symbol
        };
        if let Some(place) = self.places.iter().find(|place| place.storage == "static" && place.symbol == symbol) {
            return place.id;
        }
        let place = self.next_place;
        self.next_place += 1;
        self.places.push(Place {
            volatile: false,
            id: place,
            name: "$defSegBase".into(),
            type_id: near,
            offset: 0,
            extent,
            storage: "static",
            symbol,
        });
        place
    }

    fn def_segment_place(&mut self) -> u32 {
        let symbol = if let Some(symbol) = self.def_segment_symbol {
            symbol
        } else {
            let symbol = self.next_data;
            self.next_data += 1;
            self.data.push(DataObject {
                align: 1,
                id: symbol,
                name: "b$seg".into(),
                bytes: Vec::new(),
                readonly: false,
                relocations: Vec::new(),
                linkage: "external",
                address: "near",
                common: false,
            });
            self.def_segment_symbol = Some(symbol);
            symbol
        };
        if let Some(place) = self.places.iter().find(|place| place.storage == "external" && place.symbol == symbol) {
            return place.id;
        }
        let place = self.next_place;
        self.next_place += 1;
        self.places.push(Place {
            volatile: false,
            id: place,
            name: "b$seg".into(),
            type_id: INTEGER,
            offset: 0,
            extent: 2,
            storage: "external",
            symbol,
        });
        place
    }

    fn string_literal(
        &mut self,
        text: &str,
    ) -> Result<u32, SemanticError> {
        Ok(self.string_literal_places(text)?.0)
    }

    fn floating_literal(
        &mut self,
        text: &str,
        type_id: u32,
    ) -> Result<Operand, SemanticError> {
        if type_id == CURRENCY {
            return match scaled_decimal(text) {
                Some(Some(value)) => Ok(Operand::Constant(CURRENCY, Number::Integer(value))),
                Some(None) => self.fail("Overflow"),
                None => self.fail(format!("invalid CURRENCY constant {text}")),
            };
        }
        let bytes = match type_id {
            SINGLE => text
                .parse::<f32>()
                .map(f32::to_le_bytes)
                .map(Vec::from)
                .map_err(|_| SemanticError { message: format!("invalid SINGLE constant {text}") })?,
            DOUBLE => text
                .parse::<f64>()
                .map(f64::to_le_bytes)
                .map(Vec::from)
                .map_err(|_| SemanticError { message: format!("invalid DOUBLE constant {text}") })?,
            _ => return self.fail("internal error: a floating literal has a non-floating type"),
        };
        // BC pools identical floating constants across a whole module. Apart
        // from wasting BC_CN, keeping one object per occurrence can consume
        // the near string heap before the first BASIC statement in a large
        // program: QGL's 19 modules crossed that boundary by 3440 bytes.
        let key = (type_id, bytes.clone());
        let symbol = if let Some(symbol) = self.floating_literals.get(&key) {
            *symbol
        } else {
            let symbol = self.next_data;
            self.next_data += 1;
            self.data.push(DataObject {
                align: 1,
                id: symbol,
                name: format!("$float{symbol}"),
                bytes,
                readonly: true,
                relocations: Vec::new(),
                linkage: "internal",
                address: "near",
                common: false,
            });
            self.floating_literals.insert(key, symbol);
            symbol
        };
        let place = self.next_place;
        self.next_place += 1;
        self.places.push(Place {
            volatile: false,
            id: place,
            name: format!("$float{symbol}"),
            type_id,
            offset: 0,
            extent: self.width(type_id),
            storage: "static",
            symbol,
        });
        let value = self.value(type_id);
        self.emit("load", vec![value], vec![Operand::Place(place)]);
        self.literal_values.insert(value, (type_id, Number::Real(text.into())));
        Ok(Operand::Value(value))
    }

    fn string_literal_places(
        &mut self,
        text: &str,
    ) -> Result<(u32, u32, u32), SemanticError> {
        let encoded = crate::source::encode_cp437(text)
            .ok_or_else(|| SemanticError { message: "string literal contains a character outside DOS CP437".into() })?;
        if encoded.len() > i16::MAX as usize {
            return self.fail("string literal exceeds the BASIC string limit");
        }
        let payload_symbol = self.next_data;
        self.next_data += 1;

        // A near runtime keeps one ordinary SD and its bytes together in
        // BC_CN. A far one keeps immutable bytes in FSL_CONST: BC_CN then
        // holds a near bridge to a far SD plus the shared selector-word
        // address. The runtime description says which, and where a near
        // descriptor keeps what.
        let (descriptor_symbol, payload_offset) = if let Some(near) =
            llrm_qbruntime::semantics::descriptor(&self.runtime, self.options.near())
        {
            let mut literal = vec![0; near.size as usize];
            let word = near.word as usize;
            literal[near.length as usize..near.length as usize + word]
                .copy_from_slice(&(encoded.len() as u64).to_le_bytes()[..word]);
            literal.extend_from_slice(&encoded);
            if literal.len() % 2 != 0 {
                literal.push(0);
            }
            self.data.push(DataObject {
                align: 1,
                id: payload_symbol,
                name: format!("$string{payload_symbol}"),
                bytes: literal,
                readonly: true,
                relocations: vec![DataRelocation {
                    at: near.data as usize,
                    target: payload_symbol,
                    addend: near.size as isize,
                    address: "near",
                }],
                linkage: "internal",
                address: "near",
                common: false,
            });
            (payload_symbol, near.size as isize)
        } else {
            let segment_symbol = if let Some(symbol) = self.far_string_segment_symbol {
                symbol
            } else {
                let symbol = self.next_data;
                self.next_data += 1;
                self.data.push(DataObject {
                    align: 1,
                    id: symbol,
                    name: "$fslSegment".into(),
                    bytes: vec![0, 0],
                    readonly: true,
                    relocations: vec![DataRelocation { at: 0, target: payload_symbol, addend: 0, address: "segment" }],
                    linkage: "internal",
                    address: "near",
                    common: false,
                });
                self.far_string_segment_symbol = Some(symbol);
                symbol
            };

            let mut payload_bytes = vec![0, 0, 0, 0];
            payload_bytes.extend_from_slice(&(encoded.len() as u16).to_le_bytes());
            payload_bytes.extend_from_slice(&encoded);
            if payload_bytes.len() % 2 != 0 {
                payload_bytes.push(0);
            }
            self.data.push(DataObject {
                align: 1,
                id: payload_symbol,
                name: format!("$string{payload_symbol}$payload"),
                bytes: payload_bytes,
                readonly: true,
                relocations: vec![DataRelocation { at: 2, target: payload_symbol, addend: 4, address: "near" }],
                linkage: "internal",
                address: "far",
                common: false,
            });

            let descriptor_symbol = self.next_data;
            self.next_data += 1;
            self.data.push(DataObject {
                align: 1,
                id: descriptor_symbol,
                name: format!("$string{payload_symbol}$descriptor"),
                bytes: vec![0, 0, 0, 0],
                readonly: true,
                relocations: vec![
                    DataRelocation { at: 0, target: payload_symbol, addend: 2, address: "near" },
                    DataRelocation { at: 2, target: segment_symbol, addend: 0, address: "near" },
                ],
                linkage: "internal",
                address: "near",
                common: false,
            });
            (descriptor_symbol, 6)
        };
        let place = self.next_place;
        self.next_place += 1;
        self.places.push(Place {
            volatile: false,
            id: place,
            name: format!("$string{payload_symbol}$descriptor"),
            type_id: STRING,
            offset: 0,
            extent: self.width(STRING),
            storage: "static",
            symbol: descriptor_symbol,
        });
        let payload_type = self.opaque_type(format!("string*{}", encoded.len()), encoded.len());
        let payload = self.next_place;
        self.next_place += 1;
        self.places.push(Place {
            volatile: false,
            id: payload,
            name: format!("$string{payload_symbol}$payload"),
            type_id: payload_type,
            offset: payload_offset,
            extent: encoded.len(),
            storage: "static",
            symbol: payload_symbol,
        });
        Ok((place, payload, payload_type))
    }

    /// QB rounds what it stores to a SINGLE or DOUBLE variable to that type (BC
    /// stores through memory), while HIR evaluates floating expressions in
    /// extended precision and the optimizer may keep a variable in a register:
    /// the stored value is made a `round` of itself, which a promoted
    /// variable keeps. One that is exact in its type already loses the round
    /// in the optimizer (`simplify`'s `exact_in_type`). A target without an
    /// extended float evaluates in the type itself, so nothing is rounded.
    fn rounded_store(
        &mut self,
        mut operands: Vec<Operand>,
    ) -> Vec<Operand> {
        if !self.options.float_store || self.options.without_extended_float {
            return operands;
        }
        let Some(&Operand::Value(value)) = operands.get(1) else { return operands };
        let Some(&(_, type_id)) = self.values.iter().find(|(id, _)| *id == value) else { return operands };
        if !matches!(type_id, SINGLE | DOUBLE) {
            return operands;
        }
        let rounded = self.value(type_id);
        let id = self.next_instruction;
        self.next_instruction += 1;
        self.blocks[self.current_block]
            .instructions
            .push(
                Instruction {
                    id,
                    op: "round",
                    results: vec![rounded],
                    operands: vec![Operand::Value(value)],
                    callee: None,
                    tag: None,
                    nowrap: false,
                    line: self.current_source_line,
                },
            );
        operands[1] = Operand::Value(rounded);
        operands
    }

    fn emit(
        &mut self,
        op: &'static str,
        results: Vec<u32>,
        operands: Vec<Operand>,
    ) {
        let operands = if op == "store" { self.rounded_store(operands) } else { operands };
        let id = self.next_instruction;
        self.next_instruction += 1;
        if op == "load" {
            self.load_lines.insert(id, self.current_source_line);
        }
        self.blocks[self.current_block]
            .instructions
            .push(
                Instruction {
                    id,
                    op,
                    results,
                    operands,
                    callee: None,
                    tag: None,
                    nowrap: false,
                    line: self.current_source_line,
                },
            );
    }

    /// Record what the instruction just emitted meant.
    fn tag_last(
        &mut self,
        tag: Tag,
    ) {
        let last = self.blocks[self.current_block].instructions.last_mut().expect("an instruction was just emitted");
        last.tag = Some(tag);
    }

    /// What passing `place` by reference hands the callee.
    fn passed(
        &self,
        place: &Operand,
    ) -> Passing {
        match place {
            Operand::Place(place) => Passing::Variable(*place),
            Operand::Element(place, _) | Operand::Projection { place, .. } => Passing::Element(*place),
            Operand::Indirect { base, .. } => Passing::Pointer(*base),
            Operand::Value(_) | Operand::Constant(..) => Passing::Value,
        }
    }

    /// The call just emitted fills its fixed-length destination `operand`,
    /// `bytes` wide: B$ASSN pads or truncates to it.
    fn filled(
        &mut self,
        operand: usize,
        bytes: usize,
    ) {
        self.calls.last_mut().expect("a call just emitted").fills.push((operand, bytes));
    }

    /// The module zeroes its own `_BSS` where its runtime does not (the
    /// Microsoft ones: the llrm start-up does, and CLEAR's B$SCLR zeroes
    /// BC_DATA only). The driver lays the call down only when `_BSS` holds
    /// something.
    fn zero_bss(&mut self) {
        if self.options.zero_bss {
            self.emit_runtime_call("$QB$ZBSS", Vec::new(), Vec::new());
        }
    }

    fn emit_runtime_call(
        &mut self,
        callee: &str,
        results: Vec<u32>,
        operands: Vec<Operand>,
    ) {
        let order = (0..operands.len()).collect();
        self.emit_call(callee, results, operands, order, false);
    }

    fn emit_string_compare(
        &mut self,
        op: &'static str,
        result: u32,
        left: Operand,
        right: Operand,
    ) {
        let id = self.next_instruction;
        self.next_instruction += 1;
        self.calls.push(CallAbi {
            instruction: id,
            order: vec![0, 1],
            caller_cleanup: false,
            callee: None,
            fills: Vec::new(),
        });
        self.blocks[self.current_block]
            .instructions
            .push(
                Instruction {
                    id,
                    op,
                    results: vec![result],
                    operands: vec![left, right],
                    callee: Some("B$SCMP".into()),
                    tag: None,
                    nowrap: false,
                    line: self.current_source_line,
                },
            );
        self.invalidate_descriptor_cache();
    }

    fn emit_call(
        &mut self,
        callee: &str,
        results: Vec<u32>,
        operands: Vec<Operand>,
        order: Vec<usize>,
        caller_cleanup: bool,
    ) {
        self.emit_call_to(callee, results, operands, order, caller_cleanup, None);
    }

    fn emit_call_to(
        &mut self,
        callee: &str,
        results: Vec<u32>,
        operands: Vec<Operand>,
        order: Vec<usize>,
        caller_cleanup: bool,
        symbol: Option<u32>,
    ) {
        let id = self.next_instruction;
        self.next_instruction += 1;
        self.calls.push(CallAbi { instruction: id, order, caller_cleanup, callee: symbol, fills: Vec::new() });
        self.blocks[self.current_block]
            .instructions
            .push(
                Instruction {
                    id,
                    op: "call",
                    results,
                    operands,
                    callee: Some(callee.into()),
                    tag: None,
                    nowrap: false,
                    line: self.current_source_line,
                },
            );
        self.invalidate_descriptor_cache();
    }

    /// ON ERROR: the runtime takes `handler` (0 for none) from this exact
    /// source position.
    fn register_error_handler(
        &mut self,
        handler: u32,
        local: bool,
    ) {
        if handler != 0 {
            self.error_handlers.insert(handler);
            if self.error_handler.is_none() {
                self.error_handler = Some(handler);
                self.error_handler_local = local;
            }
        }
        // Registration changes at this exact source position.
        // The handler address is a code-layout fact, so retain a
        // zero-argument marker through HIR/MIR and materialize the
        // measured B$OEGA/B$OEGP sequence in the source adapter.
        self.emit_runtime_call(
            &format!("$QB$OERG:{handler}:{}", if local { "L" } else { "G" }),
            Vec::new(),
            Vec::new(),
        );
    }

    fn new_block(&mut self) -> u32 {
        let id = self.next_block;
        self.next_block += 1;
        self.blocks.push(Block { id, instructions: Vec::new(), terminator: None, cold: false });
        id
    }

    /// A block that exists only to raise a runtime error. A call that never
    /// returns is cold without this; it is for one that returns in general.
    fn error_block(&mut self) -> u32 {
        let id = self.new_block();
        self.blocks.last_mut().expect("new_block pushed it").cold = true;
        id
    }

    fn select_block(
        &mut self,
        id: u32,
    ) {
        self.current_block = self.blocks.iter().position(|block| block.id == id).expect("created block");
        self.invalidate_descriptor_cache();
    }

    fn block_open(&self) -> bool {
        self.blocks[self.current_block].terminator.is_none()
    }

    fn terminate(
        &mut self,
        kind: &'static str,
        operands: Vec<Operand>,
        targets: Vec<u32>,
    ) -> Result<(), SemanticError> {
        if !self.block_open() {
            return self.fail("internal error: code was generated after its block had ended");
        }
        self.blocks[self.current_block].terminator = Some(Terminator { kind, operands, targets });
        Ok(())
    }

    fn jump_if_open(
        &mut self,
        target: u32,
    ) {
        if self.block_open() {
            self.blocks[self.current_block].terminator =
                Some(Terminator { kind: "jump", operands: Vec::new(), targets: vec![target] });
        }
    }

    fn return_block(&mut self) -> u32 {
        if let Some(block) = self.return_block {
            block
        } else {
            let block = self.new_block();
            self.return_block = Some(block);
            block
        }
    }

    fn finish(&mut self) {
        if let Some((place, type_id)) = self.result_place {
            let target = self.return_block();
            for block in &mut self.blocks {
                if block.id != target && block.terminator.is_none() {
                    block.terminator = Some(Terminator { kind: "jump", operands: Vec::new(), targets: vec![target] });
                }
            }
            self.select_block(target);
            if type_id == STRING {
                // A function's local result descriptor dies with its runtime
                // frame.  Microsoft BASIC's SCPF copies it to the temporary
                // string chain and returns the surviving descriptor address
                // in AX.  Returning the descriptor's four bytes instead both
                // invents an AX:DX convention and leaves the caller pointing
                // at freed string storage.
                let descriptor = self.near_string_address(Operand::Place(place));
                let pointer_type = self.pointer_type(STRING);
                let result = self.value(pointer_type);
                self.emit_runtime_call("B$SCPF", vec![result], vec![descriptor]);
                self.blocks[self.current_block].terminator =
                    Some(Terminator { kind: "return", operands: vec![Operand::Value(result)], targets: Vec::new() });
            } else {
                // B$ERAS and B$STDL may clobber a scalar return register.
                // Leave this as a cleanup-bearing return block until they
                // have run, then materialize the result from its frame place.
                self.blocks[self.current_block].terminator =
                    Some(Terminator { kind: "return", operands: Vec::new(), targets: Vec::new() });
            }
        }
        for block in &mut self.blocks {
            if block.terminator.is_none() {
                block.terminator = Some(Terminator { kind: "return", operands: Vec::new(), targets: Vec::new() });
            }
        }
    }

    fn materialize_scalar_result(&mut self) {
        let Some((place, type_id)) = self.result_place else {
            return;
        };
        if type_id == STRING {
            // `finish` emits B$SCPF for STRING results before the runtime
            // frame is released. That path returns a temporary descriptor,
            // not the function's owned result place.
            return;
        }
        let target = self.return_block.expect("a function result has a unified return block");
        self.select_block(target);
        let result = self.value(type_id);
        self.emit("load", vec![result], vec![Operand::Place(place)]);
        self.blocks[self.current_block].terminator =
            Some(Terminator { kind: "return", operands: vec![Operand::Value(result)], targets: Vec::new() });
    }

    fn cleanup_local_arrays(&mut self) -> Result<(), SemanticError> {
        // VBDOS erases a STRING array with B$ERS1; QB 4.5 and PDS 7.1 have
        // no such routine and use B$ERAS for every array.
        let strings = if self.runtime == "vbdos" { "B$ERS1" } else { "B$ERAS" };
        let descriptors: Vec<(u32, u32, &'static str)> = self
            .variables
            .values()
            .filter_map(|variable| variable.descriptor_place.map(|place| (place, variable.element)))
            .filter_map(|(place, element)| {
                self.places
                    .iter()
                    .find(|one| one.id == place && one.storage == "local" && !self.frame_arrays.contains_key(&place))
                    .map(|one| (place, one.type_id, if element == Some(STRING) { strings } else { "B$ERAS" }))
            })
            .collect();
        if descriptors.is_empty() {
            return Ok(());
        }
        let returns: Vec<usize> = self
            .blocks
            .iter()
            .enumerate()
            .filter_map(|(index, block)| {
                block.terminator.as_ref().is_some_and(|one| one.kind == "return").then_some(index)
            })
            .collect();
        for block in returns {
            self.current_block = block;
            for (place, type_id, callee) in &descriptors {
                let pointer_type = self.pointer_type(*type_id);
                let pointer = self.value(pointer_type);
                self.emit("address", vec![pointer], vec![Operand::Place(*place)]);
                self.emit_runtime_call(callee, Vec::new(), vec![Operand::Value(pointer)]);
                self.tag_last(Tag::Release { descriptor: pointer });
            }
        }
        Ok(())
    }

    fn cleanup_local_strings(&mut self) -> Result<(), SemanticError> {
        let result = self.result_place.map(|(place, _)| place);
        let descriptors: Vec<u32> = self
            .places
            .iter()
            .filter(|place| place.storage == "local" && place.type_id == STRING && Some(place.id) != result)
            .map(|place| place.id)
            .collect();
        if descriptors.is_empty() {
            return Ok(());
        }
        let returns: Vec<usize> = self
            .blocks
            .iter()
            .enumerate()
            .filter_map(|(index, block)| {
                block.terminator.as_ref().is_some_and(|one| one.kind == "return").then_some(index)
            })
            .collect();
        for block in returns {
            self.current_block = block;
            for place in &descriptors {
                let descriptor = self.near_string_address(Operand::Place(*place));
                self.emit_runtime_call("B$STDL", Vec::new(), vec![descriptor]);
            }
        }
        Ok(())
    }

    fn width(
        &self,
        type_id: u32,
    ) -> usize {
        self.types.iter().find(|one| one.id == type_id).expect("built-in type").width
    }

    fn name(
        &self,
        type_id: u32,
    ) -> &str {
        &self.types.iter().find(|one| one.id == type_id).expect("known type").name
    }

    fn json(&self) -> String {
        let mut facts = llrm_hir::facts::Builder::new("qb");
        // A module that handles errors has a statement table, whose rows
        // are code's lines: its instructions say theirs.
        let lined = self.debugging()
            || (self.options.error_lines && self.functions.iter().any(|one| one.error_handler.is_some()));
        let mut out = String::new();
        write!(out, "{{\"dialect\":\"{}\",\"modules\":[{{\"functions\":[", dialect_name(self.dialect)).unwrap();
        for (function_index, function) in self.functions.iter().enumerate() {
            if function_index != 0 {
                out.push(',');
            }
            out.push_str("{\"blocks\":[");
            for (block_index, block) in function.blocks.iter().enumerate() {
                if block_index != 0 {
                    out.push(',');
                }
                write!(out, "{{\"id\":{},\"instructions\":[", block.id).unwrap();
                for (index, instruction) in block.instructions.iter().enumerate() {
                    if index != 0 {
                        out.push(',');
                    }
                    write!(out, "{{\"callee\":",).unwrap();
                    if let Some(callee) = &instruction.callee {
                        string(&mut out, callee);
                    } else {
                        out.push_str("null");
                    }
                    write!(out, ",\"id\":{},\"op\":\"{}\",\"operands\":[", instruction.id, instruction.op).unwrap();
                    for (operand_index, operand) in instruction.operands.iter().enumerate() {
                        if operand_index != 0 {
                            out.push(',');
                        }
                        operand_json(&mut out, operand, function);
                        if matches!(operand, Operand::Indirect { inbounds: true, .. }) {
                            facts.state(
                                llrm_hir::facts::Subject::Operand {
                                    function: i64::from(function.id),
                                    instruction: i64::from(instruction.id),
                                    operand: operand_index as i64,
                                },
                                llrm_hir::facts::Fact::InBounds,
                            );
                        }
                    }
                    if function.invariant.contains(&instruction.id) {
                        facts.state(
                            llrm_hir::facts::Subject::Instruction {
                                function: i64::from(function.id),
                                id: i64::from(instruction.id),
                            },
                            llrm_hir::facts::Fact::Invariant,
                        );
                    }
                    if let Some(region) = region(instruction, function) {
                        facts.state(
                            llrm_hir::facts::Subject::Instruction {
                                function: i64::from(function.id),
                                id: i64::from(instruction.id),
                            },
                            llrm_hir::facts::Fact::Access(region),
                        );
                    }
                    out.push_str("],\"pure\":false,\"results\":[");
                    numbers(&mut out, &instruction.results);
                    out.push(']');
                    let line = if lined { self.main_line(instruction.line) } else { 0 };
                    if line != 0 {
                        write!(out, ",\"line\":{line}").unwrap();
                    }
                    out.push('}');
                }
                let terminator = block.terminator.as_ref().expect("compiler finishes blocks");
                out.push_str("],\"terminator\":{\"cases\":[],\"kind\":");
                string(&mut out, terminator.kind);
                out.push_str(",\"operands\":[");
                for (index, operand) in terminator.operands.iter().enumerate() {
                    if index != 0 {
                        out.push(',');
                    }
                    operand_json(&mut out, operand, function);
                }
                out.push_str("],\"targets\":[");
                numbers(&mut out, &terminator.targets);
                out.push_str("]}");
                if block.cold {
                    out.push_str(",\"cold\":true");
                }
                out.push('}');
            }
            // CDECL is Microsoft C's convention: a float result comes back
            // as the address of the callee's copy.
            let float_return = |cdecl: bool| if cdecl { ",\"float_return\":\"address\"" } else { "" };
            write!(
                out,
                "],\"abi\":{{\"cleanup\":\"{}\",\"distance\":\"far\"{},\"parameter_bytes\":{}}},\"calls\":[",
                if function.caller_cleanup { "caller" } else { "callee" },
                float_return(function.caller_cleanup),
                function.parameter_bytes
            )
            .unwrap();
            for (index, call) in function.calls.iter().enumerate() {
                if index != 0 {
                    out.push(',');
                }
                write!(
                    out,
                    "{{\"callee\":{},\"cleanup\":\"{}\",\"distance\":\"far\"{},\"instruction\":{},\"order\":[",
                    call.callee.map(|one| one.to_string()).unwrap_or_else(|| "null".into()),
                    if call.caller_cleanup { "caller" } else { "callee" },
                    float_return(call.caller_cleanup && call.callee.is_some()),
                    call.instruction
                )
                .unwrap();
                for (argument, number) in call.order.iter().enumerate() {
                    if argument != 0 {
                        out.push(',');
                    }
                    write!(out, "{number}").unwrap();
                }
                out.push(']');
                out.push('}');
            }
            out.push_str("],\"entry\":1,\"error_handler\":");
            match function.error_handler {
                Some(block) => write!(out, "{block}").unwrap(),
                None => out.push_str("null"),
            }
            write!(out, ",\"error_handler_local\":{}", if function.error_handler_local { "true" } else { "false" })
                .unwrap();
            out.push_str(",\"external_entries\":[");
            numbers(&mut out, &function.external_entries);
            write!(out, "],\"id\":{},\"name\":", function.id).unwrap();
            string(&mut out, &function.name);
            write!(out, ",\"linkage\":\"{}\"", function.linkage).unwrap();
            out.push_str(",\"parameters\":[");
            numbers(&mut out, &function.parameters);
            out.push_str("],\"places\":[");
            for (index, place) in function.places.iter().enumerate() {
                if index != 0 {
                    out.push(',');
                }
                let address = if place.storage == "static" {
                    self.data
                        .iter()
                        .find_map(|object| (object.id == place.symbol).then_some(object.address))
                        .unwrap_or("near")
                } else {
                    "near"
                };
                write!(out, "{{\"address\":\"{}\",\"extent\":{},\"id\":{},\"name\":", address, place.extent, place.id)
                    .unwrap();
                string(&mut out, &place.name);
                write!(
                    out,
                    ",\"offset\":{},\"storage\":\"{}\",\"symbol\":{},\"type\":{},\"volatile\":{}}}",
                    place.offset, place.storage, place.symbol, place.type_id, place.volatile
                )
                .unwrap();
            }
            write!(out, "],\"result_type\":{},\"values\":[", function.result_type).unwrap();
            for (index, (id, type_id)) in function.values.iter().enumerate() {
                if index != 0 {
                    out.push(',');
                }
                write!(out, "{{\"id\":{id},\"type\":{type_id}}}").unwrap();
            }
            out.push_str("]}");
        }
        out.push_str("],\"callables\":[");
        for (index, callable) in self.callables.iter().enumerate() {
            if index != 0 {
                out.push(',');
            }
            write!(out, "{{\"arrays\":[").unwrap();
            for (parameter, (_, _, _, array)) in callable.parameters.iter().enumerate() {
                if parameter != 0 {
                    out.push(',');
                }
                out.push_str(if *array { "true" } else { "false" });
            }
            out.push_str("],\"by_value\":[");
            for (parameter, (_, by_value, _, _)) in callable.parameters.iter().enumerate() {
                if parameter != 0 {
                    out.push(',');
                }
                out.push_str(if *by_value { "true" } else { "false" });
            }
            write!(out, "],\"defined\":{},\"id\":{},\"name\":", callable.defined, callable.id).unwrap();
            string(&mut out, &callable.name);
            out.push_str(",\"parameter_types\":[");
            for (parameter, (type_id, _, _, _)) in callable.parameters.iter().enumerate() {
                if parameter != 0 {
                    out.push(',');
                }
                write!(out, "{type_id}").unwrap();
            }
            out.push_str("],\"result_type\":");
            match callable.result_type {
                Some(type_id) => write!(out, "{type_id}").unwrap(),
                None => out.push_str("null"),
            }
            out.push_str(",\"segmented\":[");
            for (parameter, (_, _, segmented, _)) in callable.parameters.iter().enumerate() {
                if parameter != 0 {
                    out.push(',');
                }
                out.push_str(if *segmented { "true" } else { "false" });
            }
            out.push(']');
            if let Some(symbol) = &callable.symbol {
                out.push_str(",\"symbol\":");
                string(&mut out, symbol);
            }
            out.push('}');
        }
        out.push_str("],\"data\":[");
        for (index, object) in self.data.iter().enumerate() {
            if index != 0 {
                out.push(',');
            }
            out.push('{');
            out.push_str("\"bytes\":[");
            for (byte_index, byte) in object.bytes.iter().enumerate() {
                if byte_index != 0 {
                    out.push(',');
                }
                write!(out, "{byte}").unwrap();
            }
            write!(
                out,
                "],\"address\":\"{}\",\"id\":{},\"linkage\":\"{}\",\"name\":",
                object.address, object.id, object.linkage
            )
            .unwrap();
            string(&mut out, &object.name);
            write!(out, ",\"readonly\":{},\"relocations\":[", object.readonly).unwrap();
            for (relocation_index, relocation) in object.relocations.iter().enumerate() {
                if relocation_index != 0 {
                    out.push(',');
                }
                write!(
                    out,
                    "{{\"addend\":{},\"address\":\"{}\",\"at\":{},\"target\":{}}}",
                    relocation.addend, relocation.address, relocation.at, relocation.target
                )
                .unwrap();
            }
            out.push(']');
            if object.common {
                out.push_str(",\"segment\":\"COMMON\"");
            } else if let Some(element) = self.data_elements.get(&object.id) {
                write!(out, ",\"element\":{element}").unwrap();
            }
            out.push('}');
        }
        out.push_str("],\"id\":1,\"name\":");
        string(&mut out, &self.module_name);
        out.push_str(",\"types\":[");
        for (index, type_) in self.types.iter().enumerate() {
            if index != 0 {
                out.push(',');
            }
            type_json(&mut out, type_);
        }
        out.push(']');
        // What the language promises of each pointer parameter: it is
        // addressable for the bytes it names.
        for function in &self.functions {
            for &(value, bytes) in &function.promises {
                let index =
                    function.parameters.iter().position(|&one| one == value).expect("a promise of a parameter") as i64;
                facts.state(
                    llrm_hir::facts::Subject::Param { function: i64::from(function.id), index },
                    llrm_hir::facts::Fact::Dereferenceable(bytes as u64),
                );
                // A reference is the address of a variable its caller names:
                // never null, never an undefined value.
                let at = llrm_hir::facts::Subject::Param { function: i64::from(function.id), index };
                facts.state(at, llrm_hir::facts::Fact::NonNull).state(at, llrm_hir::facts::Fact::NoUndef);
                if function.no_alias.contains(&(index as usize)) {
                    facts.state(at, llrm_hir::facts::Fact::NoAlias);
                }
            }
        }
        // `mustprogress` deletes a side-effect-free loop it cannot prove ends,
        // which BASIC's delay and wait loops (`FOR i = 1 TO n: NEXT`,
        // `DO WHILE flag = 0: LOOP` for an ON KEY handler) must survive: only
        // a routine with no loop at all, and no call of a routine of the
        // program (which may recurse or loop), states it.
        for function in &self.functions {
            let calls_program = function
                .blocks
                .iter()
                .flat_map(|block| &block.instructions)
                .filter_map(|instruction| instruction.callee.as_deref())
                .any(|callee| self.functions.iter().any(|one| one.name == callee));
            if has_loop(function) || calls_program {
                continue;
            }
            if let Some(callable) = self.callables.iter().find(|one| one.name == function.name) {
                facts.state(
                    llrm_hir::facts::Subject::Callable(i64::from(callable.id)),
                    llrm_hir::facts::Fact::MustProgress,
                );
            }
        }
        // A loop that reaches no far allocation keeps every far descriptor's
        // words.
        // The runtime enters a module's body once and no statement calls it,
        // so `__main` never runs inside itself: GlobalOpt localizes a global
        // to its one accessing function only when that function says it
        // does not recurse, which the pin's early pipeline cannot yet infer.
        if let Some(main) = self.functions.iter().find(|one| one.name == "__main") {
            facts.state(llrm_hir::facts::Subject::Function(i64::from(main.id)), llrm_hir::facts::Fact::NoRecurse);
        }
        for function in &self.functions {
            for &block in &function.quiet_loops {
                facts.state(
                    llrm_hir::facts::Subject::Terminator { function: i64::from(function.id), block: i64::from(block) },
                    llrm_hir::facts::Fact::NoFarAllocation,
                );
            }
        }
        // What the language promises of a FOR counter's add: it does not wrap.
        for function in &self.functions {
            // A signed counter's add does not wrap as signed; an unsigned
            // counter's as unsigned (it may well pass 32767): a
            // counter that wrapped hangs in BC.
            let types: BTreeMap<u32, u32> = function.values.iter().copied().collect();
            for instruction in function.blocks.iter().flat_map(|block| &block.instructions).filter(|one| one.nowrap) {
                let counts_up = instruction
                    .results
                    .first()
                    .and_then(|result| types.get(result))
                    .is_some_and(|&type_id| unsigned(type_id));
                let fact =
                    if counts_up { llrm_hir::facts::Fact::NoUnsignedWrap } else { llrm_hir::facts::Fact::NoSignedWrap };
                facts.state(
                    llrm_hir::facts::Subject::Instruction {
                        function: i64::from(function.id),
                        id: i64::from(instruction.id),
                    },
                    fact,
                );
            }
        }
        // A call that fills a fixed-length destination: the callee writes its
        // first bytes before reading any, reads none and keeps no copy
        // of the pointer.
        for function in &self.functions {
            for call in &function.calls {
                for &(operand, bytes) in &call.fills {
                    let argument = llrm_hir::facts::Subject::Operand {
                        function: i64::from(function.id),
                        instruction: i64::from(call.instruction),
                        operand: operand as i64,
                    };
                    facts
                        .state(argument, llrm_hir::facts::Fact::NoCapture)
                        .state(argument, llrm_hir::facts::Fact::WriteOnly)
                        .state(argument, llrm_hir::facts::Fact::Initializes(bytes as u64));
                }
            }
        }
        // How a word-sized object is placed: on a word. One of numbers states
        // it even at 1, so the alignment of globals may raise it.
        for object in self.data.iter().filter(|object| object.align > 1 || self.data_elements.contains_key(&object.id))
        {
            facts.state(
                llrm_hir::facts::Subject::Object(i64::from(object.id)),
                llrm_hir::facts::Fact::Align(u64::from(object.align)),
            );
        }
        let facts = facts.finish();
        if !facts.is_empty() {
            out.push_str(",\"facts\":");
            out.push_str(&llrm_hir::codec::facts_json(&facts));
        }
        if self.debugging() {
            out.push_str(",\"debug\":");
            out.push_str(&llrm_hir::codec::debug_json(self.debug.built()));
        }
        // The statement table's lines: each main-file line's BASIC number.
        let numbers: BTreeMap<usize, u16> = self
            .numbered_lines
            .iter()
            .map(|(&line, &number)| (self.main_line(line), number))
            .filter(|&(line, number)| line > 0 && number > 0)
            .collect();
        if self.options.error_lines && !numbers.is_empty() {
            out.push_str(",\"line_numbers\":[");
            for (index, (line, number)) in numbers.iter().enumerate() {
                if index != 0 {
                    out.push(',');
                }
                write!(out, "[{line},{number}]").unwrap();
            }
            out.push(']');
        }
        write!(
            out,
            "}}],\"runtime\":\"{}\",\"schema\":5,\"target\":\"i386-real-mode\",\"array_order\":\"{}\",\"float_mode\":\"{}\",\"float_semantics\":\"machine\"{}{}}}\n",
            self.runtime,
            if self.options.row_major { "row-major" } else { "column-major" },
            if self.options.alternate_math {
                "alternate"
            } else {
                "inline"
            },
            if self.own_frames() { ",\"frames\":\"own\"" } else { "" },
            if self.options.run_time_module { ",\"run_time_module\":true" } else { "" }
        )
        .unwrap();
        out
    }

    /// Whether procedures frame themselves where the runtime needs no frame.
    fn own_frames(&self) -> bool {
        !self.options.runtime_frames
    }

    /// Whether `bytes` is more than the target's data segment holds; never
    /// where it has none.
    fn beyond_segment(
        &self,
        bytes: usize,
    ) -> bool {
        self.options.segment_bytes.is_some_and(|most| bytes > most)
    }

    /// The segment's size for a message.
    fn segment_kib(&self) -> usize {
        self.options.segment_bytes.map_or(0, |bytes| bytes / 1024)
    }

    /// BASIC the dialect has, which this compiler cannot make code for yet:
    /// said as that, not as an error in the program.
    fn unsupported<T>(
        &self,
        what: &str,
    ) -> Result<T, SemanticError> {
        self.fail(format!("{what} is valid in this dialect, but this compiler cannot generate code for it yet"))
    }

    fn fail<T>(
        &self,
        message: impl Into<String>,
    ) -> Result<T, SemanticError> {
        let message = message.into();
        Err(SemanticError {
            message: if self.current_source_line == 0 {
                message
            } else {
                format!("line {}: {message}", self.current_source_line)
            },
        })
    }
}

fn scalar(
    id: u32,
    name: &str,
    kind: &'static str,
    width: usize,
    signed: Option<bool>,
    evaluation: &'static str,
) -> Type {
    Type { id, name: name.into(), kind, width, signed, evaluation, element: None, bounds: Vec::new(), address: "none" }
}

fn type_id(type_name: Option<&TypeName>) -> Result<u32, SemanticError> {
    Ok(match type_name.unwrap_or(&TypeName::Single) {
        TypeName::Integer => INTEGER,
        TypeName::Long => LONG,
        TypeName::Single => SINGLE,
        TypeName::Double => DOUBLE,
        TypeName::String => STRING,
        TypeName::Integral { width, signed } => integer_type(*width as usize, *signed),
        TypeName::Named(name) => {
            return Err(SemanticError { message: format!("user-defined type {name} is not attached yet") });
        }
        TypeName::Currency => CURRENCY,
        TypeName::Tuple(_) | TypeName::Array(_) => return Err(tuple_misplaced()),
    })
}

fn type_name(type_id: u32) -> TypeName {
    match type_id {
        INTEGER => TypeName::Integer,
        LONG => TypeName::Long,
        SINGLE => TypeName::Single,
        DOUBLE => TypeName::Double,
        CURRENCY => TypeName::Currency,
        STRING => TypeName::String,
        BYTE | SIGNED_BYTE | UNSIGNED_INTEGER | UNSIGNED_LONG => {
            TypeName::Integral { width: integer_width(type_id) as u8, signed: !unsigned(type_id) }
        }
        _ => unreachable!(),
    }
}

fn suffix(name: &str) -> Option<TypeName> {
    match name.as_bytes().last() {
        Some(b'%') => Some(TypeName::Integer),
        Some(b'&') => Some(TypeName::Long),
        Some(b'!') => Some(TypeName::Single),
        Some(b'#') => Some(TypeName::Double),
        Some(b'$') => Some(TypeName::String),
        Some(b'@') => Some(TypeName::Currency),
        _ => None,
    }
}

fn source_position(span: Span) -> (usize, usize) {
    (span.line, span.start)
}

fn canonical(name: &str) -> &str {
    name.trim_end_matches(['%', '&', '!', '#', '$', '@'])
}

fn type_suffix(type_id: u32) -> &'static str {
    match type_id {
        INTEGER => "%",
        LONG => "&",
        SINGLE => "!",
        DOUBLE => "#",
        CURRENCY => "@",
        STRING => "$",
        _ => "",
    }
}

fn arity_description(
    minimum: usize,
    maximum: usize,
) -> String {
    if minimum == maximum {
        match minimum {
            0 => "no arguments".into(),
            1 => "one argument".into(),
            count => format!("{count} arguments"),
        }
    } else {
        format!("between {minimum} and {maximum} arguments")
    }
}

fn dotted_name(expression: &Expr) -> Option<String> {
    match expression {
        Expr::Name(name, _) => Some(name.clone()),
        Expr::Field { base, name, .. } => {
            let mut result = dotted_name(base)?;
            result.push('.');
            result.push_str(name);
            Some(result)
        }
        _ => None,
    }
}

fn narrow(
    value: i64,
    type_id: u32,
) -> i64 {
    match type_id {
        BYTE => value as u8 as i64,
        SIGNED_BYTE => value as i8 as i64,
        INTEGER => value as i16 as i64,
        UNSIGNED_INTEGER => value as u16 as i64,
        LONG => value as i32 as i64,
        UNSIGNED_LONG => value as u32 as i64,
        _ => value,
    }
}

fn integer_range(type_id: u32) -> Option<std::ops::RangeInclusive<i64>> {
    match type_id {
        BYTE => Some(0..=u8::MAX as i64),
        SIGNED_BYTE => Some(i8::MIN as i64..=i8::MAX as i64),
        INTEGER => Some(i16::MIN as i64..=i16::MAX as i64),
        UNSIGNED_INTEGER => Some(0..=u16::MAX as i64),
        LONG => Some(i32::MIN as i64..=i32::MAX as i64),
        UNSIGNED_LONG => Some(0..=u32::MAX as i64),
        _ => None,
    }
}

/// `x * 10000` as the x87 does it for B$FPCY: the product rounded to the
/// extended format's 64 bits, then to the nearest integer, ties to even. A
/// product beyond 64 bits, or a NaN, is the integer indefinite, i64::MIN, and
/// no error.
fn scaled_float(x: f64) -> i64 {
    if !x.is_finite() {
        return i64::MIN;
    }
    let bits = x.to_bits();
    let (negative, exponent, fraction) = (bits >> 63 != 0, ((bits >> 52) & 0x7ff) as i32, bits & ((1 << 52) - 1));
    let (mantissa, exponent) = if exponent == 0 { (fraction, -1074) } else { (fraction | 1 << 52, exponent - 1075) };
    let shift_right = |value: u128, by: u32| -> u128 {
        if by == 0 {
            return value;
        }
        if by > 127 {
            return 0;
        }
        let (quotient, rest, half) = (value >> by, value & ((1 << by) - 1), 1u128 << (by - 1));
        quotient + u128::from(rest > half || rest == half && quotient & 1 == 1)
    };
    let mut product = u128::from(mantissa) * 10_000;
    let mut exponent = exponent;
    let length = 128 - product.leading_zeros() as i32;
    if length > 64 {
        product = shift_right(product, (length - 64) as u32);
        exponent += length - 64;
    }
    let magnitude = if exponent >= 0 {
        if exponent > 64 {
            return i64::MIN;
        }
        product << exponent
    } else {
        shift_right(product, (-exponent) as u32)
    };
    match i64::try_from(magnitude) {
        Ok(value) if negative => -value,
        Ok(value) => value,
        Err(_) => i64::MIN,
    }
}

/// A decimal literal's value times 10000, rounded half away from zero, exact
/// where a float is not (922337203685477.5807). None where it is no number,
/// `Some(None)` where it does not fit.
fn scaled_decimal(text: &str) -> Option<Option<i64>> {
    let upper = text.trim().to_ascii_uppercase().replace('D', "E");
    let (negative, body) = match upper.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, upper.strip_prefix('+').unwrap_or(&upper)),
    };
    let (mantissa, exponent) = match body.split_once('E') {
        Some((mantissa, exponent)) => (mantissa, exponent.parse::<i32>().ok()?),
        None => (body, 0),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if whole.is_empty() && fraction.is_empty()
        || ![whole, fraction].iter().all(|part| part.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    // digits with the decimal point after `point` of them, scaled by 10^4
    let digits: Vec<u32> = whole.chars().chain(fraction.chars()).map(|c| c.to_digit(10).unwrap_or(0)).collect();
    let point = whole.len() as i32 + exponent + 4;
    let mut value: i128 = 0;
    for (at, digit) in digits.iter().enumerate() {
        // the digit's power of ten after scaling
        let place = point - at as i32 - 1;
        if place >= 0 {
            value = value.checked_add(i128::from(*digit) * 10i128.checked_pow(place as u32)?)?;
        } else if place == -1 && *digit >= 5 {
            value += 1;
        }
    }
    let value = if negative { -value } else { value };
    Some(i64::try_from(value).ok())
}

fn parse_real(value: &str) -> Result<f64, SemanticError> {
    value.parse::<f64>().map_err(|_| SemanticError { message: format!("invalid floating constant {value}") })
}

fn real(
    value: f64,
    type_id: u32,
) -> Number {
    let value = if type_id == SINGLE { (value as f32) as f64 } else { value };
    Number::Real(format!("{value:.17}"))
}

fn as_real(value: &Number) -> Result<f64, SemanticError> {
    match value {
        Number::Integer(value) => Ok(*value as f64),
        Number::Real(value) => parse_real(value),
    }
}

fn constant_binary(
    op: Binary,
    left_type: u32,
    left: Number,
    right_type: u32,
    right: Number,
) -> Result<(u32, Number), SemanticError> {
    let common = common_type(left_type, right_type, op)?;
    let comparison = matches!(
        op,
        Binary::Eq | Binary::NotEqual | Binary::Less | Binary::LessEqual | Binary::Greater | Binary::GreaterEqual
    );
    if matches!(common, SINGLE | DOUBLE) {
        let left = as_real(&left)?;
        let right = as_real(&right)?;
        let result = match op {
            Binary::Eq => return Ok((BOOLEAN, Number::Integer(if left == right { -1 } else { 0 }))),
            Binary::NotEqual => return Ok((BOOLEAN, Number::Integer(if left != right { -1 } else { 0 }))),
            Binary::Less => return Ok((BOOLEAN, Number::Integer(if left < right { -1 } else { 0 }))),
            Binary::LessEqual => return Ok((BOOLEAN, Number::Integer(if left <= right { -1 } else { 0 }))),
            Binary::Greater => return Ok((BOOLEAN, Number::Integer(if left > right { -1 } else { 0 }))),
            Binary::GreaterEqual => return Ok((BOOLEAN, Number::Integer(if left >= right { -1 } else { 0 }))),
            Binary::Add => left + right,
            Binary::Subtract => left - right,
            Binary::Multiply => left * right,
            Binary::Divide => left / right,
            Binary::Power => left.powf(right),
            _ => return Err(SemanticError { message: "integral operator has a floating constant".into() }),
        };
        if !result.is_finite() {
            return Err(SemanticError { message: "non-finite constant expression".into() });
        }
        return Ok((common, real(result, common)));
    }
    let Number::Integer(left) = left else { unreachable!() };
    let Number::Integer(right) = right else { unreachable!() };
    if comparison {
        let answer = match op {
            Binary::Eq => left == right,
            Binary::NotEqual => left != right,
            Binary::Less => left < right,
            Binary::LessEqual => left <= right,
            Binary::Greater => left > right,
            Binary::GreaterEqual => left >= right,
            _ => unreachable!(),
        };
        return Ok((BOOLEAN, Number::Integer(if answer { -1 } else { 0 })));
    }
    if matches!(op, Binary::Divide | Binary::Power) {
        let result = if op == Binary::Divide { left as f64 / right as f64 } else { (left as f64).powf(right as f64) };
        return Ok((common, real(result, common)));
    }
    if right == 0 && matches!(op, Binary::Modulo | Binary::IntegerDivide) {
        return Err(SemanticError { message: "division by zero in constant expression".into() });
    }
    let value = match op {
        Binary::Add => left.wrapping_add(right),
        Binary::Subtract => left.wrapping_sub(right),
        Binary::Multiply => left.wrapping_mul(right),
        Binary::Modulo => left.wrapping_rem(right),
        Binary::IntegerDivide => left.wrapping_div(right),
        Binary::And => left & right,
        Binary::Or => left | right,
        Binary::Xor => left ^ right,
        Binary::Imp => (!left) | right,
        Binary::Eqv => !(left ^ right),
        _ => unreachable!(),
    };
    Ok((common, Number::Integer(narrow(value, common))))
}

fn integral(type_id: u32) -> bool {
    matches!(
        type_id,
        BOOLEAN | BYTE | SIGNED_BYTE | INTEGER | UNSIGNED_INTEGER | LONG | UNSIGNED_LONG
    )
}

/// Only QuickrBASIC source can hold one; BYTE is also BC's PEEK/POKE cell.
fn sized_integer(type_id: u32) -> bool {
    matches!(type_id, BYTE | SIGNED_BYTE | UNSIGNED_INTEGER | UNSIGNED_LONG)
}

fn unsigned(type_id: u32) -> bool {
    matches!(type_id, BYTE | UNSIGNED_INTEGER | UNSIGNED_LONG)
}

fn integer_width(type_id: u32) -> usize {
    match type_id {
        BYTE | SIGNED_BYTE => 1,
        LONG | UNSIGNED_LONG => 4,
        _ => 2,
    }
}

fn integer_type(
    width: usize,
    signed: bool,
) -> u32 {
    match (width, signed) {
        (1, false) => BYTE,
        (1, true) => SIGNED_BYTE,
        (2, false) => UNSIGNED_INTEGER,
        (4, false) => UNSIGNED_LONG,
        (4, true) => LONG,
        _ => INTEGER,
    }
}

/// The Microsoft type that holds every value of `type_id`, for runtime
/// routines that only know INTEGER, LONG, SINGLE and DOUBLE.
fn microsoft_type(type_id: u32) -> u32 {
    match type_id {
        BYTE | SIGNED_BYTE | BOOLEAN => INTEGER,
        UNSIGNED_INTEGER => LONG,
        UNSIGNED_LONG => DOUBLE,
        other => other,
    }
}

/// C's usual arithmetic conversions over two integer types: both widen to
/// at least INTEGER, then to the wider width, unsigned if either is.
fn common_integer(
    left: u32,
    right: u32,
) -> u32 {
    let width = integer_width(left).max(integer_width(right)).max(2);
    let unsigned_at = |type_id| unsigned(type_id) && integer_width(type_id) == width;
    integer_type(width, !(unsigned_at(left) || unsigned_at(right)))
}

fn common_type(
    left: u32,
    right: u32,
    op: Binary,
) -> Result<u32, SemanticError> {
    if matches!(
        op,
        Binary::And | Binary::Or | Binary::Xor | Binary::Eqv | Binary::Imp | Binary::Modulo | Binary::IntegerDivide
    ) && (!integral(left) || !integral(right))
    {
        return Err(SemanticError { message: "integral operator has a floating operand".into() });
    }
    if matches!(op, Binary::Divide | Binary::Power) {
        return Ok(if left == DOUBLE || right == DOUBLE { DOUBLE } else { SINGLE });
    }
    Ok(if left == DOUBLE || right == DOUBLE {
        DOUBLE
    } else if left == SINGLE || right == SINGLE {
        SINGLE
    } else {
        common_integer(left, right)
    })
}

/// The operator and operand of an augmented assignment's rewritten value,
/// `$AUG<token>(operand)`.
fn augmented_op(value: &Expr) -> Option<(Binary, &Expr)> {
    let Expr::Apply { name, arguments, .. } = value else { return None };
    let token = name.strip_prefix(crate::front::quickr::AUGMENTED)?;
    let op = match token {
        "tkAdd" => Binary::Add,
        "tkMinus" => Binary::Subtract,
        "tkMult" => Binary::Multiply,
        "tkDiv" => Binary::Divide,
        "tkIdiv" => Binary::IntegerDivide,
        "tkPwr" => Binary::Power,
        "tkMOD" => Binary::Modulo,
        "tkAND" => Binary::And,
        "tkOR" => Binary::Or,
        "tkXOR" => Binary::Xor,
        _ => return None,
    };
    match arguments.as_slice() {
        [operand] => Some((op, operand)),
        _ => None,
    }
}

fn unsigned_name(op: Binary) -> &'static str {
    match op {
        Binary::Less => "below",
        Binary::LessEqual => "beloweq",
        Binary::Greater => "above",
        Binary::GreaterEqual => "aboveeq",
        Binary::Modulo => "urem",
        Binary::IntegerDivide => "udiv",
        other => binary_name(other),
    }
}

fn binary_name(op: Binary) -> &'static str {
    match op {
        Binary::Imp => "or",
        Binary::Eqv => "not",
        Binary::Xor => "xor",
        Binary::Or => "or",
        Binary::And => "and",
        Binary::Eq => "eq",
        Binary::NotEqual => "ne",
        Binary::Less => "lt",
        Binary::LessEqual => "le",
        Binary::Greater => "gt",
        Binary::GreaterEqual => "ge",
        Binary::Add => "add",
        Binary::Subtract => "sub",
        Binary::Modulo => "rem",
        Binary::IntegerDivide => "div",
        Binary::Multiply => "mul",
        Binary::Divide => "fdiv",
        Binary::Power => "call",
    }
}

fn dialect_name(dialect: Dialect) -> &'static str {
    match dialect {
        Dialect::QBasic11 => "qbasic11",
        Dialect::QuickBasic45 => "qb45",
        Dialect::Pds71 => "pds71",
        Dialect::VbDos => "vbdos",
        Dialect::Quickr => "quickr",
    }
}

fn string(
    out: &mut String,
    value: &str,
) {
    out.push('"');
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            one => out.push(one),
        }
    }
    out.push('"');
}

fn numbers(
    out: &mut String,
    values: &[u32],
) {
    for (index, value) in values.iter().enumerate() {
        if index != 0 {
            out.push(',');
        }
        write!(out, "{value}").unwrap();
    }
}

/// The region of memory a load or store reaches, where the frontend knows it:
/// a descriptor's field, or an element of an array (its subscripts are in
/// range, which an access promises).
fn region(
    instruction: &Instruction,
    function: &Function,
) -> Option<llrm_hir::facts::Region> {
    use llrm_hir::facts::Region;
    if !matches!(instruction.op, "load" | "store") {
        return None;
    }
    if matches!(instruction.tag, Some(Tag::DescriptorField { .. })) {
        return Some(Region::Descriptor);
    }
    // A literal segment is memory the program owns nothing in; a reference
    // parameter points at a variable (a near pointer into DS) or an element of
    // an array of the program, so a routine that writes such memory states the
    // two apart.
    if let [Operand::Indirect { base, .. }, ..] = instruction.operands.as_slice() {
        if function.unowned.contains(base) {
            return Some(Region::Absolute);
        }
        if !function.unowned.is_empty() && function.promises.iter().any(|&(value, _)| value == *base) {
            return Some(Region::Referent);
        }
    }
    instruction
        .operands
        .iter()
        .any(|operand| match operand {
            Operand::Indirect { base, inbounds: true, .. } => function.elements.contains(base),
            // A named array's element, which a parameter may be bound to.
            Operand::Element(..) => true,
            Operand::Projection { indices, .. } => !indices.is_empty(),
            _ => false,
        })
        .then_some(Region::Element)
}

fn operand_json(
    out: &mut String,
    operand: &Operand,
    function: &Function,
) {
    match operand {
        Operand::Value(value) => write!(out, "{{\"tag\":\"value\",\"value\":{value}}}").unwrap(),
        Operand::Constant(type_id, Number::Integer(value)) => {
            write!(out, "{{\"tag\":\"constant\",\"type\":{type_id},\"value\":{value}}}").unwrap()
        }
        Operand::Constant(type_id, Number::Real(value)) => {
            write!(out, "{{\"tag\":\"constant\",\"type\":{type_id},\"value\":{value}}}").unwrap()
        }
        Operand::Place(place) => write!(out, "{{\"place\":{place},\"tag\":\"place\"}}").unwrap(),
        Operand::Element(place, indices) => {
            write!(out, "{{\"indices\":[").unwrap();
            for (index, operand) in indices.iter().enumerate() {
                if index != 0 {
                    out.push(',');
                }
                operand_json(out, operand, function);
            }
            write!(out, "],\"place\":{place},\"tag\":\"array_element\"}}").unwrap();
        }
        Operand::Projection { place, indices, offset, type_id } => {
            out.push_str("{\"indices\":[");
            for (index, operand) in indices.iter().enumerate() {
                if index != 0 {
                    out.push(',');
                }
                operand_json(out, operand, function);
            }
            write!(out, "],\"offset\":{offset},\"place\":{place},\"tag\":\"projection\",\"type\":{type_id}}}").unwrap();
        }
        Operand::Indirect { base, offset, type_id, volatile, inbounds } => {
            if let Some(place) = function.allocations.get(base).filter(|_| *inbounds).or(function.absolute.get(base)) {
                write!(out, "{{\"allocation\":{place},").unwrap();
            } else {
                out.push('{');
            }
            write!(out, "\"base\":{base},\"offset\":{offset},").unwrap();
            if let Some(origin) = function.origins.get(base).filter(|_| *inbounds) {
                write!(out, "\"origin\":{origin},").unwrap();
            }
            write!(out, "\"volatile\":{volatile},\"tag\":\"indirect\",\"type\":{type_id}}}").unwrap();
        }
    }
}

fn type_json(
    out: &mut String,
    type_: &Type,
) {
    write!(out, "{{\"address\":\"{}\",\"bounds\":[", type_.address).unwrap();
    for (index, (lower, upper)) in type_.bounds.iter().enumerate() {
        if index != 0 {
            out.push(',');
        }
        write!(out, "[{lower},{upper}]").unwrap();
    }
    write!(out, "],\"element\":").unwrap();
    match type_.element {
        Some(element) => write!(out, "{element}").unwrap(),
        None => out.push_str("null"),
    }
    write!(out, ",\"evaluation\":\"{}\",\"id\":{},\"kind\":\"{}\",\"name\":", type_.evaluation, type_.id, type_.kind)
        .unwrap();
    string(out, &type_.name);
    write!(out, ",\"rank\":{},\"signed\":", type_.bounds.len()).unwrap();
    match type_.signed {
        Some(value) => out.push_str(if value { "true" } else { "false" }),
        None => out.push_str("null"),
    }
    write!(out, ",\"width\":{}}}", type_.width).unwrap();
}

/// "1 argument", "2 arguments".
fn plural(
    count: usize,
    noun: &str,
) -> String {
    if count == 1 { format!("1 {noun}") } else { format!("{count} {noun}s") }
}

/// Whether the blocks of a routine hold a cycle: a jump back to a block on the
/// path to it.
fn has_loop(function: &Function) -> bool {
    fn visit(
        function: &Function,
        id: u32,
        state: &mut BTreeMap<u32, bool>,
    ) -> bool {
        match state.get(&id) {
            Some(&on_path) => return on_path,
            None => state.insert(id, true),
        };
        let targets = function.blocks.iter().find(|block| block.id == id).and_then(|block| block.terminator.as_ref());
        let cyclic = targets.is_some_and(|one| one.targets.iter().any(|&next| visit(function, next, state)));
        state.insert(id, false);
        cyclic
    }
    function.blocks.first().is_some_and(|entry| visit(function, entry.id, &mut BTreeMap::new()))
}
