//! m16: an interrupt handler's stack is the interrupted program's, so a near
//! pointer to a local names no cell once it leaves the handler: refused by
//! name (`use(a)` compiled, and the callee wrote DGROUP). Needs the pinned
//! clang (`LLRM_PIN_CLANG`) and the Open Watcom headers (tools/ow-fetch.sh).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// What compiling `source` at m16 said when it refused.
fn refusal(
    name: &str,
    source: &str,
) -> String {
    let dir = scratch::dir(&format!("m16intr-{name}"));
    std::fs::write(dir.join("f.c"), source).unwrap();
    let done = tools::cc("x86_16-wat")
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-w", "-S", "-march=i486", "-o"])
        .arg(dir.join("f.s"))
        .arg(dir.join("f.c"))
        .output()
        .unwrap();
    assert!(!done.status.success(), "{name}: compiled");
    String::from_utf8_lossy(&done.stderr).into_owned()
}

#[test]
fn a_handler_passing_a_local_on_is_refused() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let said =
        refusal("escape", "void use(int *);\nvoid __attribute__((__interrupt__)) h(void *f) { int a[8]; use(a); }\n");
    assert!(said.contains("passes the address of a local on"), "{said}");
}

#[test]
fn a_handler_pointer_into_a_local_or_data_is_refused() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let said = refusal(
        "mixed",
        "volatile int which, i; int g[8];\nvoid __attribute__((__interrupt__)) h(void *f) { int a[8]; int *p = which ? a : g; p[i] = 1; a[i] = 2; which = a[3]; }\n",
    );
    assert!(said.contains("into a local or into data"), "{said}");
}
