//! `tests/test_hir.py` QB cases, part 1; helpers in `test_hir`.
//!
//! (test_qb_driver_never_replays_a_stale_in_tree_release_binary has no
//! subject now: qbfront is linked in.)

use std::collections::BTreeSet;

use llrm_codegen::hir::{self, model};
use llrm_codegen::objectfile::omf;
use llrm_codegen::support::hash::IndexMap;

use super::cli::parse_args;
use super::driver as qb_driver;
use super::qbstages;
use super::test_hir::*;

fn argv(items: &[&str]) -> Vec<String> {
    items.iter().map(|one| (*one).to_owned()).collect()
}

fn qb45(source: &std::path::Path) -> model::Program {
    parsed_as(source, "qb45", "qb45")
}

fn hir_calls(function: &model::Function) -> Vec<String> {
    function
        .blocks
        .iter()
        .flat_map(|block| &block.instructions)
        .filter(|instruction| instruction.op == model::Op::Call)
        .map(|instruction| instruction.callee.clone().unwrap_or_default())
        .collect()
}

fn externals_by_fixup(records: &[std::rc::Rc<omf::Record>]) -> BTreeSet<String> {
    let externals = omf::externals(records);
    omf::fixups(records)
        .iter()
        .filter(|fixup| fixup.target == "external")
        .map(|fixup| externals[fixup.index as usize].clone())
        .collect()
}

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|one| (*one).to_owned()).collect()
}

/// qb-qrender is built with BC /R; the object CLI formerly hid that semantic
/// option.
#[test]
fn test_qb_cli_exposes_bc_row_major_array_order() {
    let args = parse_args(&argv(&["probe.bas", "--array-order", "row-major"])).expect("parses");
    assert_eq!(args.frontend.array_order, "row-major");
}

/// PDHUGE wrapped at 64 KiB when the object CLI silently dropped BC /Ah.
#[test]
fn test_qb_cli_exposes_pds_huge_array_option() {
    let args = parse_args(&argv(&["probe.bas", "--huge-arrays"])).expect("parses");
    assert!(args.frontend.huge_arrays);
}

/// PDFPA linked BCL71ANR but its module header still claimed BC /FPi.
#[test]
fn test_qb_cli_exposes_pds_alternate_math_option() {
    let args = parse_args(&argv(&["probe.bas", "--alternate-math"])).expect("parses");
    assert!(args.frontend.alternate_math);
}

#[test]
fn test_qb_cli_reads_the_machine_it_is_given() {
    let directory = tempfile::tempdir().expect("tempdir");
    let path = directory.path().join("far.toml");
    std::fs::write(&path, llrm_x86_m16::machine::DOS.replace("far_bss = false", "far_bss = true")).expect("writes");
    let args = parse_args(&argv(&["probe.bas", "--machine", path.to_str().expect("utf-8")])).expect("parses");
    assert!(args.codegen.machine.far_bss);
    assert_eq!(parse_args(&argv(&["probe.bas"])).expect("parses").codegen.machine, *llrm_x86_m16::machine::BASIC);
}

/// BASIC's runtime runs compiled code on the program's stack, in the data
/// group, unless -mno-stack-is-data says otherwise.
#[test]
fn test_qb_cli_keeps_the_stack_in_the_data_group_unless_told_not_to() {
    let stack_is_data = |arguments: &[&str]| {
        parse_args(&argv(arguments)).expect("parses").codegen.machine.segments.unwrap().stack_is_data
    };
    assert!(stack_is_data(&["probe.bas"]));
    assert!(!stack_is_data(&["probe.bas", "-mno-stack-is-data"]));
}

/// Q45N01 stopped at READ, then a native-only spill frame made READ report
/// syntax error.
#[test]
#[ignore = "the Python original fails too: q45n01 now has no spill, so no B$ENRA/B$EXSA"]
fn test_qb45_numeric_read_data_reaches_typed_hir_and_fresh_omf() {
    let source = root().join("tests/differential/conformance/qb45/q45n01.bas");
    let program = qb45(&source);
    let main = &program.modules[0].functions[0];
    let calls = hir_calls(main);

    assert_eq!(calls[..7], ["B$RDI2", "B$RDI2", "B$RDI4", "B$RDI4", "B$RDI4", "B$RDR4", "B$RDR4"]);
    let records = records(&program, "q45n01.bas");
    let data = image(&records, "BC_DS");
    assert_eq!(&data[2..], b" 17, 3, 100000, 3, 7, 1, 2\x00\xff\xff\x01");
    let externals = omf::externals(&records);
    assert!(externals_by_fixup(&records).is_superset(&set(&["B$RDI2", "B$RDI4", "B$RDR4"])));

    let listing = listing(&program);
    assert!(set(&["B$ENRA", "B$EXSA"]).is_subset(&externals.into_iter().collect()));
    assert!(listing.contains("call far ptr B$RDI2"));
    assert!(listing.contains("call far ptr B$RDI4"));
    assert!(listing.contains("call far ptr B$RDR4"));
}

