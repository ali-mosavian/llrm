//! m16: an interrupt handler's stack is the interrupted program's, so a near
//! pointer to a local names no cell once it leaves the handler: refused by
//! name (`use(a)` compiled, and the callee wrote DGROUP). Needs the pinned
//! clang (`LLRM_PIN_CLANG`) and the Open Watcom headers (tools/ow-fetch.sh).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// `source` compiled at m16: the assembly, or the refusal.
fn compiled(
    name: &str,
    source: &str,
) -> Result<String, String> {
    let dir = scratch::dir(&format!("m16intr-{name}"));
    std::fs::write(dir.join("f.c"), source).unwrap();
    let done = tools::cc("x86_16-wat")
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-w", "-mabi=regparm3", "-S", "-march=i486", "-o"])
        .arg(dir.join("f.s"))
        .arg(dir.join("f.c"))
        .output()
        .unwrap();
    if !done.status.success() {
        return Err(String::from_utf8_lossy(&done.stderr).into_owned());
    }
    Ok(std::fs::read_to_string(dir.join("f.s")).unwrap())
}

fn refusal(
    name: &str,
    source: &str,
) -> String {
    compiled(name, source).expect_err(name)
}

#[test]
fn a_handler_passing_a_local_on_is_refused() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let said =
        refusal("escape", "void use(int *);\nvoid __attribute__((__interrupt__)) h(void *f) { int a[8]; use(a); }\n");
    assert!(said.contains("the address of the local `a` is passed to @_use@3"), "{said}");
}

/// A far pointer says SS, as Open Watcom's `__interrupt` passes `ss:offset`.
#[test]
fn a_handler_passes_a_local_on_as_a_far_pointer() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let source = "void use(int __far *);\nvoid __attribute__((__interrupt__)) h(void *f) { int a[8]; use(a); }\n";
    let asm = compiled("far", source).unwrap();
    assert!(asm.contains("push ss") || asm.contains(", ss"), "{asm}");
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
    assert!(said.contains("is into the local `a` or into data"), "{said}");
}
