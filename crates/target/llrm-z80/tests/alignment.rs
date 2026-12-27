//! An object is at the alignment it was asked for, or refused by name.
//! `aligned(4)` globals were laid byte to byte and locals clamped to 1, while
//! `&x & 3` folded to 0.

use std::process::Command;

use llrm_z80::compile::text;
use llrm_z80::driver::{Level, Request};

const DATALAYOUT: &str = "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8\"\n";

/// `tests/programs/c/asked_alignment.c` on ucsim: it reports the low bits of
/// each object's address. `runtime.rs` runs it at -O2.
#[test]
fn an_object_is_at_the_alignment_it_was_asked_for_at_every_level() {
    let Ok(clang) = std::env::var("LLRM_CLANG_M68K") else {
        let optional = std::env::var("Z80_ORACLE_OPTIONAL").is_ok_and(|flag| flag == "1");
        assert!(optional, "LLRM_CLANG_M68K is not set: no alignment can be checked (Z80_ORACLE_OPTIONAL=1 skips it)");
        return;
    };
    let dir = env!("CARGO_MANIFEST_DIR");
    for level in ["0", "1", "3", "s"] {
        let done = Command::new("python3")
            .args(["-I", &format!("{dir}/tests/programs/run.py"), "--llc", env!("CARGO_BIN_EXE_llrm-z80-llc")])
            .args(["--clang", &clang, "--src", &format!("{dir}/tests/programs/c"), "--level", level, "asked_alignment"])
            .output()
            .expect("python3 runs");
        let said = String::from_utf8_lossy(&done.stdout);
        assert!(said.contains("PASS 1 of 1"), "-O{level}: {said}{}", String::from_utf8_lossy(&done.stderr));
    }
}

fn data(ir: &str) -> Result<String, String> {
    llrm_z80::data::text(&format!("{DATALAYOUT}{ir}"), &Request::new(Level::O2))
}

/// sdldz80 packs areas byte to byte: an aligned object needs an area whose base
/// the link gives, and every object of it padded, so the next module's part
/// starts at a multiple.
#[test]
fn an_aligned_global_is_padded_in_an_area_that_names_its_link_option() {
    let text = data(
        "@a = global [3 x i8] c\"abc\", align 4\n@b = global [4 x i8] c\"abcd\", align 4\n\
         @z = global [5 x i8] zeroinitializer, align 8\n@k = constant i8 1, align 256\n@p = global i16 1\n",
    )
    .unwrap();
    let bss = "; link with -b _BSS8=ADDRESS, a multiple of 8, cleared at start as _BSS is\n\t.area _BSS8\n";
    for wanted in [
        "; link with -b _DATA4=ADDRESS, a multiple of 4\n\t.area _DATA4\n\t.globl _a\n_a::\n\t.db 97,98,99\n\t.ds 1\n",
        "\t.area _DATA4\n\t.globl _b\n_b::\n\t.db 97,98,99,100\n;",
        &format!("{bss}\t.globl _z\n_z::\n\t.ds 5\n\t.ds 3\n"),
        "\t.db 1\n\t.ds 255\n",
        "\t.area _DATA\n\t.globl _p\n",
    ] {
        assert!(text.contains(wanted), "no {wanted:?} in:\n{text}");
    }
    assert_eq!(text.matches("-b _DATA4").count(), 1, "{text}");
}

#[test]
fn an_alignment_no_address_has_is_refused() {
    let why = data("@g = global i8 1, align 65536\n").expect_err("refused");
    assert!(why.contains("g is aligned to 65536: past 32768"), "{why}");
    let why = local(65536).expect_err("refused");
    assert!(why.contains("@f: an object aligned to 65536"), "{why}");
}

fn local(align: u32) -> Result<String, String> {
    let ir = format!(
        "{DATALAYOUT}declare void @use(ptr)\ndefine void @f() {{\n  %a = alloca double, align {align}\n\
         \x20 call void @use(ptr %a)\n  ret void\n}}\n"
    );
    text(&ir, "f", 0, &Request::new(Level::O2))
}

/// 8 was clamped to 1 and 16 refused.
#[test]
fn an_aligned_locals_address_is_rounded_to_a_multiple() {
    assert!(!local(1).unwrap().contains("and a"), "a local nobody asked to align is not");
    for (align, mask) in [(2, "#254"), (8, "#248"), (16, "#240")] {
        let asm = local(align).unwrap();
        assert!(asm.contains(&format!("and a, {mask}")), "{align}:\n{asm}");
    }
}

/// The caller's copy of a struct nobody asked to align took x86's 4.
#[test]
fn a_struct_passed_by_value_is_aligned_only_where_asked() {
    let call = |align: &str| {
        let ir = format!(
            "{DATALAYOUT}%s = type {{ [5 x i8] }}\ndeclare void @use(ptr byval(%s){align})\n\
             define void @f(ptr %p) {{\n  call void @use(ptr byval(%s){align} %p)\n  ret void\n}}\n"
        );
        text(&ir, "f", 0, &Request::new(Level::O2)).unwrap()
    };
    assert!(!call("").contains("and a"), "{}", call(""));
    assert!(call(" align 4").contains("and a, #252"), "{}", call(" align 4"));
}