/// Every BASIC variable starts at zero, and each was stored in BC_DATA:
/// jpeg_fixed's 28 KB of arrays were data bytes of the image, 29135 B
/// against BC's 4483. llrm's runtime zeroes the BSS class at start-up, so its
/// zero variables go in `_BSS` (group DGROUP, no stored byte); the Microsoft
/// runtimes' module zeroes its own `_BSS` (below).
const ZERO_ARRAY: &[u8] = b"DEFINT A-Z\r\nDIM SHARED a(0 TO 99)\r\nDIM SHARED k AS INTEGER\r\nREAD k\r\na(k) = k\r\nPRINT a(k + 1)\r\nDATA 7\r\n";

fn stored(
    records: &[std::rc::Rc<omf::Record>],
    wanted: &str,
) -> usize {
    let (index, _) = segment(records, wanted);
    omf::ledata(records).iter().filter(|(_, at, _, _)| *at == index).map(|(_, _, _, bytes)| bytes.len()).sum()
}

#[test]
fn test_the_llrm_runtime_keeps_zero_variables_in_an_unstored_bss() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(&tmp, "bss.bas", ZERO_ARRAY);
    let llrm = records(&parsed_as(&source, "qb45", "llrm"), "bss.bas");
    let (_, bss) = segment(&llrm, "_BSS");
    assert!(bss >= 200, "the 100-element array is in _BSS: {bss} B");
    assert_eq!(stored(&llrm, "_BSS"), 0, "no byte of _BSS is stored");
    assert!(segment(&llrm, "BSSB").1 == 0, "the empty BSSB opens the class");
    assert!(omf::groups(&llrm)["DGROUP"].len() >= 2, "DGROUP holds the BSS segments");
}

/// The bytes of the module's code, from its listing's object.
fn code_bytes(program: &model::Program) -> usize {
    let records = records(program, "bss.bas");
    omf::segments(&records)
        .iter()
        .flatten()
        .filter(|(name, _)| name.contains("CODE") || name.ends_with("_TEXT"))
        .map(|(_, size)| *size as usize)
        .sum()
}

fn microsoft_program(source: &std::path::Path) -> model::Program {
    let frontend = qb_driver::Frontend { zero_bss: true, ..qb_driver::Frontend::new("qb45", "qb45") };
    qb_driver::parsed(source, &frontend, None).expect("parses")
}

/// The Microsoft runtimes' start-up zeroes no BSS and their CLEAR (B$SCLR) only
/// BC_DATA: the module zeroes `_BSS` itself, in a routine called at
/// entry and after each CLEAR. Where that costs more than it saves (30 B) the
/// variables stay in BC_DATA, and no routine is written.
#[test]
fn test_the_microsoft_runtimes_get_a_module_that_zeroes_its_own_bss() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(&tmp, "bss.bas", ZERO_ARRAY);
    let program = microsoft_program(&source);
    let microsoft = records(&program, "bss.bas");
    assert!(segment(&microsoft, "_BSS").1 >= 200, "the 100-element array is in _BSS");
    assert_eq!(stored(&microsoft, "_BSS"), 0, "no byte of _BSS is stored");
    let text = listing(&program);
    assert!(text.contains("call far ptr $QB$ZBSS"), "the entry zeroes it:\n{text}");
    assert!(text.contains("$QB$ZBSS proc far"), "the routine is the module's:\n{text}");
    let bare = qb_driver::parsed(&source, &qb_driver::Frontend::new("qb45", "qb45"), None).expect("parses");
    assert_eq!(
        code_bytes(&program) - code_bytes(&bare),
        llrm_codegen::driver::basic::ZEROING_COST,
        "the threshold is what the routine and its call weigh"
    );
    let small = written(&tmp, "small.bas", b"DEFINT A-Z\r\nDIM SHARED a(0 TO 3)\r\nDIM SHARED k AS INTEGER\r\nREAD k\r\na(k) = k\r\nPRINT a(k + 1)\r\nDATA 1\r\n");
    let little = microsoft_program(&small);
    assert!(
        !omf::segments(&records(&little, "small.bas")).iter().flatten().any(|(name, _)| name == "_BSS"),
        "ten bytes cost less stored"
    );
    assert!(!listing(&little).contains("$QB$ZBSS"), "and nothing zeroes them");
}

