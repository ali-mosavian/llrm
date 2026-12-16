//! m16 -Os: an argument read again after a call went into callee-saved `di`
//! (`push di; mov di,ax; ...; mov ax,di; movsx ax,al; pop di`), 5 bytes more
//! than reading it back from its cell, `movsx cx, byte ptr [bp+6]`.
//! stackover grew 112 -> 115 B. The pin's price of a callee-saved register is
//! frequency, not bytes (DEVIATE CSR5); and the split piece around the `movsx`
//! now goes with the spill (`collectRegsToSpill` snippets), so the reload
//! folds. Its register, all its readers made again, kept a frame cell
//! (`enter 2, 0`) until its dead definitions went with it.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

#[test]
fn for_size_an_argument_read_after_a_call_is_read_from_its_cell() {
    if !tools::needs("x86_16-dos") {
        return;
    }
    let dir = scratch::dir("m16argcall");
    std::fs::write(
        dir.join("d.c"),
        "extern int next(int);\n\
         int deep(int n)\n\
         {\n\
             if (n == 0) return 0;\n\
             return next(n - 1) - (signed char)n;\n\
         }\n",
    )
    .unwrap();
    let run = tools::cc("x86_16-dos")
        .env("LLRM_LLC", tools::llc())
        .args(["-march=i386", "-Os", "-w", "-S", "-o"])
        .arg(dir.join("d.s"))
        .arg(dir.join("d.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let listing = std::fs::read_to_string(dir.join("d.s")).unwrap();
    assert!(!listing.contains("push si") && !listing.contains("push di"), "a callee-saved register:\n{listing}");
    assert!(listing.contains("movsx cx, byte ptr [bp+6]"), "the reload is not folded:\n{listing}");
    // The pieces made again, the register they came from is not spilled: no
    // frame cell is left behind for it.
    assert!(!listing.contains("enter ") && !listing.contains("[bp-"), "a frame cell:\n{listing}");
}
