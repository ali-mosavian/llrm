//! What m16 -Os makes of a loop that fills memory. Needs the pinned clang
//! (`LLRM_PIN_CLANG`) and the Open Watcom headers (tools/ow-fetch.sh).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// The m16 -Os listing of `source`.
fn listing(
    name: &str,
    source: &str,
) -> String {
    let dir = scratch::dir(name);
    std::fs::write(dir.join("d.c"), source).unwrap();
    let run = tools::cc("x86_16-wat")
        .env("LLRM_LLC", tools::llc())
        .args(["-Os", "-w", "-S", "-o"])
        .arg(dir.join("d.s"))
        .arg(dir.join("d.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(dir.join("d.s")).unwrap()
}

/// The inner loop's `memset` was priced against the outer loop as stores, and
/// stayed a `rep stos` per row (Nib matmul and nbody, +31 and +33 B).
#[test]
fn a_clear_of_rows_is_one_fill_at_m16_os() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let text = listing(
        "m16nestedclear",
        "void use(void *p);\nvoid f(void) { int a[8][8]; for (int i = 0; i < 8; i++) for (int j = 0; j < 8; j++) a[i][j] = 0; use(a); }\n",
    );
    assert!(text.contains("mov cx, 64"), "the 64 words are not one fill:\n{text}");
    assert!(!text.contains("jne "), "a loop stays around the fill:\n{text}");
}

/// The DAG selector made every pattern fill a `rep stos`: two words were 13
/// bytes with cx, di and es, against one 7-byte dword store (Nib inventory, +24
/// B).
#[test]
fn a_fill_of_two_words_is_one_store_at_m16_os() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let text = listing(
        "m16twowords",
        "void use(int *p);\nvoid f(void) { int a[2]; for (int i = 0; i < 2; i++) a[i] = 7; use(a); }\n",
    );
    assert!(text.contains("mov dword ptr [bp-4], 458759"), "the two words are not one store:\n{text}");
}

/// The -Os price counted a word fill's clocks once a byte, so a tie on bytes
/// went to the loop: six floats stayed a store loop, 15 bytes against the
/// fill's 14 (Nib nbody, +33 B).
#[test]
fn a_clear_of_six_floats_is_a_fill_at_m16_os() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let text = listing(
        "m16sixfloats",
        "void use(void *p);\nvoid f(void) { float a[6]; for (int i = 0; i < 6; i++) a[i] = 0; use(a); }\n",
    );
    assert!(text.contains("rep stosw") && !text.contains("jne "), "the six floats are not one fill:\n{text}");
}