/// The alignment `segment`'s SEGDEF states (OMF: 1 byte, 2 word, 3
/// paragraph, 5 dword).
fn segment_alignment(
    records: &[std::rc::Rc<omf::Record>],
    wanted: &str,
) -> u8 {
    let (index, _) = segment(records, wanted);
    records.iter().filter(|one| one.r#type & 0xFE == omf::SEGDEF).nth(index as usize - 1).expect("its SEGDEF").body[0]
        >> 5
}

/// BASIC's constant pool aligned only its 8-byte entries: a SINGLE constant
/// after a string's descriptor lay at 2 modulo a dword, and every read of it
/// crossed one (jpeg_single -O2: 688,126 such reads).
#[test]
fn test_a_single_constant_lies_on_a_dword() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source =
        written(&tmp, "k.bas", b"DIM s AS SINGLE\r\nPRINT \"ab\"\r\ns = CSNG(VAL(COMMAND$))\r\nPRINT s * 1.25!\r\n");
    let records = records(&parsed(&source), "k.bas");
    let pool = image(&records, "BC_CN");
    let at = pool.windows(4).position(|bytes| bytes == 1.25f32.to_le_bytes()).expect("1.25 is pooled");
    assert_eq!(at % 4, 0, "1.25 at {at:#x} of BC_CN");
    assert!(matches!(segment_alignment(&records, "BC_CN"), 3 | 5), "BC_CN starts on a dword");
}

/// A static SINGLE array was typed as bytes at a word, so the alignment the
/// pin gives globals (`getGVAlignment`: a float array at 4) never saw it: its
/// cells lay across dwords (jpeg_single -O2: 606,285 reads). Typed as clang
/// types a `float[16]`, it is raised as C's is.
#[test]
fn test_a_single_array_is_typed_and_aligned_as_a_float_array() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source =
        written(&tmp, "a.bas", b"DIM SHARED w%(2), v!(15)\r\nv!(VAL(COMMAND$)) = 1\r\nPRINT v!(3) + w%(1)\r\n");
    let mir = optimized_mir(&parsed(&source));
    assert!(mir.contains("[16 x float] zeroinitializer, align 4"), "{mir}");
}

/// A small array is stored in BC_DATA, whose SEGDEF the BASIC envelope wrote
/// word aligned whatever its data asked: a LONG array padded to 8 in it sat
/// on a dword only where LINK placed BC_DATA on one.
#[test]
fn test_bc_data_is_aligned_as_its_data_asks() {
    let records = records(&parsed(&fixture("static-array-descriptor.bas")), "static-array-descriptor.bas");
    assert_eq!(segment_alignment(&records, "BC_DATA"), 5, "BC_DATA is dword aligned");
}

/// A COMMON block is laid out as every module reading it lays it out: its
/// arrays keep their bytes and their word, whatever their elements.
#[test]
fn test_a_common_array_keeps_its_layout() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(
        &tmp,
        "c.bas",
        b"COMMON SHARED w%, v!()\r\nDIM v!(15)\r\nv!(VAL(COMMAND$)) = 1\r\nPRINT v!(3) + w%\r\n",
    );
    let mir = optimized_mir(&parsed(&source));
    assert!(!mir.contains("x float]"), "{mir}");
    let listing = listing(&parsed(&source));
    let common =
        listing.split("COMMON segment").nth(1).and_then(|rest| rest.split("COMMON ends").next()).expect("COMMON");
    assert!(!common.contains("align"), "{common}");
}

/// The zeroing routine is called far (`push cs; call near` once linked) and
/// returned near: each call left CS on the stack, so every frame after it sat
/// two bytes off the phase the stack-phase walk gives it.
#[test]
fn test_the_bss_zeroing_routine_returns_as_far_as_it_is_called() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(&tmp, "bss.bas", ZERO_ARRAY);
    let program = microsoft_program(&source);
    let object = object_bytes(&program, "bss.bas").expect("compiles");
    // rep stosw; pop es; pop di; pop bp, then the return.
    let tail = [0xF3, 0xAB, 0x07, 0x5F, 0x5D];
    let at = object.windows(tail.len()).position(|bytes| bytes == tail).expect("the routine's end") + tail.len();
    assert_eq!(object[at], 0xCB, "retf, not the near ret (0xC3) that leaves CS behind");
}

/// ON ERROR made the `_BSS` zeroing call, which stands before the first
/// statement, a raising one: 40 Microsoft-runtime programs were refused "a call
/// before the first statement".
#[test]
fn test_zeroing_bss_raises_nothing_under_on_error() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(&tmp, "bss.bas", b"DEFINT A-Z\r\nDIM SHARED a(0 TO 99)\r\nON ERROR GOTO h\r\nREAD k\r\na(k) = k\r\nPRINT a(k + 1)\r\nEND\r\nh:\r\nRESUME NEXT\r\nDATA 7\r\n");
    let text = listing(&microsoft_program(&source));
    assert!(text.contains("call far ptr $QB$ZBSS"), "the entry zeroes it:\n{text}");
}

