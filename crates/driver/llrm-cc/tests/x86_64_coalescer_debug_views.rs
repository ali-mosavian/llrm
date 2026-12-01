//! `LLRM_MIR_PRINT_PRECOAL=<fn>` and `LLRM_COALESCE_LOG=1` were not there: the
//! MIR the coalescer is given (lenient: copies and phis are not yet MIR the pin
//! reads), and each join it tried, could not be read, so a copy left in the
//! code had no stated cause.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

#[test]
fn the_coalescer_prints_its_input_and_each_join_it_tries() {
    let tmp = scratch::dir("coal");
    let source = tmp.join("coal.c");
    std::fs::write(&source, "int g(int); int f(int a, int b) { int c = g(a); return c + g(b) + a; }").unwrap();
    let out = tools::cc("x86_64-linux")
        .env("LLRM_LLC", tools::llc())
        .env("LLRM_MIR_PRINT_PRECOAL", "f")
        .env("LLRM_COALESCE_LOG", "1")
        .env("LLRM_MIR_PRINT_LENIENT", "1")
        .args(["-O2", "-w", "-c", "-o"])
        .arg(tmp.join("coal.o"))
        .arg(&source)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{err}");
    assert!(err.contains("name: f") || err.contains("bb.0"), "no MIR of `f` before the coalescer:\n{err}");
    assert!(err.lines().any(|line| line.starts_with("COAL\t")), "no join was logged:\n{err}");
}

/// The pre-coalescer print got no pins, so a function taking its arguments in
/// registers (m32 regparm) was refused ("an anchor of other than one value")
/// and synth.c's `voice` could not be split before the coalescer.
#[test]
fn the_coalescer_input_of_a_register_argument_function_prints_its_live_ins() {
    let tmp = scratch::dir("coal-regs");
    let source = tmp.join("a.c");
    std::fs::write(
        &source,
        "static __attribute__((noinline)) int f(int a, int b, int c) { return a * b + c; }\n\
         int g(int x) { return f(x, x + 1, x + 2); }",
    )
    .unwrap();
    let out = tools::cc("x86_32-linux")
        .env("LLRM_LLC", tools::llc())
        .env("LLRM_MIR_PRINT_PRECOAL", "f")
        .args(["-O2", "-w", "-m32", "-march=i486", "-c", "-o"])
        .arg(tmp.join("a.o"))
        .arg(&source)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{err}");
    assert!(!err.contains("MIR-PRINT-REFUSED"), "{err}");
    assert!(err.contains("liveins: $eax"), "no register arguments coming in:\n{err}");
}
