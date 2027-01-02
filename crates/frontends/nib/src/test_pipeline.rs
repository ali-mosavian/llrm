//! Backend regressions that need Nib source to reach their shape.

fn _procedure(
    listing: &str,
    name: &str,
) -> String {
    listing[listing.find(&format!("{name} proc")).unwrap()..listing.find(&format!("{name} endp")).unwrap()].to_owned()
}

/// `name`'s listing in `fixture` compiled with `entry` as its entry, so the
/// whole program does not fold into it.
fn _nib(
    fixture: &str,
    entry: &str,
    name: &str,
) -> String {
    use crate::test_nib_frontend as nib;

    let program = nib::parsed(&nib::fixture(&format!("{fixture}.nib")));
    _procedure(&nib::listing(&program, entry, &crate::test_nib_frontend::O2()), name)
}

#[test]
fn test_a_dword_read_only_as_offset_and_selector_is_one_far_load() {
    // Nib's sum split each far pointer through the stack. Now its slice arrives
    // as the data pointer itself (the length folded into the loop), so no far
    // pointer is read from memory at all.
    let function = _nib("sum", "sum", "_sum");
    assert_eq!(function.matches("les ").count(), 0);
    assert!(!function.contains("pop es"));
}

fn _stack_of(fixture: &str) -> Result<(String, Vec<u8>), String> {
    use crate::test_nib_frontend as nib;

    let program = nib::parsed(&nib::fixture(&format!("{fixture}.nib")));
    let options = nib::O2();
    let module = crate::compile::assembled(&program, "main", &options, &crate::real_mode().os)?;
    let object = crate::compile::object(
        &module,
        &nib::fixture(&format!("{fixture}.nib")),
        llrm_codegen::backend::objbuild::CodeLayout::OneSegment,
        llrm_target::object::Format::Omf,
        llrm_target::Target::objects(&llrm_x86_m16::M16),
    )?;
    Ok((llrm_codegen::backend::masm::text(&module).expect("prints"), object))
}

/// #356: an 8 KB local ran past the 4 KB stack `start.asm` links, and the
/// program jumped to garbage. The object adds what the deepest chain needs.
#[test]
fn test_a_frame_larger_than_the_start_stack_adds_a_stack_segment() {
    let (listing, object) = _stack_of("bigframe").unwrap();
    // `print` takes its integer in AX: the chain is a word shorter than with
    // the stack convention. The listing saves `di` alone: both fills are `rep
    // stos`, one word of saves, 4616; and 4 more where the array's slot is
    // laid on a dword (stackphase.rs).
    assert!(listing.contains(".stack 4620"), "{listing}");
    assert!(object.windows(5).any(|one| one == b"STACK"));
}

/// The stack `start.asm` links already holds a small program's chain.
#[test]
fn test_a_small_program_adds_no_stack() {
    let (listing, object) = _stack_of("sum").unwrap();
    assert!(!listing.contains(".stack"));
    assert!(!object.windows(5).any(|one| one == b"STACK"));
}

/// #356: a frame no stack segment can hold is an error, not a silent crash.
///
/// The fixture hands the array to a `@noipa` callee. Read in `main`, its
/// 63998-byte offset overflowed the signed 16-bit index, the load folded to
/// poison and the array went, as with the pin's clang for msp430; the frame
/// was gone (the LLVM order, #2369, and again at 2e8a59eb0).
#[test]
fn test_a_frame_no_stack_segment_holds_is_refused() {
    let error = _stack_of("hugeframe").unwrap_err();
    assert!(error.contains("bytes of stack"), "{error}");
}

/// `stack_base` is the stack `start.asm` links (STACK_BYTES, which the
/// assembler is told): a different one would size the object's wrongly.
#[test]
fn test_the_stack_base_is_the_one_start_links() {
    let start =
        std::fs::read_to_string(crate::test_nib_frontend::root().join("runtime/shared/dos/m16/start.asm")).unwrap();
    let os = crate::real_mode().os;
    assert!(
        start.contains(".stack STACK_BYTES")
            && os.defines.contains(&("STACK_BYTES".to_owned(), os.stack_base.to_string()))
    );
}