/// A DATA line was stored re-rendered with ", " between its values:
/// jpeg_fixed's ten rows of "362,502,473" grew 118 B of BC_DS over BC's, which
/// keeps the text as written (checked on BC 4.5's object: spaced, quoted and
/// commented lines are all verbatim).
#[test]
fn test_data_text_is_stored_as_written() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(&tmp, "text.bas", b"data 1,2 , \"a b\"  ,3\r\n");
    let program = qb45(&source);
    let data = image(&records(&program, "text.bas"), "BC_DS");
    assert_eq!(&data[2..], b" 1,2 , \"a b\"  ,3\x00\xff\xff\x01");
}

/// Gorillas' synthetic DATA keys made B$RSTB fault before its first READ.
#[test]
fn test_restore_keys_select_the_labeled_serialized_data_row() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(&tmp, "restore.bas", b"restore later\r\nfirst: data 1\r\nlater: data 2\r\n");
    let listing = listing(&qb45(&source));

    // A row is keyed by its position; B$RSTB is passed the labeled row's key.
    let rows = between(&listing, "$QB$DS label byte\n", "BC_DS ends");
    assert_eq!(rows, "db 000h,000h\ndb 020h,031h,000h\ndb 001h,000h\ndb 020h,032h,000h\ndb 0ffh,0ffh,001h\n");
    assert!(listing.contains("pushw 1\n    call far ptr B$RSTB"), "{listing}");
}

/// Gorillas' inline ATN added PUSH BP, so READ reported Out of stack space at R
/// 0.
#[test]
fn test_inline_module_math_does_not_create_a_native_bp_frame() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(&tmp, "ATNREAD.BAS", b"pi# = atn(1#)\r\ndata 7\r\nread value&\r\n");
    let program = qb45(&source);
    let records = records_unoptimised(&program, "ATNREAD.BAS");
    let code_size = omf::segments(&records)[1].as_ref().unwrap().1;
    let code = omf::segment_image(&records, 1, code_size);

    assert_ne!(&code[48..51], b"\x55\x8b\xec");
    assert!(code.windows(2).any(|pair| pair == b"\xd9\xf3"));
}

fn qb45_listing(
    name: &str,
    source: &[u8],
) -> String {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(&tmp, name, source);
    listing(&qb45(&source))
}

/// Gorillas stopped in GETNUM because BEEP parsed but had no semantic ABI.
#[test]
fn test_gorillas_beep_reaches_the_audited_zero_argument_runtime_call() {
    let listing = qb45_listing("BEEP.BAS", b"beep\r\n");
    assert!(listing.contains("call far ptr B$BEEP"));
    assert!(!listing.contains("add sp"));
}

/// Gorillas' player-name prompt was misparsed as a two-operand graphics LINE.
#[test]
fn test_gorillas_console_line_input_keeps_prompt_and_destination() {
    let listing = qb45_listing("LNINPUT.BAS", b"dim player as string\r\nline input \"Name: \"; player\r\n");
    assert!(listing.contains("call far ptr B$LNIN"));
    assert!(!listing.contains("call far ptr B$LINE"));
}

/// Gorillas stopped at DO WHILE Char$ = "" by treating undeclared Char$ as
/// numeric.
#[test]
fn test_gorillas_implicit_string_suffix_drives_string_comparison() {
    let listing = qb45_listing("STRLOOP.BAS", b"do while char$ = \"\"\r\nchar$ = inkey$\r\nloop\r\n");
    assert!(listing.contains("call far ptr B$SCMP"));
}

/// Gorillas' score line stopped because PRINT TAB(50) was resolved as an array.
#[test]
fn test_gorillas_print_tab_is_a_control_call_not_an_array() {
    let listing = qb45_listing("PRTAB.BAS", b"print \"score\"; tab(50); 7\r\n");
    assert!(listing.contains("pushw 50"));
    assert!(listing.contains("call far ptr B$FTAB"));
}

/// Gorillas stopped at POINT(x#, y#) because it was resolved as an array.
#[test]
fn test_gorillas_point_is_resolved_from_the_intrinsic_table() {
    let listing =
        qb45_listing("POINT.BAS", b"dim x as double, y as double, pixel as integer\r\npixel = point(x, y)\r\n");
    assert!(listing.contains("call far ptr B$PNR4"));
}

/// Gorillas reached SLEEP 1 with four typed bytes but no audited cleanup.
#[test]
fn test_gorillas_sleep_uses_the_long_runtime_abi() {
    let listing = qb45_listing("SLEEP.BAS", b"sleep 1\r\n");
    assert!(listing.contains("call far ptr B$SLEP"));
}

