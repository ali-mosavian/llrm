//! An object is at the alignment it was asked for, and no other is assumed to
//! be aligned. Needs `llrm-cc` built (`LLRM_CC`).

mod common;

use std::process::Command;

use common::pipeline::llrm_cc;

/// The exit code of `tests/data/{program}.c`, linked with the project's sim65
/// cfg and run.
fn run(
    program: &str,
    level: &str,
) -> Option<i32> {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{program}{level}"));
    std::fs::create_dir_all(&dir).unwrap();
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/data/{program}.c"));
    let made = Command::new(llrm_cc())
        .current_dir(&dir)
        .args(["--target=6502-sim65", level, "-S", "-w", "-fwhole-program", "-o", "a.s"])
        .arg(&source)
        .output()
        .unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let text = std::fs::read_to_string(dir.join("a.s")).unwrap();
    // the compiled text states its own equates
    let source = format!(
        "{text}.export _main\n.segment \"CODE\"\n_main:\n  lda #0\n  sta rc0\n  lda #$F0\n  sta rc1\n  jsr main\n  rts\n{}",
        llrm_6502::RUNTIME
    );
    std::fs::write(dir.join("p.s"), source).unwrap();
    let built = Command::new("cl65")
        .args(["-t", "sim6502", "-C", concat!(env!("CARGO_MANIFEST_DIR"), "/src/machines/sim6502.cfg"), "-o"])
        .arg(dir.join("p.bin"))
        .arg(dir.join("p.s"))
        .output()
        .expect("cl65");
    let warnings = String::from_utf8_lossy(&built.stderr);
    assert!(built.status.success() && !warnings.contains("aligned properly"), "{program} {level}: {warnings}");
    Command::new("sim65").args(["-x", "1000000"]).arg(dir.join("p.bin")).status().expect("sim65").code()
}

/// An `aligned` global had no `.align` and no linker segment to align it: its
/// address was not aligned; nor was the copy of an `aligned` struct passed by
/// value, or a struct member (`-fpack-struct=1` dropped what it asked). The
/// exit code has a bit for each such object.
#[test]
fn an_object_is_at_the_alignment_it_was_asked_for() {
    for program in ["aligned_globals", "asked_alignment", "byval_alignment"] {
        for level in ["-O0", "-O2", "-Os"] {
            assert_eq!(run(program, level), Some(0), "{program} {level}: misaligned");
        }
    }
}

/// The product's link gave ld65 cc65's stock config, which aligns no segment:
/// aligned data did not link and aligned BSS stayed misaligned.
#[test]
fn the_products_link_places_what_was_asked_for() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("aligned-link");
    std::fs::create_dir_all(&dir).unwrap();
    let made = Command::new(llrm_cc())
        .current_dir(&dir)
        .args(["--target=6502-cc65", "-O2", "-w", "-o", "p.bin"])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/asked_alignment.c"))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&made.stderr);
    assert!(made.status.success() && !said.contains("aligned properly"), "{said}");
    let code = Command::new("sim65").args(["-x", "1000000"]).arg(dir.join("p.bin")).status().expect("sim65").code();
    assert_eq!(code, Some(0), "misaligned");
}

/// The front end took every int and pointer for 2-aligned and folded `&x & 1`
/// to 0, while the program laid them at odd addresses. The exit code has a bit
/// for each object whose folded low bits are not its address's.
#[test]
fn no_object_is_assumed_to_be_aligned() {
    for level in ["-O0", "-O2", "-Os"] {
        assert_eq!(run("natural_alignment", level), Some(0), "{level}: folded to other bits");
    }
}

/// The ELF writer places and states the same alignment.
#[test]
fn the_elf_object_states_the_alignment() {
    let text = ".segment \"BSS\"\nodd: .res 3\n.align 16\nbuffer: .res 5\n";
    let object = llrm_6502::elf::object("a", text).unwrap();
    let bss = object.sections.iter().find(|one| one.name == ".bss").expect("a bss");
    assert_eq!((bss.align, bss.image.len()), (16, 21));
}
