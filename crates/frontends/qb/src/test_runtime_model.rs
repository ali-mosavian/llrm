//! The HIR interpreter's model of the QB runtime, checked on QB programs.

use llrm_codegen::hir::execute;
use llrm_codegen::hir::model::Number;

use super::driver as qb_driver;
use super::test_hir::written;

fn program_on(
    source: &str,
    dialect: &str,
    runtime: &str,
) -> llrm_codegen::hir::model::Program {
    let directory = tempfile::tempdir().expect("creates a directory");
    let path = written(&directory, "model.bas", source.as_bytes());
    qb_driver::parsed(&path, &qb_driver::Frontend::new(dialect, runtime), None)
        .unwrap_or_else(|error| panic!("{error}"))
}

fn program(
    source: &str,
    dialect: &str,
) -> llrm_codegen::hir::model::Program {
    program_on(source, dialect, "vbdos")
}

/// What the module-level code prints, under `runtime`.
pub(super) fn printed_on(
    source: &str,
    dialect: &str,
    runtime: &str,
) -> String {
    let executed = execute::run(&program_on(source, dialect, runtime), "__main", &[]).expect("runs");
    assert_eq!(executed.panic, None, "{}", executed.output);
    executed.output
}

pub(super) fn printed(source: &str) -> String {
    printed_on(source, "vbdos", "vbdos")
}

/// What FUNCTION `f&` returns.
fn returned(source: &str) -> i128 {
    match execute::run(&program(source, "vbdos"), "F&", &[]).expect("runs").value {
        Some(Number::Int(value)) => value.into(),
        other => panic!("F& returned {other:?}"),
    }
}

#[test]
fn floating_literals_hold_their_value() {
    // Static places got fresh zeroed memory, so every float literal read 0.
    assert_eq!(returned("FUNCTION f&\nDIM l AS LONG\nl = 40000#\nf& = l \\ 2\nEND FUNCTION\n"), 20000);
}

#[test]
fn print_spaces_numbers_and_zones_commas() {
    assert_eq!(printed("PRINT 5; -3; 70000&\n"), " 5 -3  70000 \n");
    // Zones start at columns 1 and 15, so 2's digit is in column 16.
    assert_eq!(printed("PRINT 1, 2\n"), format!(" 1{}2 \n", " ".repeat(13)));
    assert_eq!(printed("PRINT \"a\";\nPRINT \"b\"\n"), "ab\n");
    assert_eq!(printed("PRINT\n"), "\n");
}

#[test]
fn string_functions_on_both_literal_layouts() {
    let source = "DIM a AS STRING, b AS STRING\n\
        a = \"hello\"\n\
        b = a + \" world\"\n\
        PRINT b; LEN(b)\n\
        PRINT LEFT$(b, 2); RIGHT$(b, 3); MID$(b, 2, 3); MID$(b, 9)\n\
        PRINT INSTR(b, \"o\"); INSTR(6, b, \"o\"); INSTR(b, \"z\")\n\
        PRINT UCASE$(a); LTRIM$(\"  x\"); RTRIM$(\"y  \"); \"|\"\n\
        PRINT STRING$(3, \"*\"); SPACE$(2); CHR$(65); ASC(\"B\")\n\
        PRINT STR$(42); STR$(-7); HEX$(255); OCT$(8)\n\
        IF a < b THEN PRINT \"less\"\n";
    let expected = "hello world 11 \nherldellrld\n 5  8  0 \nHELLOxy|\n***  A 66 \n 42-7FF10\nless\n";
    assert_eq!(printed_on(source, "vbdos", "vbdos"), expected);
    assert_eq!(printed_on(source, "qb45", "qb45"), expected);
}

#[test]
fn floats_print_as_measured() {
    assert_eq!(printed("DIM d AS DOUBLE\nd = 1 / 4\nPRINT d; STR$(d)\n"), " .25  .25\n");
    assert_eq!(printed("DIM x AS SINGLE\nx = 2.5\nPRINT x * 2\n"), " 5 \n");
}

#[test]
fn int_floors_beyond_long() {
    // INT went through a LONG: INT(4000000000#) printed -294967296.
    let source = "DIM a AS DOUBLE, b AS DOUBLE\na = 4000000000#: b = -4000000000.5#\nPRINT INT(a); INT(b); INT(2.5#); INT(-2.5#)\n";
    assert_eq!(printed(source), " 4000000000 -4000000001  2 -3 \n");
}