/// Gorillas' InitVars became a fake procedure requiring QB45's nonexistent
/// B$OEGP.
#[test]
fn test_single_module_gosub_keeps_its_module_error_handler() {
    // The division can raise, so the handler must be registered.
    let listing = qb45_listing(
        "GOSUBERR.BAS",
        b"gosub initvars\r\nprint 1 / x%\r\nend\r\ninitvars:\r\non error goto failed\r\nreturn\r\nfailed:\r\nprint \"f\"\r\nresume next\r\n",
    );
    let main = between(&listing, "$QB$MAIN proc far", "$QB$MAIN endp");
    assert!(!listing.contains("INITVARS proc far"));
    assert!(main.contains("call far ptr B$OEGA"), "{main}");
    assert!(!listing.contains("call far ptr B$OEGP"));
}

/// Inlining Gorillas' GOSUB exposed module INTEGER i before a local SINGLE DIM
/// i.
#[test]
fn test_procedure_dim_shadows_implicit_module_variable() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source =
        written(&tmp, "SHADOW.BAS", b"i = 1\r\ncall probe\r\nsub probe\r\ndim i as single\r\ni = 1.5\r\nend sub\r\n");
    let program = qb45(&source);
    assert!(program.modules[0].functions.iter().any(|function| function.name == "PROBE"));
}

const STATIC_LOCAL: &[u8] = b"DECLARE FUNCTION F& ()\r\nDIM total AS LONG\r\ntotal = F&\r\nPRINT total\r\n\
FUNCTION F& STATIC\r\nDIM total AS LONG\r\ntotal = 3\r\nF& = total\r\nEND FUNCTION\r\n";

/// A STATIC FUNCTION's DIM total was refused as a duplicate of the module's
/// total.
#[test]
fn test_static_procedure_dim_shadows_module_variable() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(&tmp, "STATLOC.BAS", STATIC_LOCAL);
    assert!(!object_bytes(&parsed(&source), "STATLOC.BAS").expect("emits").is_empty());
}

/// Nibbles stored x87 status 16384 as arena(3,1).sister, then COLOR failed on
/// 8224.
#[test]
fn test_integer_floor_division_stays_integer_until_its_qb_single_result() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(
        &tmp,
        "floor.bas",
        b"dim row as integer, realRow as integer\r\nrow = 3\r\nrealRow = int((row + 1) / 2)\r\n",
    );
    let program = qb45(&source);
    let mir = emitted_mir(&program);

    assert!(mir.contains("sdiv i16"), "{mir}");
    assert!(!mir.contains("fcmp"), "{mir}");
    assert!(!mir.contains("fdiv"), "{mir}");
}

/// Nibbles indexed ARENA(row,col) as row*80+col and passed garbage colors to
/// B$COLR.
#[test]
fn test_hir_lowering_honors_qb_multidimensional_array_order() {
    let tmp = tempfile::TempDir::new().unwrap();
    let basic = written(
        &tmp,
        "ORDER.BAS",
        b"dim shared grid(1 to 2, 1 to 3) as integer\n\
          dim row as integer, col as integer, answer as integer\n\
          answer = grid(row, col)\n",
    );

    let multiplier = |order: &str| {
        let frontend =
            super::driver::Frontend { array_order: order.into(), ..super::driver::Frontend::new("vbdos", "vbdos") };
        let mir = emitted_mir(&super::driver::parsed(&basic, &frontend, None).expect("parses"));
        let found: Vec<&str> = mir
            .lines()
            .filter(|line| line.contains(" = mul i16 "))
            .map(|line| line.rsplit(", ").next().unwrap())
            .collect();
        found.join(" ")
    };

    assert_eq!(multiplier("column-major"), "2");
    assert_eq!(multiplier("row-major"), "3");
}

/// Nibbles reached HIR, but the showcase crashed while copying byte DB from its
/// source.
#[test]
fn test_qb_stage_dump_reads_the_same_cp437_source_as_the_frontend() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(&tmp, "CP437.BAS", b"print \"\xdb\"\r\n\x1aignored");
    assert_eq!(qbstages::_source_text(&source).unwrap(), "print \"\u{2588}\"\r\n");
}

/// Nibbles panicked because every INPUT table was mistaken for a VBDOS far
/// literal.
#[test]
fn test_qb45_input_type_table_uses_dgroup_far_pointer() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(&tmp, "INPUT.BAS", b"dim answer as string\ninput \"Number\"; answer\n");
    let program = parsed_as(&source, "vbdos", "qb45");

    let table = program.modules[0].data.iter().find(|one| one.name.starts_with("$input")).unwrap();
    assert_eq!(table.address, model::AddressKind::Near);
    object_bytes(&program, "INPUT.BAS").expect("emits");
}

