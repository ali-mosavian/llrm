//! A dump (`--dump`, `LLRM_DUMP_INPUTS`) was text LLVM's own parser refused:
//! llrm's calling conventions written by name (`watcallcc`, `sysvcc`, `cc1000`)
//! and `declare internal`. `opt` rejected every dump it was handed; the
//! dumps now say `cc N` and no linkage on a declaration, and llrm's parser
//! still reads both.

use llrm_mir::module::{GlobalKind, Linkage};
use llrm_mir::{parse, print};

const SOURCE: &str = "declare watcallcc i32 @external(i32)\n\n\
define internal watcallcc i32 @f(i32 %a) {\nb:\n  %r = call watcallcc i32 @external(i32 %a)\n  ret i32 %r\n}\n";

fn printed() -> String {
    let mut module = parse::module(SOURCE).expect("parses");
    for global in &mut module.globals {
        if matches!(
            global.kind,
            GlobalKind::Function(ref function) if function.is_declaration()
        ) {
            global.linkage = Linkage::Internal;
        }
    }
    print::module(&module)
}

#[test]
fn test_a_dump_names_no_convention_and_no_linkage_llvm_does_not() {
    let text = printed();
    assert!(!text.contains("watcallcc"), "{text}");
    assert!(!text.contains("declare internal"), "{text}");
    assert!(text.contains("cc 1002"), "{text}");
    parse::module(&text).expect("llrm reads what it prints");
}

#[test]
fn test_llvm_as_reads_a_dump() {
    let Ok(llvm_as) = std::process::Command::new("llvm-as-20").arg("--version").output() else {
        eprintln!("skipped: no llvm-as-20");
        return;
    };
    assert!(llvm_as.status.success());
    let mut child = std::process::Command::new("llvm-as-20")
        .args(["-o", "/dev/null", "-"])
        .stdin(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("llvm-as runs");
    std::io::Write::write_all(child.stdin.as_mut().expect("stdin"), printed().as_bytes()).expect("writes");
    let done = child.wait_with_output().expect("finishes");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
}

/// An x86_fp80 held as a double was dumped as that double's hex, which the
/// pin's reader refuses: its llc rejected the staged IR of QuickrBasic's
/// that module ("floating point constant does not have type 'x86_fp80'").
#[test]
fn test_the_pins_llc_reads_every_wide_float_constant_a_dump_prints() {
    let Some(clang) = std::env::var_os("LLRM_PIN_CLANG") else {
        eprintln!("skipped: LLRM_PIN_CLANG is not set, so the pin's llc is not known");
        return;
    };
    let llc = std::path::Path::new(&clang).with_file_name("llc");
    assert!(llc.exists(), "LLRM_PIN_CLANG={clang:?} has no llc beside it");
    let source = "@a = global x86_fp80 0x41E0000000000000\n@b = global x86_fp80 0x3FB999999999999A\n\
                  @c = global x86_fp80 f0x3FFF8000000000000001\n@d = global fp128 1.5\n\
                  @e = global x86_fp80 1.0\n@f = global x86_fp80 0.125\n";
    let text = print::module(&parse::module(source).expect("parses"));
    assert!(text.contains("x86_fp80 1.000000e+00") && text.contains("x86_fp80 1.250000e-01"), "{text}");
    assert!(text.contains("x86_fp80 0xK401E8000000000000000"), "{text}");
    let mut child = std::process::Command::new(&llc)
        .args(["-mtriple=x86_64-unknown-linux-gnu", "-o", "/dev/null", "-"])
        .stdin(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("the pin's llc runs");
    std::io::Write::write_all(child.stdin.as_mut().expect("stdin"), text.as_bytes()).expect("writes");
    let done = child.wait_with_output().expect("finishes");
    assert!(done.status.success(), "{text}\n{}", String::from_utf8_lossy(&done.stderr));
}

/// The pin's `opt` must read every x86_fp80 and fp128 a dump prints as the
/// value we hold: its own spelling of it (`writeAPFloatInternal`), read back by
/// us, prints as the dump did. A double's hex or a decimal that is another
/// value (0.1 is two x86_fp80s) would come back different.
#[test]
fn test_the_pin_prints_back_every_wide_float_a_dump_prints_unchanged() {
    let Some(clang) = std::env::var_os("LLRM_PIN_CLANG") else {
        eprintln!("skipped: LLRM_PIN_CLANG is not set, so the pin's opt is not known");
        return;
    };
    let opt = std::path::Path::new(&clang).with_file_name("opt");
    assert!(opt.exists(), "LLRM_PIN_CLANG={clang:?} has no opt beside it");
    let source = "@a = global x86_fp80 0x41E0000000000000\n@b = global x86_fp80 0x3FB999999999999A\n\
                  @c = global x86_fp80 f0x3FFBCCCCCCCCCCCCCCCD\n@d = global x86_fp80 1.0\n\
                  @e = global x86_fp80 0.125\n@f = global x86_fp80 f0x3FFF8000000000000001\n\
                  @g = global x86_fp80 -0.0\n@h = global x86_fp80 f0xC0008000000000000000\n\
                  @i = global fp128 1.5\n@j = global fp128 f0x3FFB999999999999999999999999999A\n\
                  @k = global fp128 f0x3FFF0000000000000000000000000001\n@l = global fp128 -2.0\n";
    let ours = print::module(&parse::module(source).expect("parses"));
    let mut child = std::process::Command::new(&opt)
        .args(["-S", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("the pin's opt runs");
    std::io::Write::write_all(child.stdin.as_mut().expect("stdin"), ours.as_bytes()).expect("writes");
    let done = child.wait_with_output().expect("finishes");
    assert!(done.status.success(), "{ours}\n{}", String::from_utf8_lossy(&done.stderr));
    let pins = String::from_utf8(done.stdout).expect("text");
    let back = print::module(&parse::module(&pins).expect("our reader takes the pin's spelling"));
    let constants = |text: &str| -> Vec<String> {
        text.lines()
            .filter_map(|line| {
                line.split_once("x86_fp80 ")
                    .or_else(|| line.split_once("fp128 "))
                    .map(|(_, rest)| rest.split(',').next().unwrap().to_owned())
            })
            .collect()
    };
    assert_eq!(constants(&ours).len(), 12, "{ours}");
    assert_eq!(constants(&back), constants(&ours), "the pin wrote:\n{pins}");
    // The same spelling: decimal where the pin writes decimal, hex (`0xK`,
    // `0xL`; the pin's own is `f0x`) where it writes hex.
    for (pin, one) in constants(&pins).iter().zip(constants(&ours)) {
        let same = if pin.starts_with("f0x") { one.starts_with("0x") } else { *pin == one };
        assert!(same, "the pin wrote {pin}, we wrote {one}:\n{ours}\n{pins}");
    }
}