/// The link compiles a saved module in place of the source. What stood beside
/// it was lost: the segment of `table`, the symbols of the functions, the
/// registers a call keeps and the runtime's stack check.
#[test]
fn a_saved_module_compiles_to_the_object_its_source_does() {
    use crate::compile::{assembled, finished, object, public};
    use crate::test_nib_frontend as nib;

    let source = "huge var table: i32[30000] = [0] * 30000\nvar near: i16[4] = [1, 2, 3, 4]\n\n\
        @noipa\nfn down(n: i16) -> i16:\n    if n == 0:\n        return near[1]\n    return n - down(n - 1)\n\n\
        @export(\"cdecl16\")\nfn fill(n: i16) -> i16:\n    for i in 0..30000:\n        table[i] = i32(i) + 5\n    \
        return down(n) + i16(table[n])\n\nfn main() -> i16:\n    print(fill(3))\n    return 0\n";
    let directory = tempfile::tempdir().unwrap();
    let path = nib::written(&directory, "saved.nib", source);
    let mut program = nib::parsed(&path);
    program.stack_check = Some(crate::real_mode().os.stack);
    let os = crate::real_mode().os;
    for options in [nib::level("Os"), nib::O2()] {
        let named = public(&program, Some("main")).unwrap();
        let (emitted, _) = llrm_codegen::driver::emitted(&named, &options).unwrap();
        let saved = llrm_mir::parse::module(&llrm_mir::print::module(&emitted.modules[0])).expect("reads back");
        let resumed = llrm_codegen::driver::resumed(vec![saved], &options).unwrap();
        let bytes = |module| {
            let layout = llrm_codegen::backend::objbuild::CodeLayout::OneSegment;
            let objects = llrm_target::Target::objects(&llrm_x86_m16::M16);
            object(&module, &path, layout, llrm_target::object::Format::Omf, objects).unwrap()
        };
        let direct = assembled(&program, "main", &options, &os).unwrap();
        let text = llrm_codegen::backend::masm::text(&direct).unwrap();
        for name in ["saved_table_HUGE", "$var_table", "_down", "fill", os.stack.handler.as_str()] {
            assert!(text.contains(name), "premise: the listing names {name}\n{text}");
        }
        let through = finished(resumed, &named.modules[0].name, &options, &os).unwrap();
        assert_eq!(llrm_codegen::backend::masm::text(&through).unwrap(), text);
        let (direct, through) = (bytes(direct), bytes(through));
        assert!(direct == through, "{} and {} bytes", direct.len(), through.len());
    }
}

/// `-fno-inline=` names a function as the source does; the module names it
/// `_half`, as the object does.
#[test]
fn a_function_kept_from_inlining_is_named_as_its_source_names_it() {
    use crate::test_nib_frontend as nib;

    let source = "fn half(n: i16) -> i16:\n    return n // 2\n\n@export(\"cdecl16\")\nfn twice(n: i16) -> i16:\n    \
        return half(n) + 1\n\nfn main() -> i16:\n    return twice(3)\n";
    let directory = tempfile::tempdir().unwrap();
    let program = nib::parsed(&nib::written(&directory, "kept.nib", source));
    let inlined = nib::O2();
    let mut kept = nib::O2();
    kept.no_inline = vec!["half".to_owned()];
    assert!(!nib::listing(&program, "main", &inlined).contains("_half proc"), "premise: -O2 inlines it");
    assert!(nib::listing(&program, "main", &kept).contains("_half proc"));
    kept.no_inline = vec!["third".to_owned()];
    assert!(crate::compile::assembled(&program, "main", &kept, &crate::real_mode().os).is_err());
}

/// The listing's innermost loops, each as the lines from the label a later
/// jump goes back to through that jump, any with no call in them.
fn _innermost_loops(function: &str) -> Vec<Vec<&str>> {
    let lines: Vec<&str> = function.lines().collect();
    let mut found = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        let Some(target) = line.split_whitespace().last().filter(|_| line.trim_start().starts_with('j')) else {
            continue;
        };
        let Some(head) = lines[..at].iter().position(|one| one.trim_end() == format!("{target}:")) else { continue };
        if lines[head..=at].iter().all(|one| !one.contains("call")) {
            found.push(lines[head..=at].to_vec());
        }
    }
    found
}