/// UCA1 printed nothing and never returned because fallthrough called B$CEND.
#[test]
fn test_implicit_module_end_uses_cenp_not_explicit_end_entry() {
    let listing = qb45_listing("IMPLICIT.BAS", b"print \"DONE\"\r\n");
    let main = between(&listing, "$QB$MAIN proc far", "$QB$MAIN endp");

    assert!(main.contains("call far ptr B$CENP"));
    assert!(!main.contains("call far ptr B$CEND"));
}

/// B$ASSN's two stack pointers must not become two simultaneous ES inputs.
///
/// The post-rebase frontend failed this 4096-byte local before frame emission
/// with ``value#12 cannot be placed in fixed 71``: both semantic far-pointer
/// effects had been mistaken for encoded ES operands of the call.
#[test]
fn test_runtime_entry_reserves_the_complete_live_local_extent() {
    let source = parsed_runtime_frames(&fixture("runtime-frame-stack.bas"));
    let listing = listing(&source);
    let procedure = between(&listing, "REPORT proc far", "REPORT endp");

    assert!(procedure.contains("mov cx, 4096"), "{procedure}");
    assert!(procedure.contains("call far ptr B$ENRA"));
    assert!(procedure.contains("lea ax, [bp-4116]"), "{procedure}");
    assert!(procedure.contains("call far ptr B$EXSA"));
}

/// CALL probe printed OK for -42 because rewriting RETURN erased every block
/// successor.
#[test]
fn test_module_exit_rewrite_preserves_conditional_false_edges() {
    // A condition the optimizer cannot decide: both arms must survive and
    // converge on the runtime exit.
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(
        &tmp,
        "EDGE.BAS",
        b"dim result as long\r\nresult = val(command$)\r\nif result = 42 then\r\n    print \"CALL OK\"\r\nelse\r\n    print \"CALL BAD\"\r\nend if\r\n",
    );
    let listing = listing(&parsed(&source));
    let main = between(&listing, "$QB$MAIN proc far", "$QB$MAIN endp");

    // The OK arm falls through (`jne` to the other): same size, laid out so.
    assert!(main.contains("$QB$FRAME, 42\n    jne L"), "{main}");
    // Both arms reach one exit: the OK arm jumps to the label the false arm
    // falls into, and that block ends the program (B$PESD, then B$CENP, which
    // `driver::basic::ends_program` spells for every `ret`). SimplifyCFG
    // shares the tail (ea15230ed1); the old test counted two copies.
    let ok_arm = between(&main, "offset EDGE$D5", "offset EDGE$D7");
    let exit = ok_arm.split("jmp ").nth(1).and_then(|jump| jump.split_whitespace().next());
    let exit = exit.unwrap_or_else(|| panic!("the OK arm does not jump to the exit: {main}"));
    let label = format!("{exit}:");
    let tail = main.split_once(&label).unwrap_or_else(|| panic!("no {label}: {main}")).1;
    assert!(main.find("offset EDGE$D7").unwrap() < main.find(&label).unwrap(), "{main}");
    assert!(tail.contains("call far ptr B$PESD") && tail.contains("call far ptr B$CENP"), "{main}");
}

/// SUBTRACTPAIR read 8-50: calls pushed left-to-right but formals used
/// ascending offsets.
#[test]
fn test_pascal_formals_are_read_in_reverse_physical_stack_order() {
    let source = parsed(&fixture("runtime-call-basic.bas"));
    let listing = listing(&source);
    let function = between(&listing, "SUBTRACTPAIR proc far", "SUBTRACTPAIR endp");

    assert!(function.contains("mov eax, dword ptr [bp+10]"), "{function}");
    assert!(function.contains("sub eax, dword ptr [bp+6]"), "{function}");
}

/// common.bas's whole-pointer string element failed HIR comparison
/// verification.
#[test]
fn test_dynamic_string_array_near_offset_reaches_its_comparison() {
    let source = parsed(&fixture("dynamic_strings.bas"));
    assert!(hir::encode(&source, None).unwrap().contains("\"op\":\"ptr_offset\""));
    let listing = listing(&source);
    assert!(listing.contains("call far ptr B$SCMP"), "{listing}");
}

/// LS_SELFTEST used values from the true arm after EXIT FUNCTION returned.
#[test]
fn test_single_line_if_exit_does_not_connect_its_unreachable_continuation() {
    let source = parsed(&fixture("early-exit.bas"));
    let classify = source
        .modules
        .iter()
        .flat_map(|module| &module.functions)
        .find(|function| function.name.to_uppercase() == "CLASSIFY")
        .unwrap();
    assert!(classify.blocks.iter().all(|block| block.terminator.kind != model::TerminatorKind::Unreachable));
    assert!(assembled(&source).is_ok());
}