#[test]
fn fix_truncates_toward_zero() {
    // FIX(2.3) was 3 and FIX(-2.3) was -3: both corrections applied at once.
    let source = "DIM a AS DOUBLE, b AS DOUBLE, c AS DOUBLE, d AS DOUBLE, e AS DOUBLE\n\
        a = 2.3#: b = 2.7#: c = -2.3#: d = -2.7#: e = -4000000000.5#\n\
        PRINT FIX(a); FIX(b); FIX(c); FIX(d); FIX(e)\n";
    assert_eq!(printed(source), " 2  2 -2 -2 -4000000000 \n");
}

#[test]
fn convert_rounds_to_nearest_even() {
    // The executor truncated CONVERT, where the x87 rounds: CLNG(2.7) read 2.
    let source =
        "DIM a AS DOUBLE, b AS DOUBLE, c AS DOUBLE\na = 2.7#: b = 2.5#: c = 3.5#\nPRINT CLNG(a); CINT(b); CINT(c)\n";
    assert_eq!(printed(source), " 3  2  4 \n");
}

#[test]
fn a_bare_function_name_assigns_its_result() {
    // PDS 7.1's measured pdqcall.bas: `ordered = ...` inside FUNCTION ordered&
    // went to a new variable, so the function returned 0.
    let source = "DECLARE FUNCTION ordered& (x AS LONG)\nDECLARE FUNCTION greet$ ()\nPRINT ordered&(50); greet$\n\
        FUNCTION ordered& (x AS LONG)\nordered = x - 11\nEND FUNCTION\n\
        FUNCTION greet$\ngreet = \"hi\"\nEND FUNCTION\n";
    assert_eq!(printed(source), " 39 hi\n");
}

#[test]
fn a_dim_inside_a_loop_declares_its_type() {
    // The declaration pass skipped block bodies, so y stayed SINGLE: 2.6.
    let source = "FOR i% = 1 TO 1\nDIM y AS INTEGER\ny = 2.6\nPRINT y\nNEXT\n";
    assert_eq!(printed_on(source, "vbdos", "vbdos"), " 3 \n");
}

#[test]
fn bounds_of_a_static_array_run_in_the_model() {
    // The segment word of the descriptor's far pointer read as 0, so the
    // model took the "not allocated" path into an unmodelled B$LBND.
    let source = "DIM a(1 TO 3) AS INTEGER\nPRINT LBOUND(a); UBOUND(a)\n";
    assert_eq!(printed_on(source, "vbdos", "vbdos"), " 1  3 \n");
}

#[test]
fn len_of_a_concatenation_is_its_length() {
    // LEN took a string it could not name as a place for a variable to size.
    let source = "a$ = \"ab\"\nPRINT LEN(a$ + \"cde\")\n";
    assert_eq!(printed_on(source, "vbdos", "vbdos"), " 5 \n");
}

#[test]
fn dynamic_arrays_run_in_the_model() {
    // The model had no B$DDIM, B$RDIM or B$ERAS, nor the selector:offset
    // arithmetic their elements use: any dynamic array stopped the run.
    let source = "DIM a() AS INTEGER, b() AS LONG\nREDIM a(1 TO 3) AS INTEGER\na(3) = 7\n\
        PRINT a(3); LBOUND(a); UBOUND(a)\nERASE a\nREDIM a(5) AS INTEGER\nPRINT a(3)\n\
        REDIM b(1 TO 2, 3 TO 4) AS LONG\nb(2, 4) = 5: b(1, 3) = 9\nPRINT b(2, 4) + b(1, 3); UBOUND(b, 2)\n";
    assert_eq!(printed_on(source, "vbdos", "vbdos"), " 7  1  3 \n 0 \n 14  4 \n");
}

#[test]
fn mid_statement_runs_in_the_model() {
    // The model had no B$SMID: any MID$ statement stopped the run. The
    // expected text is VBDOS's own output for this program.
    let source = "a$ = \"hello\"\nMID$(a$, 2, 3) = \"XYZW\"\nPRINT a$\nMID$(a$, 5) = \"!!\"\nPRINT a$\n";
    assert_eq!(printed_on(source, "vbdos", "vbdos"), "hXYZo\nhXYZ!\n");
}