/// The branches in `body` that go to the code of a bounds check's failure
/// (`N$EBND`), whatever form the test takes: a compare and `jae`, a flag held
/// in a byte and tested, `je`. The mnemonics are no part of it: the first form
/// of this test counted `jae`/`jb` and read 0 for a loop that tested a byte it
/// had set before the loop on every trip.
fn _trap_branches(
    function: &str,
    body: &[&str],
) -> usize {
    let lines: Vec<&str> = function.lines().collect();
    let traps = |label: &str| {
        let Some(at) = lines.iter().position(|one| one.trim_end() == format!("{label}:")) else { return false };
        lines[at + 1..].iter().take_while(|one| !one.trim_end().ends_with(':')).any(|one| one.contains("EBND"))
    };
    body.iter()
        .filter(|one| one.trim_start().starts_with('j') && !one.trim_start().starts_with("jmp"))
        .filter(|one| one.split_whitespace().last().is_some_and(traps))
        .count()
}

/// Nib's `a[hi]` check ahead of `for j in lo..hi` bounds every index in it:
/// quicksort's partition tested `j` and `i` against the length on every
/// trip (3 compare-and-branch pairs against C's none, #453; two now, as LLVM),
/// 245,433 executed instructions against C's 163,105 (#453).
///
/// The loop kept one without the header copy: `lo < len`, invariant, is in the
/// second block of the loop and trivial unswitch handles only a header's
/// branch. The header copy, on by default, settles the branch threaded and
/// takes it out (#1194).
#[test]
fn test_a_partition_loop_keeps_only_the_bounds_check_llvm_keeps() {
    let function = _nib("partition", "partition", "_partition");
    let loops = _innermost_loops(&function);
    assert!(!loops.is_empty(), "premise: the loop is found\n{function}");
    // Two checks stay, as with the pin's clang -O2 on the same program with
    // the checks written as C and the length read once: `a[i]` needs
    // `i <= j`, which no LVI range proves, and `a[j]`. It was one until
    // LoopRotate went on by default (97f04c06e): unrotated, `a[j]`'s check
    // was the loop's exit test. Rotated, each backward jump finds a span of
    // the one loop: the longest is all of it.
    let body = loops.iter().max_by_key(|one| one.len()).expect("the loop");
    assert_eq!(_trap_branches(&function, body), 2, "{body:#?}\n{function}");
}