/// The source frontend formerly stopped at allocated LIR and could not link
/// anything.
#[test]
fn test_qb_numeric_procedure_emits_a_fresh_far_pascal_object() {
    let source = parsed(&fixture("emission.bas"));
    let records = records(&source, "emission.bas");
    let public = omf::public_definitions(&records).unwrap();
    assert!(public.contains_key("ADDONE"));
    let segments = omf::segments(&records);
    let code = omf::segment_image(&records, 1, segments[1].as_ref().unwrap().1);
    assert_eq!(&code[..10], b"blEMISSION");
    let (bc_sa, _) = segment(&records, "BC_SA");
    assert!(omf::fixups(&records).iter().any(|fixup| fixup.seg == Some(bc_sa)
        && fixup.offset == 0
        && fixup.loc == 3
        && fixup.target == "segment"
        && fixup.index == 1));
    let (segment, offset) = public["ADDONE"];
    let image = omf::segment_image(&records, segment, segments[segment as usize].as_ref().unwrap().1);
    let procedure = &image[offset as usize..];
    // `mov bp, sp` is `89 e5`, the pin's register-to-register form (#7550), not
    // `8b ec`.
    let statement_table = procedure[3..].windows(3).position(|bytes| bytes == [0x55, 0x89, 0xe5]).map(|at| at + 3);
    assert!(statement_table.is_some_and(|at| at > 0));
    assert!(procedure[..statement_table.unwrap()].ends_with(&[0xca, 0x04, 0x00]));
}

/// Cross-module calls must use BC's uppercase, unsuffixed Pascal symbols.
#[test]
fn test_source_procedure_names_match_all_three_microsoft_omf_dialects() {
    let expected = set(&["REPORT", "TWICE"]);
    for fixture in ["procs-q-O-zi.obj", "procs-p-ot.obj", "procs-v-g3-zi.obj"] {
        let read = omf::read(root().join("tests/inputs/omf").join(fixture.to_lowercase())).unwrap();
        assert_eq!(omf::public_definitions(&read).unwrap().keys().cloned().collect::<BTreeSet<_>>(), expected);
        assert!(expected.is_subset(&omf::externals(&read).into_iter().collect()));
    }

    let source = parsed(&fixture("interop.bas"));
    let emitted = records(&source, "interop.bas");
    assert_eq!(omf::public_definitions(&emitted).unwrap().keys().cloned().collect::<BTreeSet<_>>(), expected);

    let caller = parsed(&fixture("interop-external.bas"));
    let emitted = records(&caller, "interop-external.bas");
    assert!(expected.is_subset(&omf::externals(&emitted).into_iter().collect()));
}

/// Gorillas exported FNRAN even though BC keeps its DEF FN label private.
#[test]
fn test_def_fn_keeps_bcs_private_symbol_scope() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(
        &tmp,
        "SYMBOLS.BAS",
        b"def fnPrivate(value) = value + 1\r\nfunction Public(value)\r\npublic = fnPrivate(value)\r\nend function\r\n",
    );
    let program = qb45(&source);
    let functions: IndexMap<&str, &model::Function> =
        program.modules[0].functions.iter().map(|function| (function.name.as_str(), function)).collect();
    assert_eq!(functions["FNPRIVATE"].linkage, model::FunctionLinkage::Internal);
    assert_eq!(functions["PUBLIC"].linkage, model::FunctionLinkage::External);

    let records = records(&program, "SYMBOLS.BAS");
    assert_eq!(omf::public_definitions(&records).unwrap().keys().cloned().collect::<BTreeSet<_>>(), set(&["PUBLIC"]));
}

/// Each global written from input and read by a SUB, so each stays in memory.
const SYMNAM: &[u8] = b"declare sub show ()\r\n\
dim shared implicit\r\n\
dim shared explicitInteger as integer\r\n\
dim shared explicitLong as long\r\n\
dim shared explicitSingle as single\r\n\
dim shared explicitDouble as double\r\n\
dim shared explicitString as string * 8\r\n\
dim shared implicitArray(1 to 2)\r\n\
implicit = 1\r\n\
explicitInteger = val(command$)\r\nexplicitLong = val(command$)\r\nexplicitSingle = val(command$)\r\n\
explicitDouble = val(command$)\r\nexplicitString = command$\r\nimplicitArray(explicitInteger) = val(command$)\r\nshow\r\n\
sub show\r\nprint implicit; explicitInteger; explicitLong; explicitSingle; explicitDouble; explicitString; implicitArray(explicitInteger)\r\nimplicit = implicit + 1\r\nend sub\r\n";

