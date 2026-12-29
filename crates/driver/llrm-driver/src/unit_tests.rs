use llrm_codegen::backend::masm;
use llrm_elf::IR_SECTION;
use llrm_elf::read::File;
use llrm_lto::unit::Unit;
use llrm_omf::omf;

use crate::llc::{compiled, compiled_unit, taken, unit, written};

/// What a module says beside its code: sections, a weak declaration, a static
/// only its module calls, a symbol spelled by hand.
const DECLARED: &str = r#"
@cfg = global i32 3, section "a \22q\22", align 4
@kept = internal global i32 8, align 4
@llvm.compiler.used = appending global [1 x ptr] [ptr @kept], section "llvm.metadata"
@named = alias i32 (i32), ptr @boot

declare extern_weak i32 @maybe()

define i32 @boot(i32 %x) section "boot" {
  %r = add nsw i32 %x, 1
  ret i32 %r
}

define internal i32 @helper(i32 %x) {
  %r = mul i32 %x, %x
  ret i32 %r
}

define i32 @"\01by hand"(i32 %x) {
  %r = call i32 @helper(i32 %x)
  ret i32 %r
}

define i32 @f(i32 %x) {
  %some = icmp ne ptr @maybe, null
  br i1 %some, label %call, label %out

call:
  %m = call i32 @maybe()
  br label %out

out:
  %a = phi i32 [ %m, %call ], [ 0, %0 ]
  %b = call i32 @"\01by hand"(i32 %x)
  %c = load i32, ptr @cfg, align 4
  %d = add i32 %a, %b
  %e = add i32 %c, %d
  ret i32 %e
}
"#;

fn words(words: &[&str]) -> Vec<String> {
    words.iter().map(|one| (*one).to_owned()).collect()
}

/// `text` as an object, and as one made from the unit it writes.
fn both(
    options: &[&str],
    text: &str,
) -> [Vec<u8>; 2] {
    let options = words(options);
    let flags = taken(&options).expect("options");
    let object = |built: Result<(masm::Module, _), String>| {
        let (built, format) = built.unwrap_or_else(|why| panic!("{options:?}: {why}"));
        written(&flags, text, "x.c", &built, format, None).expect("writes")
    };
    let bytes = unit(&options, text, "x").unwrap_or_else(|why| panic!("{options:?}: {why}")).write("a");
    let read = Unit::read(&bytes, "a").unwrap_or_else(|why| panic!("{options:?}: {why}"));
    [object(compiled(&flags, text, "x")), object(compiled_unit(read, "x"))]
}

/// The link compiles a unit in place of the source: whatever the text loses,
/// the program loses.
#[test]
fn a_unit_compiles_to_the_object_its_source_does() {
    for (triple, layout, system) in [
        ("x86_64-unknown-linux-gnu", llrm_x86_m64::layout().datalayout, &["-m64"][..]),
        (
            "i486-unknown-linux-gnu",
            llrm_x86_m32::layout().datalayout,
            &["-m32", "-mabi=sysv", "-fobject-format=elf"][..],
        ),
    ] {
        let declared = format!("target datalayout = \"{layout}\"\ntarget triple = \"{triple}\"\n{DECLARED}");
        for level in ["-O1", "-O2", "-Os"] {
            for more in [&[][..], &["-fno-inline=by hand", "-fno-inline=helper"], &["-relocation-model=pic"]] {
                let options = [system, &[level], more].concat();
                let [direct, through] = both(&options, &declared);
                assert!(direct == through, "{options:?}: {} and {} bytes", direct.len(), through.len());
            }
        }
    }
}

/// A 16-bit object, whose names, conventions and segments the target decides:
/// `-fno-inline=near` has to find `near_`.
#[test]
fn a_dos_unit_compiles_to_the_object_its_source_does() {
    let layout = llrm_x86_m16::layout().datalayout;
    let text = format!(
        "target datalayout = \"{layout}\"\n@g = internal global i16 3\n\
         define internal i16 @near(i16 %x) addrspace(1) {{\n  %r = add i16 %x, 3\n  ret i16 %r\n}}\n\
         define i16 @main(i16 %x) addrspace(1) {{\n  %v = load i16, ptr @g\n  \
         %r = call addrspace(1) i16 @near(i16 %v)\n  store i16 %r, ptr @g\n  ret i16 %r\n}}\n"
    );
    for abi in ["-mabi=cdecl", "-mabi=watcom"] {
        let [direct, through] = both(&["-m16", "-Os", abi, "-fno-inline=near"], &text);
        assert!(direct == through, "{abi}: {} and {} bytes", direct.len(), through.len());
    }
}

