//! A byte or word load whose register's other bytes are dead is the zero
//! extending dword load, as `X86FixupBWInsts` makes it.

mod common;

fn asm(
    source: &str,
    flags: &[&str],
) -> Vec<String> {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("a.c"), source).unwrap();
    let output =
        common::cc::llrm_c().current_dir(scratch.path()).args(flags).args(["-S", "-o", "a.s", "a.c"]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    std::fs::read_to_string(scratch.path().join("a.s")).unwrap().lines().map(|one| one.trim().to_owned()).collect()
}

const M32: [&str; 4] = ["-m32", "-mabi=sysv", "-march=i486", "-O2"];
/// `char g(char *p) { return *p; }` is the pin's `movzbl (%eax), %eax` at
/// -O1..-O3 m32, on the 486 too: `Tuning::extension_by_count` (x86-m32 is
/// judged by executed instructions). It was `mov al, [eax]` where the 486's
/// three clocks for the extension were priced (`widens_load`).
#[test]
fn test_a_byte_load_into_a_dead_register_is_the_zero_extending_load() {
    let text = asm("char g8(char *p) { return *p; }\nshort g16(short *p) { return *p; }\n", &M32);
    assert!(text.contains(&"movzx eax, byte ptr [eax]".to_owned()), "{text:?}");
    assert!(text.contains(&"movzx eax, word ptr [eax]".to_owned()), "{text:?}");
}

/// -Os keeps the byte load: the zero extending form takes a byte more. The word
/// load is the same length either way and still widens.
#[test]
fn test_a_byte_load_stays_when_the_code_is_for_size() {
    let text = asm("char g8(char *p) { return *p; }\n", &["-m32", "-mabi=sysv", "-march=i486", "-Os"]);
    assert!(text.contains(&"mov al, byte ptr [eax]".to_owned()), "{text:?}");
}

/// A word load read wider by a loop is the pin's `movzx` (`implicit-def $eax`).
#[test]
fn test_a_word_load_read_wider_by_a_loop_is_the_zero_extending_load() {
    let text = asm(
        "unsigned short f(unsigned short *p, int n) {\n unsigned short x = *p;\n int i;\n for (i = 0; i < n; i++) x = x * 25173 + 13849;\n return x;\n}\n",
        &M32,
    );
    assert!(text.contains(&"movzx eax, word ptr [eax]".to_owned()), "{text:?}");
}

/// x_strlen -O2 m32: the copy loop's byte load is the pin's `movzx`, three
/// clocks for one on the 486 (+348 k clk over gcc: the cost of judging by
/// instructions). QB m32 -O2 executes 5.9% fewer instructions with it.
#[test]
fn test_a_byte_load_is_the_zero_extending_load_on_the_486_and_the_pentium() {
    let source =
        "char buf[64]; int f(char *d) { char c; int i = 0; do { c = buf[i]; d[i++] = c; } while (c); return i; }\n";
    for march in ["i486", "pentium"] {
        let text = asm(source, &["-m32", "-mabi=sysv", &format!("-march={march}"), "-O2"]);
        assert!(text.iter().any(|one| one.starts_with("movzx e") && one.contains("byte ptr")), "{march}: {text:?}");
    }
}

/// A switch on a byte read from the stack is `movzx eax, [esp+n]; cmp eax, 2`,
/// the pin's, not `xor eax, eax; mov al, [esp+n]; cmp eax, 2`: the clear before
/// a byte load was chosen for the 486's clocks and cost a second instruction at
/// every byte load of QB's interpreter (instructions:u +5.9% at m32 -O2).
#[test]
fn test_a_switch_on_a_stack_byte_loads_it_with_one_instruction() {
    let text = asm(
        "int f(int a, int b, int c, unsigned char s) { switch (s) { case 0: return a; case 2: return b + c; } return 0; }\n",
        &M32,
    );
    assert!(text.iter().any(|one| one.starts_with("movzx e") && one.contains("byte ptr [esp")), "{text:?}");
    let at = |needle: &str| text.iter().position(|one| one.starts_with(needle));
    assert!(
        text.windows(2)
            .all(|pair| !(pair[0].starts_with("xor e") && pair[1].starts_with("mov ") && pair[1].contains("byte ptr"))),
        "a clear before a byte load: {text:?} {:?}",
        at("xor")
    );
}