/// ON n GOTO|GOSUB was parsed to nothing: tests/run/qb/jumps.bas did not
/// compile. n picks the label; 0 or past the list falls through.
#[test]
fn on_goto_and_on_gosub_pick_the_nth_label() {
    let source = "DEFINT A-Z\nFOR k = 0 TO 3\nON k GOSUB a, b\nON k GOTO c, d\nPRINT \"fell\"; k\nGOTO nxt\nc: PRINT \"c\"\nGOTO nxt\nd: PRINT \"d\"\nnxt:\nNEXT\nEND\na: PRINT \"a\"\nRETURN\nb: PRINT \"b\"\nRETURN\n";
    assert_eq!(printed(source), "fell 0 \na\nc\nb\nd\nfell 3 \n");
}

/// A PRINT item before the ELSE of a one-line IF was refused:
/// tests/run/qb/flags.bas did not compile.
#[test]
fn a_print_item_before_else_prints_the_right_branch() {
    assert_eq!(
        printed("DEFINT A-Z\nr = 0\nIF r = 0 THEN PRINT r ELSE PRINT 7\nr = 1\nIF r = 0 THEN PRINT r ELSE PRINT 7\n"),
        " 0 \n 7 \n"
    );
}

/// ON n outside 0..255 is ERROR 5 raised by the ON itself
/// (tests/run/qb/onrange.bas pins that RESUME then retries the ON, as BC does):
/// the selector is the range check, so no statement of its own follows it.
#[test]
fn on_goto_out_of_range_raises_error_5() {
    let source = "DEFINT A-Z\nx = 300\nON x GOTO a, b\nPRINT \"fell\"\nEND\na: PRINT \"a\"\nb: PRINT \"b\"\n";
    let program = program(source, "vbdos");
    let executed = execute::run(&program, "__main", &[]).expect("runs");
    assert_ne!(executed.panic, None, "{}", executed.output);
    assert!(!executed.output.contains("fell"), "{}", executed.output);
}

/// The runtime routines the module-level code calls, in order.
fn called(source: &str) -> Vec<String> {
    let program = program(source, "qb45");
    program.modules[0]
        .functions
        .iter()
        .flat_map(|one| &one.blocks)
        .flat_map(|one| &one.instructions)
        .filter_map(|one| one.callee.clone())
        .collect()
}

/// LPRINT and WRITE were refused: BC 4.5 calls B$LPRT before the items of an
/// LPRINT, and B$WRIT (after B$CHOU's channel) before a WRITE's; a bare WRITE
/// is B$PESD alone, and WRITE's commas are `S` terminators.
#[test]
fn lprint_and_write_call_their_preambles_as_bc_does() {
    assert_eq!(called("LPRINT \"a\"; 5\nLPRINT\n"), ["B$LPRT", "B$PSSD", "B$PEI2", "B$LPRT", "B$PESD"]);
    assert_eq!(
        called("DEFINT A-Z\nWRITE \"x\", 3\nWRITE\nWRITE #1, 2\n"),
        ["B$WRIT", "B$PSSD", "B$PEI2", "B$PESD", "B$CHOU", "B$WRIT", "B$PEI2"]
    );
}

/// PSET and PRESET without a colour called B$PSTC with -1 and 0, a colour made
/// up in the compiler: BCOM45 drew the PSET white whatever COLOR said. BC 4.5
/// calls B$PSET and B$PRST, which take the foreground and the background the
/// runtime keeps.
#[test]
fn pset_and_preset_without_a_colour_call_the_runtime_for_it() {
    let names = called("SCREEN 9\nPSET (1, 2)\nPRESET (3, 4)\nPSET (5, 6), 7\nPRESET (8, 9), 1\n");
    let drawing: Vec<_> =
        names.iter().filter(|name| name.contains("PSTC") || name.contains("PSET") || name.contains("PRST")).collect();
    assert_eq!(drawing, ["B$PSET", "B$PRST", "B$PSTC", "B$PSTC"]);
}

/// On the flat target a string argument was cut to the low 4 bits of its
/// pointer (a 4-byte descriptor pointer was taken for a far one):
/// `Twice$("ab")` printed nothing. Where there is one space, no pointer is
/// split.
#[test]
fn flat_target_string_pointers_are_not_split() {
    let source = "DECLARE FUNCTION T$ (s$)\nPRINT T$(\"ab\")\nFUNCTION T$ (s$)\nT$ = s$ + s$\nEND FUNCTION\n";
    let directory = tempfile::tempdir().expect("creates a directory");
    let path = written(&directory, "flat.bas", source.as_bytes());
    let mut frontend = qb_driver::Frontend::new("qb45", "llrm");
    (frontend.near_bytes, frontend.far_bytes) = (4, 4);
    let program = qb_driver::parsed(&path, &frontend, None).unwrap_or_else(|error| panic!("{error}"));
    let split = program
        .modules
        .iter()
        .flat_map(|module| &module.functions)
        .flat_map(|function| &function.blocks)
        .flat_map(|block| &block.instructions)
        .filter(|one| one.op == llrm_codegen::hir::model::Op::PointerOffset)
        .count();
    assert_eq!(split, 0);
}