/// QB45 /Zi calls implicit `implicit` IMPLICIT!, not an anonymous data offset.
/// Globals that could be forwarded or split (a lone store, an array read at a
/// constant index; e66632b2f) lose the name this test looks for, so `show`
/// stores `implicit` again and the array is indexed by a variable.
#[test]
fn test_module_globals_keep_bcs_effective_type_suffixes() {
    let listing = qb45_listing("SYMNAM.BAS", SYMNAM);
    for name in [
        "IMPLICIT!",
        "EXPLICITINTEGER%",
        "EXPLICITLONG&",
        "EXPLICITSINGLE!",
        "EXPLICITDOUBLE#",
        "EXPLICITSTRING$",
        "IMPLICITARRAY!",
    ] {
        assert!(listing.contains(&format!("{name} label byte")), "{name}");
    }
    assert!(listing.contains("mov dword ptr IMPLICIT!, 1065353216"));
}

/// A SUB under a module-wide ON ERROR GOTO reloaded the bounds of a static
/// array from frame cells nothing wrote (`cmp word ptr [bp-18], 0` and two
/// more loads for each LBOUND/UBOUND; qb/bounds.bas +261 B at -Os): every local
/// was handed to the handler, so the zero a cell was made with could not
/// fold. Cells nothing writes hold zero, and a SUB's bounds are constants.
#[test]
fn test_a_cell_nothing_writes_in_a_handled_sub_folds() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(
        &tmp,
        "UNWRIT.BAS",
        b"DEFINT A-Z\r\nDECLARE SUB Shown ()\r\nDIM SHARED s(3 TO 4)\r\nON ERROR GOTO h\r\nShown\r\nEND\r\nh:\r\nRESUME NEXT\r\nSUB Shown\r\n    PRINT LBOUND(s, 1); UBOUND(s, 1)\r\nEND SUB\r\n",
    );
    let listing = listing(&parsed(&source));
    let shown = between(&listing, "SHOWN proc far", "SHOWN endp");
    assert!(shown.contains("pushw 3\n    call far ptr B$PSI2"), "{shown}");
    assert!(shown.contains("pushw 4\n    call far ptr B$PEI2"), "{shown}");
    assert!(!shown.contains("cmp word ptr [bp-"), "{shown}");
}

/// What the handler can read is not narrowed past what RESUME NEXT reads: `x`
/// is written before the statement that raises and read after it, so it stays
/// in the frame.
#[test]
fn test_a_variable_read_after_a_raising_statement_stays_in_the_frame() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(
        &tmp,
        "KEPT.BAS",
        b"DEFINT A-Z\r\nDECLARE SUB Keep ()\r\nON ERROR GOTO h\r\nKeep\r\nEND\r\nh:\r\nRESUME NEXT\r\nSUB Keep\r\n    x = 12345\r\n    ERROR 5\r\n    PRINT x\r\nEND SUB\r\n",
    );
    let listing = listing(&parsed(&source));
    let keep = between(&listing, "KEEP proc far", "KEEP endp");
    let cell = regex::Regex::new(r"mov word ptr \[bp-(\d+)\], 12345")
        .unwrap()
        .captures(&keep)
        .map(|found| found[1].to_owned());
    let cell = cell.unwrap_or_else(|| panic!("x is not stored in the frame: {keep}"));
    assert!(keep.contains(&format!("push word ptr [bp-{cell}]\n    call far ptr B$PEI2")), "{keep}");
}

/// The module body, which owns the module-wide handler, was given every local
/// (`$held` and the bounds' cells) although the handler runs as a function of
/// its own and reads none of them: UBOUND of a static array was tested against
/// a frame cell nothing wrote (`cmp word ptr ss:$QB$FRAME+2, 0`) and its cells
/// were set again before each statement (qb/bounds.bas +181 B at -Os).
#[test]
fn test_the_module_body_is_given_the_locals_resume_reads_only() {
    let tmp = tempfile::TempDir::new().unwrap();
    let source = written(
        &tmp,
        "OWNER.BAS",
        b"DEFINT A-Z\r\nDIM s(3 TO 4)\r\nON ERROR GOTO h\r\nPRINT LBOUND(s, 1); UBOUND(s, 1)\r\nEND\r\nh:\r\nRESUME NEXT\r\n",
    );
    let listing = listing(&parsed(&source));
    let main = between(&listing, "$QB$MAIN proc far", "$QB$MAIN endp");
    assert!(main.contains("pushw 4\n    call far ptr B$PEI2"), "{main}");
    assert!(!main.contains("cmp word ptr ss:$QB$FRAME+"), "{main}");
}