/// `-fsanitize=stack` compares with the word and calls the routine
/// `runtime/stack.toml` names, and both exist in the runtime: a description
/// naming a symbol start-up never fills would compare with zero.
#[test]
fn test_the_stack_check_names_what_the_nib_runtime_defines() {
    use crate::test_nib_frontend as nib;

    let check = crate::real_mode().os.stack.clone();
    let runtime = |name: &str| {
        let directory = if name.ends_with(".asm") {
            format!("{}/../../../runtime/shared/dos/m16", env!("CARGO_MANIFEST_DIR"))
        } else {
            format!("{}/src/runtime", env!("CARGO_MANIFEST_DIR"))
        };
        // The assembly is laid out in columns: its words are what is compared.
        let text = std::fs::read_to_string(format!("{directory}/{name}")).unwrap();
        text.lines().map(|line| line.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n")
    };
    assert!(
        runtime("os.asm").contains(&format!("public {}", check.limit))
            && runtime("start.asm").contains(&format!("mov {}, ax", check.limit))
    );
    assert!(runtime("errors.nib").contains(&format!("@export(name=\"{}\")", check.handler)));
    // The limit sits the reserve `stack_to_add` leaves above the stack's
    // bottom.
    assert!(runtime("start.asm").contains(&"add ax, STACK_RESERVE".to_owned()));
    let mut program = nib::parsed(&nib::fixture("sum.nib"));
    program.stack_check =
        Some(llrm_codegen::hir::model::StackCheck { limit: "FOO".into(), handler: "BAR".into(), ..check });
    let sum = _procedure(&nib::listing(&program, "sum", &nib::O2()), "_sum");
    assert!(
        sum.contains("cmp sp, word ptr FOO") && sum.contains("call far ptr BAR") && !sum.contains("LL$STACK_LOW"),
        "{sum}"
    );
    let plain = _procedure(&nib::listing(&nib::parsed(&nib::fixture("sum.nib")), "sum", &nib::O2()), "_sum");
    assert!(!plain.contains("cmp sp"), "{plain}");
}

/// examples/loader.nib at -Os: a loop whose entry loaded what it reads was
/// admitted on a tie in the bytes the spiller counts (its trips were fewer),
/// and the object grew by 15 bytes (2517 to 2532). The encoded code decides a
/// tie.
#[test]
fn test_a_loop_admitted_on_a_tie_in_counted_bytes_does_not_grow_the_object() {
    use crate::test_nib_frontend as nib;

    let source = nib::root().join("examples/loader.nib");
    let program = nib::parsed(&source);
    let options = nib::level("Os");
    let module = crate::compile::assembled(&program, "main", &options, &crate::real_mode().os).expect("assembles");
    let object = crate::compile::object(
        &module,
        &source,
        llrm_codegen::backend::objbuild::CodeLayout::OneSegment,
        llrm_target::object::Format::Omf,
        llrm_target::Target::objects(&llrm_x86_m16::M16),
    )
    .expect("an object")
    .len();
    // 2523 bytes before the loop was admitted on the tie (2517 while -Os opened
    // frames with `enter`); 2538 with it.
    assert!(object <= 2523, "{object} bytes");
}

/// A flat target's program naming `cdecl16` compiled as if it were real mode's:
/// the frame it described had 2-byte slots. A target's conventions are its own,
/// so each is refused on the other.
#[test]
fn test_a_convention_the_target_does_not_define_is_refused() {
    let directory = tempfile::tempdir().expect("a directory");
    let write = |name: &str, convention: &str| {
        let path = directory.path().join(name);
        std::fs::write(&path, format!("@extern(\"{convention}\", name=\"f\")\nfn f(a: i16) -> i16\n\nfn main() -> i16:\n    unsafe:\n        return f(1)\n")).expect("written");
        path
    };
    let flat = crate::Frontend { conventions: vec!["cdecl32".into()], ..crate::real_mode() };
    let refused = |frontend: &crate::Frontend, path: std::path::PathBuf| {
        crate::driver::parsed(&path, frontend, None).expect_err("refused").0
    };
    assert!(refused(&flat, write("a.nib", "cdecl16")).contains("defines no \"cdecl16\" calling convention"));
    assert!(
        refused(&crate::real_mode(), write("b.nib", "cdecl32")).contains("defines no \"cdecl32\" calling convention")
    );
    crate::driver::parsed(&write("c.nib", "cdecl32"), &flat, None).unwrap_or_else(|error| panic!("{}", error.0));
}

/// Inline assembly on a flat target was assembled as 16-bit code and emitted
/// without a word: its `mov ax, 0` became bytes a 32-bit decoder reads as `mov
/// eax, imm32`, and a program hung. The block is assembled in the target's mode
/// now (its bits, segments and address width are the description's): the
/// same `mov ax, 0` takes the 66h prefix, and a segment register is refused
/// where the target has none.
#[test]
fn test_inline_assembly_is_assembled_in_the_targets_mode() {
    let directory = tempfile::tempdir().expect("a directory");
    let path = directory.path().join("a.nib");
    let program = |line: &str| {
        format!(
            "fn main() -> i16:\n    unsafe:\n        asm(clobbers=[ax, es, flags]):\n            {line}\n    return 0\n"
        )
    };
    let flat_text = include_str!("../../../target/llrm-x86-m32/src/machines/datalayout.toml");
    let flat = crate::Frontend {
        layout: llrm_target::layout::Layout::parse(flat_text).expect("parses"),
        slot: 4,
        bits: 32,
        ..crate::real_mode()
    };
    let compiled = |source: &str, frontend: &crate::Frontend| {
        std::fs::write(&path, source).expect("written");
        crate::driver::parsed(&path, frontend, None).map(|_| ()).map_err(|error| error.0)
    };
    assert!(compiled(&program("mov ax, 0"), &flat).is_ok());
    assert!(
        compiled(&program("mov es, ax"), &flat)
            .expect_err("refused")
            .contains("this target has no segments: es is not available")
    );
    assert!(compiled(&program("mov es, ax"), &crate::real_mode()).is_ok(), "real mode has segments");
}

/// `.near()` of a far pointer was `unsafe` on every target, though where far is
/// near the offset is the whole pointer: a flat program needed an `unsafe:`
/// block for a copy.
#[test]
fn test_near_of_a_far_pointer_is_a_plain_copy_where_far_is_near() {
    let directory = tempfile::tempdir().expect("a directory");
    let path = directory.path().join("n.nib");
    std::fs::write(&path, "var cell: i16 = 7\n\nfn main() -> i16:\n    unsafe:\n        let wide: *far i16 = &cell\n        let narrow: *near i16 = wide.near()\n        return *narrow\n").expect("written");
    let flat_text = include_str!("../../../target/llrm-x86-m32/src/machines/datalayout.toml");
    let flat = crate::Frontend {
        layout: llrm_target::layout::Layout::parse(flat_text).expect("parses"),
        slot: 4,
        ..crate::real_mode()
    };
    crate::driver::parsed(&path, &flat, None).unwrap_or_else(|error| panic!("{}", error.0));
    std::fs::write(
        &path,
        "fn narrow(wide: *far i16) -> *near i16:\n    return wide.near()\n\nfn main() -> i16:\n    return 0\n",
    )
    .expect("written");
    let on_flat = crate::driver::parsed(&path, &flat, None);
    assert!(on_flat.is_ok(), "{:?}", on_flat.err());
    assert!(
        crate::driver::parsed(&path, &crate::real_mode(), None)
            .expect_err("real mode needs unsafe")
            .0
            .contains("unsafe")
    );
}

/// A target-sized integer: `usize` is the unsigned integer as wide as the
/// target's near pointer and `NEAR_BYTES` that width as a constant, which a
/// `const` may use (the heap's size classes and header were u16 and 13 whatever
/// the target).
#[test]
fn test_usize_and_near_bytes_follow_the_targets_near_width() {
    let directory = tempfile::tempdir().expect("a directory");
    let path = directory.path().join("u.nib");
    std::fs::write(&path, "const BITS = NEAR_BYTES * 8\nconst TOP = (1 << BITS) - 1\n\nfn main() -> i16:\n    let one: usize = 1\n    print(BITS)\n    print(size_of[usize]())\n    print(TOP)\n    print(one << 15)\n    return 0\n").expect("written");
    let flat_text = include_str!("../../../target/llrm-x86-m32/src/machines/datalayout.toml");
    let flat = crate::Frontend {
        layout: llrm_target::layout::Layout::parse(flat_text).expect("parses"),
        slot: 4,
        ..crate::real_mode()
    };
    let run = |frontend: &crate::Frontend| {
        let hir = crate::compile_file(&path, frontend).unwrap_or_else(|(_, error)| panic!("{}", error.message));
        llrm_codegen::hir::execute::run(&llrm_codegen::hir::codec::decode(&hir).expect("decodes"), "main", &[])
            .expect("runs")
            .output
    };
    assert_eq!(run(&crate::real_mode()), "16\n2\n65535\n32768\n");
    assert_eq!(run(&flat), "32\n4\n4294967295\n32768\n");
}

/// A length is usize, the target's word (and so is `v.len + 1`): on m32 `let n:
/// u16 = v.len` cut it to 16 bits without a word, and a vector past 64 KB then
/// looked short. It warns, naming the explicit form; `u16(v.len)` and a
/// word-wide target do not, and m16 (where a word is 16 bits) warns only for a
/// byte.
#[test]
fn test_a_length_narrowed_implicitly_warns() {
    let directory = tempfile::tempdir().expect("a directory");
    let path = directory.path().join("w.nib");
    std::fs::write(&path, "fn main() -> i16:\n    let v: vec[i32] = [1, 2, 3]\n    let n: u16 = v.len\n    let m: u8 = v.len\n    let k: u16 = u16(v.len)\n    let w: u32 = v.len\n    let p: u16 = v.len + 1\n    print(n + u16(m) + k + p)\n    print(w)\n    return 0\n").expect("written");
    let flat_text = include_str!("../../../target/llrm-x86-m32/src/machines/datalayout.toml");
    let warned = |frontend: crate::Frontend| {
        crate::driver::parsed(&path, &frontend, None).unwrap_or_else(|error| panic!("{}", error.0));
        let found: Vec<String> =
            frontend.warnings.borrow().iter().map(|one| format!("{}:{}", one.span.line, one.message)).collect();
        found
    };
    let flat = warned(crate::Frontend {
        layout: llrm_target::layout::Layout::parse(flat_text).expect("parses"),
        slot: 4,
        ..crate::real_mode()
    });
    assert_eq!(
        flat,
        [
            "3:warning: usize is 4 bytes and u16 holds fewer: write u16(...) to cut it",
            "4:warning: usize is 4 bytes and u8 holds fewer: write u8(...) to cut it",
            "7:warning: usize is 4 bytes and u16 holds fewer: write u16(...) to cut it"
        ]
    );
    assert_eq!(warned(crate::real_mode()), ["4:warning: usize is 2 bytes and u8 holds fewer: write u8(...) to cut it"]);
}

/// The interpreter wrote and read 6-byte, 16-bit buffer headers whatever the
/// program's words were: strings and vectors compiled for m32 (12-byte header,
/// 4-byte words) ran as garbage or failed. It reads the word from the program
/// (`descriptor_word`) and the layout from the HIR's one method.
#[test]
fn test_the_interpreter_runs_strings_and_vectors_of_a_target_with_wide_words() {
    let directory = tempfile::tempdir().expect("a directory");
    let path = directory.path().join("w.nib");
    std::fs::write(&path, "fn main() -> i16:\n    let s = \"hello\" + \" world\"\n    let mut v: vec[i32] = []\n    for i in 0..40:\n        v.push(i32(i) * 3)\n    print(s)\n    print(s.len)\n    print(v.len)\n    print(v[39])\n    return 0\n").expect("written");
    let flat_text = include_str!("../../../target/llrm-x86-m32/src/machines/datalayout.toml");
    let flat = crate::Frontend {
        layout: llrm_target::layout::Layout::parse(flat_text).expect("parses"),
        slot: 4,
        ..crate::real_mode()
    };
    let run = |frontend: &crate::Frontend| {
        let hir = crate::compile_file(&path, frontend).unwrap_or_else(|(_, error)| panic!("{}", error.message));
        let executed =
            llrm_codegen::hir::execute::run(&llrm_codegen::hir::codec::decode(&hir).expect("decodes"), "main", &[])
                .expect("runs");
        assert_eq!(executed.leaked, 0);
        executed.output
    };
    assert_eq!(run(&crate::real_mode()), "hello world\n11\n40\n117\n");
    assert_eq!(run(&flat), "hello world\n11\n40\n117\n");
    // A program that only prints a literal has no descriptor place: the program
    // states its word.
    std::fs::write(&path, "fn main() -> i16:\n    print(\"literal\")\n    return 0\n").expect("written");
    assert_eq!(run(&flat), "literal\n");
}

/// The machine's physical addresses are one fact in the platform description; a
/// module names one as `PHYSICAL_<NAME>` (the text screen's video memory was
/// typed as 0xB8000000 in each program).
#[test]
fn test_a_module_names_the_targets_physical_addresses() {
    let directory = tempfile::tempdir().expect("a directory");
    let path = directory.path().join("p.nib");
    std::fs::write(
        &path,
        "const SCREEN = PHYSICAL_TEXT_SCREEN\n\nfn main() -> i16:\n    print(i32(SCREEN))\n    return 0\n",
    )
    .expect("written");
    let frontend = crate::real_mode();
    let hir = crate::compile_file(&path, &frontend).unwrap_or_else(|(_, error)| panic!("{}", error.message));
    let executed =
        llrm_codegen::hir::execute::run(&llrm_codegen::hir::codec::decode(&hir).expect("decodes"), "main", &[])
            .expect("runs");
    assert_eq!(executed.output, "753664\n");
    assert!(crate::Frontend { physical: Vec::new(), ..crate::real_mode() }.physical_constants().is_empty());
}

/// The reserve below the deepest chain was `STACK_RESERVE = 512` in the
/// compiler and a `512` in each start-up: the OS layer states it once
/// (`os.toml`), the compiler reads it and the assembler is told it, and no
/// start-up has a number of its own.
#[test]
fn the_stack_reserve_is_the_os_layers_and_no_startup_names_one() {
    use llrm_target::Target;
    for (target, start) in [
        (&llrm_x86_m16::M16 as &dyn Target, "runtime/shared/dos/m16/start.asm"),
        (&llrm_x86_m32::M32, "runtime/shared/dos/m32/start.asm"),
    ] {
        let os = crate::Os::for_target(target).unwrap();
        assert_eq!(os.stack_reserve, target.os_layer().unwrap().integer("stack_reserve").unwrap());
        let text = std::fs::read_to_string(std::path::Path::new(env!("LLRM_ROOT")).join(start)).unwrap();
        assert!(text.contains("STACK_RESERVE") && !text.contains("512"), "{start}");
    }
}

/// A Nib `&mut [T]` is a pointer into the stack, read as `ss:[bx+si]`, and the
/// machine said the stack need not be in the data group. The DOS start-up
/// makes SS the data group's selector (`mov ss, ax`) for every program, and
/// `os.toml` states it: the Nib machine carries it, so the override is dropped
/// (quicksort -O1: 9 B).
#[test]
fn the_dos_start_up_that_rebases_ss_makes_the_nib_machine_share_the_stack_with_the_data() {
    use llrm_target::Target;
    let target = &llrm_x86_m16::M16;
    let os = crate::Os::for_target(target).unwrap();
    assert!(crate::compile::machine(target, &os).segments.unwrap().stack_shares_data);
    let text =
        std::fs::read_to_string(std::path::Path::new(env!("LLRM_ROOT")).join("runtime/shared/dos/m16/start.asm"))
            .unwrap();
    assert!(text.contains("mov     ss, ax"), "the start-up no longer makes SS the data group's selector");
    assert!(!target.machine().segments.unwrap().stack_shares_data, "other models keep ss:");
}

/// A convention spells a symbol as the object format asks: `f_` for OMF's
/// default convention, and `f` for ELF's, where the description's `symbol`
/// table says `*`. Nib spelled `Abi::symbol`'s pattern whatever format was
/// asked.
#[test]
fn test_an_exported_symbol_is_spelled_as_the_object_format_asks() {
    let directory = tempfile::tempdir().expect("a directory");
    let path = directory.path().join("a.nib");
    std::fs::write(
        &path,
        "@export(\"watcall32\")\nfn f(a: i32) -> i32:\n    return a\n\nfn main() -> i32:\n    return f(1)\n",
    )
    .expect("written");
    let spelled = |symbols: &[(&str, &str)]| {
        let frontend = crate::Frontend {
            conventions: vec!["watcall32".into()],
            symbols: symbols.iter().map(|(name, pattern)| ((*name).to_owned(), (*pattern).to_owned())).collect(),
            ..crate::real_mode()
        };
        let program = crate::driver::parsed(&path, &frontend, None).unwrap_or_else(|error| panic!("{}", error.0));
        program.modules[0].functions.iter().map(|one| one.name.clone()).collect::<Vec<_>>()
    };
    assert!(spelled(&[]).contains(&"f_".to_owned()));
    assert!(spelled(&[("watcall32", "*")]).contains(&"f".to_owned()));
}

/// #6736 gave the `promote.` rerun the minimal cleanup list: `sort` kept its
/// length parameter, the bounds checks and a far array pointer (`ret 4`), which
/// the full list folds into a two-index call on the stack array. Nib
/// quicksort -O2 went from 258,793 to 324,077 clocks (+25%) and from 334 to 411
/// B (those figures are #6736's, fixed by #6916). #7082 brought the same `ret
/// 4` back by another cause (the walk's promotion left the second IPSCCP
/// unrun, #7476): measured on its own, Nib quicksort m16 -O2 355 -> 331 B and
/// 5.2% fewer executed instructions (base de3796acc7).
#[test]
fn test_sort_takes_only_its_two_indices_after_the_ipo_reruns() {
    let function = _nib("quicksort", "main", "_sort");
    assert!(!function.contains("ret 4"), "the length and the far pointer were not folded away\n{function}");
    assert!(function.contains("\n    ret\n"), "{function}");
}

/// An immutable literal table was built on the stack by one `mov` per element
/// on every call (jpeg_fixed's `cosine`: 64 dword stores, 398 B of frame, +570
/// B of code against C's static table). It is read from a read-only object.
#[test]
fn test_an_immutable_literal_table_is_read_from_its_object_not_stored_per_call() {
    let function = _nib("table", "pick", "_pick");
    assert!(function.contains("$constant"), "{function}");
    assert!(function.matches("mov dword ptr [bp-").count() < 4, "{function}");
}

/// A local f32 literal table was built by one `mov dword ptr [bp-N], imm` per
/// element (jpeg_single's `cosine`: 64 stores, 102 instructions, ~550 B at -Os
/// m16): `constant_source` took only integer-like elements. It is read from a
/// read-only object too.
#[test]
fn test_an_immutable_f32_literal_table_is_read_from_its_object_not_stored_per_call() {
    let function = _nib("ftable", "pick", "_pick");
    assert!(function.contains("$constant"), "{function}");
    assert!(function.matches("mov dword ptr [bp-").count() < 4, "{function}");
}