/// A bare PRINT passed the descriptor address 0. On the flat target that is the
/// interrupt table: a PRINT after a loop ending in `;` wrote its garbage length
/// and the program died. The argument is a real descriptor.
#[test]
fn flat_target_bare_print_passes_a_real_descriptor() {
    let directory = tempfile::tempdir().expect("creates a directory");
    let path = written(&directory, "flat.bas", b"PRINT\n");
    let mut frontend = qb_driver::Frontend::new("qb45", "llrm");
    (frontend.near_bytes, frontend.far_bytes) = (4, 4);
    let program = qb_driver::parsed(&path, &frontend, None).unwrap_or_else(|error| panic!("{error}"));
    let call = program
        .modules
        .iter()
        .flat_map(|module| &module.functions)
        .flat_map(|function| &function.blocks)
        .flat_map(|block| &block.instructions)
        .find(|one| one.callee.as_deref() == Some("B$PESD"))
        .expect("a B$PESD call");
    assert!(!matches!(call.operands[0], llrm_codegen::hir::model::Operand::Constant { .. }), "{:?}", call.operands);
}

/// VARSEG and VARPTR split an address into a paragraph and a nibble: on a flat
/// target above 1 MB that reached the wrong memory. Where there is one space
/// VARPTR is the whole address, as wide as a pointer, and VARSEG is 0.
#[test]
fn flat_target_varptr_is_a_whole_address() {
    // DEF SEG takes a constant segment here: VARSEG is 0 where there is one
    // space
    let source = "x% = 1\nDEF SEG = 0\nPRINT PEEK(VARPTR(x%))\n";
    let directory = tempfile::tempdir().expect("creates a directory");
    let path = written(&directory, "flat.bas", source.as_bytes());
    let mut frontend = qb_driver::Frontend::new("qb45", "llrm");
    (frontend.near_bytes, frontend.far_bytes) = (4, 4);
    let program = qb_driver::parsed(&path, &frontend, None).unwrap_or_else(|error| panic!("{error}"));
    let module = &program.modules[0];
    let function = module.functions.iter().find(|one| one.name == "__main").expect("the main code");
    let offset = function
        .blocks
        .iter()
        .flat_map(|block| &block.instructions)
        .find(|one| one.op == llrm_codegen::hir::model::Op::PointerOffset)
        .expect("a VARPTR");
    let value = function.values.iter().find(|one| one.id == offset.results[0]).expect("its value");
    let width = module.types.iter().find(|one| one.id == value.r#type).expect("its type").width;
    assert_eq!(width, 4, "VARPTR is not a whole address");
}

/// What the runtime promises and who enters the module stood in the program
/// beside the module, so a module saved as text and compiled again optimized
/// without them: Y& was loaded again after DEF SEG.
#[test]
fn a_saved_module_optimizes_as_the_one_it_was_saved_from() {
    let source = "DEFINT A-Z
DIM SHARED x AS INTEGER, y AS LONG
DEF SEG = VARSEG(x)
FOR i = 0 TO 5
  POKE VARPTR(x), (i * 37) AND 255
  y = y + x
NEXT i
DEF SEG
PRINT x; y
";
    let options = llrm_driver::m16_options_old(llrm_x86_m16::machine::BASIC.clone());
    let (mut built, _) = llrm_codegen::driver::emitted(&program(source, "qb45"), &options).expect("emits");
    let saved = llrm_mir::parse::module(&llrm_mir::print::module(&built.modules[0])).expect("reads back");
    let mut again = llrm_mir::program::Program::new(vec![saved], built.target.clone()).expect("a program");
    assert_eq!(again.exports(), built.exports());
    for one in [&mut built, &mut again] {
        llrm_codegen::driver::optimized(one, &options).expect("optimizes");
    }
    assert_eq!(llrm_mir::print::module(&again.modules[0]), llrm_mir::print::module(&built.modules[0]));
}
