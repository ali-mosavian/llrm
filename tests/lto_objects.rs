//! A linker that knows nothing of our IR links an object that carries it as
//! the one that does not.

use std::path::Path;
use std::process::Command;

#[path = "../crates/driver/llrm-cc/tests/common/env_fault.rs"]
mod env_fault;

/// Two files, each of which uses the other's definitions.
fn sources(layout: &str) -> [(&'static str, String); 2] {
    let head = format!("target datalayout = \"{layout}\"\n");
    [
        (
            "one",
            head.clone()
                + "@state = global i32 7\n@table = external global [2 x i32]\ndeclare i32 @twice(i32)\n\
                   define i32 @entry() {\n  %a = load i32, ptr @state\n  %b = call i32 @twice(i32 %a)\n  \
                   %c = load i32, ptr @table\n  %d = add i32 %b, %c\n  store i32 %d, ptr @state\n  ret i32 %d\n}\n",
        ),
        (
            "two",
            head + "@state = external global i32\n@table = global [2 x i32] [i32 5, i32 6]\n\
                    define i32 @twice(i32 %x) {\n  %a = load i32, ptr @state\n  %b = add i32 %a, %x\n  ret i32 %b\n}\n",
        ),
    ]
}

/// The image `link` makes in a directory of its own of the two objects,
/// compiled with `options`.
fn image(
    options: &[&str],
    layout: &str,
    link: &[&str],
) -> Vec<u8> {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    for (name, text) in sources(layout) {
        let (source, object) = (format!("{name}.ll"), format!("{name}.o"));
        std::fs::write(dir.join(&source), text).unwrap();
        let done = Command::new(env!("CARGO_BIN_EXE_llrm-llc"))
            .current_dir(dir)
            .args(options)
            .args(["-o", &object, &source])
            .output()
            .unwrap();
        assert!(done.status.success(), "{options:?}: {}", String::from_utf8_lossy(&done.stderr));
        let bytes = std::fs::read(dir.join(&object)).unwrap();
        assert_eq!(carries(&bytes), options.contains(&"-flto"), "{options:?} {name}");
    }
    let done = Command::new(link[0]).current_dir(dir).args(&link[1..]).output().unwrap();
    let said = [done.stdout, done.stderr].concat();
    assert!(done.status.success(), "{link:?}: {}", String::from_utf8_lossy(&said));
    std::fs::read(dir.join("image.exe")).unwrap_or_else(|_| panic!("{link:?}: {}", String::from_utf8_lossy(&said)))
}

/// Whether `bytes` hold a unit.
fn carries(bytes: &[u8]) -> bool {
    let line = b"llrm-lto-unit\n";
    bytes.windows(line.len()).any(|one| one == line)
}

/// `with` and without `-flto` the linker makes one image, and leaves the IR
/// out of it.
fn links_alike(
    options: &[&str],
    layout: &str,
    link: &[&str],
) {
    let plain = image(options, layout, link);
    let with = image(&[options, &["-flto"]].concat(), layout, link);
    assert!(!carries(&with), "{link:?} keeps the IR");
    assert!(plain == with, "{link:?}: {} and {} bytes", plain.len(), with.len());
}

#[test]
fn elf_linkers_pass_over_the_ir() {
    env_fault::require_commands(&["ld", "ld.lld"], "apt install binutils lld");
    let (m64, m32) = (llrm_x86_m64::layout().datalayout, llrm_x86_m32::layout().datalayout);
    for linker in ["ld", "ld.lld"] {
        for (mode, layout, emulation) in [("-m64", &m64, "elf_x86_64"), ("-m32", &m32, "elf_i386")] {
            links_alike(
                &[mode, "-O2", "-fobject-format=elf"],
                layout,
                &[linker, "-m", emulation, "-e", "entry", "one.o", "two.o", "-o", "image.exe"],
            );
        }
    }
}

#[test]
fn wlink_passes_over_the_ir() {
    let linker = Path::new(env!("CARGO_BIN_EXE_llrm-llc")).with_file_name("jwlink");
    if let Err(why) = env_fault::require_file(&linker, "cargo build --bins") {
        env_fault::fail(why);
    }
    let linker = linker.to_str().unwrap();
    for (mode, layout, format) in [
        ("-m16", llrm_x86_m16::layout().datalayout, &["format", "dos"][..]),
        ("-m32", llrm_x86_m32::layout().datalayout, &["format", "os2", "le"]),
    ] {
        let files = ["file", "one.o", "file", "two.o", "name", "image.exe", "option"];
        let link = [&[linker], format, &files, &["quiet,start=_entry,nodefaultlibs"]].concat();
        links_alike(&[mode, "-O2", "-mabi=cdecl", "-fobject-format=omf"], &layout, &link);
    }
}
