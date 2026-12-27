//! At -O0 a function's outgoing arguments do not overwrite its saved registers.

mod common;

/// The reserved call area is the lowest bytes of the frame (`mov [esp], ecx`).
/// At -O0 the frame was `sub esp, 44; push esi`, so the first argument was
/// stored over the saved `esi` and `pop esi` handed the caller garbage.
/// FastISel's allocator keeps every value across a call in the frame and saves
/// no `esi`: the DAG path is the one that has the hazard, so it is asked for
/// (`LLRM_FAST_ISEL=0`).
#[test]
fn at_o0_saved_registers_are_pushed_before_the_call_area_is_reserved() {
    let scratch = tempfile::tempdir().unwrap();
    let directory = scratch.path();
    // Six products live at once need a register the frame does not hold: `esi`
    // is saved. (A body of loads and adds fits `eax`, `ecx` and `edx`.)
    let source = "extern int __cdecl rd(int, int, int);\nextern void __cdecl sink(int);\n\
        int __cdecl f(int *p, int n) {\n    int r = rd(p[0] * p[1], p[2] * p[3], p[4] * p[5]);\n    sink(r);\n    \
        return (p[6] * p[7]) + (p[8] * p[9]) + (p[10] * p[11]) + (p[12] * p[13]) + r + n;\n}\n";
    std::fs::write(directory.join("a.c"), source).unwrap();
    let output = common::cc::llrm_c()
        .env("LLRM_FAST_ISEL", "0")
        .current_dir(directory)
        .args(["-O0", "-m32", "-S", "-o", "a.s", "a.c"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let text = std::fs::read_to_string(directory.join("a.s")).unwrap();
    let body = &text[text.find("_f proc").unwrap()..];
    let push = body.find("push esi").expect(&text);
    let reserve = body.find("sub esp").expect(&text);
    assert!(push < reserve, "{text}");
}