/// Data, code that refers to it and to another file, and a section of the
/// program's, as `layout`'s target compiles them with `options`: the object
/// without IR, the one with it, and the IR.
fn carrying(
    options: &[&str],
    layout: &str,
) -> [Vec<u8>; 3] {
    let text = format!(
        "target datalayout = \"{layout}\"\n@g = global i16 3\n@h = global i16 4, section \"apart\"\n\
         declare i16 @far_away(i16)\n\
         define i16 @f() {{\n  %a = load i16, ptr @g\n  %b = call i16 @far_away(i16 %a)\n  \
         store i16 %b, ptr @h\n  ret i16 %b\n}}\n"
    );
    let flags = taken(&words(options)).expect("options");
    let ir = unit(&words(options), &text, "x").expect("a unit").write("a");
    let (built, format) = compiled(&flags, &text, "x").expect("compiles");
    let object = |ir| written(&flags, &text, "x.c", &built, format, ir).expect("writes");
    [object(None), object(Some(ir.clone())), ir]
}

/// An ELF object holds its IR in a section of its own, and the rest as it was:
/// each section, its relocations and symbols among them, but for the table of
/// the sections' names.
#[test]
fn an_elf_object_carries_its_ir_beside_what_it_held() {
    for (mode, layout) in [("-m64", llrm_x86_m64::layout().datalayout), ("-m32", llrm_x86_m32::layout().datalayout)] {
        let [plain, with, ir] = carrying(&[mode, "-O2", "-fobject-format=elf"], &layout);
        let (plain, with) = (File::read(&plain).unwrap(), File::read(&with).unwrap());
        assert_eq!(with.section(IR_SECTION), Some(&ir[..]), "{mode}");
        assert_eq!(plain.section(IR_SECTION), None, "{mode}");
        let rest = |file: &File<'_>| {
            let sections = file.sections().filter(|(name, _)| ![IR_SECTION, ".shstrtab"].contains(&&**name));
            sections.map(|(name, contents)| (name.into_owned(), contents.to_vec())).collect::<Vec<_>>()
        };
        let (rest, kept) = (rest(&with), rest(&plain));
        assert!(kept.iter().any(|(name, held)| name.starts_with(".rel") && !held.is_empty()), "{mode}: {kept:?}");
        assert_eq!(rest, kept, "{mode}");
        assert_eq!(with.symbols(), plain.symbols(), "{mode}");
        assert_eq!(plain.symbols().unwrap().len(), 4, "{mode}");
    }
    assert!(File::read(b"\x7fELF\x02\x01\x01").is_err() && File::read(b"BC").is_err());
}

/// An OMF object holds it in comment records, and the rest as it was.
#[test]
fn an_omf_object_carries_its_ir_in_comments() {
    for (mode, layout) in [("-m16", llrm_x86_m16::layout().datalayout), ("-m32", llrm_x86_m32::layout().datalayout)] {
        let [plain, with, ir] = carrying(&[mode, "-O2", "-fobject-format=omf"], &layout);
        let (plain, mut with) = (omf::parse(&plain).unwrap(), omf::parse(&with).unwrap());
        assert_eq!(llrm_omf::ir::read(&with).unwrap(), Some(ir), "{mode}");
        assert_eq!(llrm_omf::ir::read(&plain).unwrap(), None, "{mode}");
        with.retain(|one| llrm_omf::ir::read(std::slice::from_ref(one)) == Ok(None));
        let bytes = |all: &[std::rc::Rc<omf::Record>]| all.iter().map(|one| one.emit()).collect::<Vec<_>>();
        assert_eq!(bytes(&with), bytes(&plain), "{mode}");
    }
}
