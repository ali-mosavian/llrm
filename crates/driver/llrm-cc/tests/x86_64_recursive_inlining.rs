//! x86-64 -O3 recursive inlining (gcc `recursive_inlining`). Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

fn assembly(
    name: &str,
    source: &str,
    level: &str,
) -> String {
    let llc = tools::llc();
    let dir = scratch::dir(&format!("recinline-{name}"));
    std::fs::write(dir.join("r.c"), source).unwrap();
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-m64", level, "-w", "-S", "-o"])
        .arg(dir.join("r.s"))
        .arg(dir.join("r.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(dir.join("r.s")).unwrap()
}

fn body<'a>(
    text: &'a str,
    name: &str,
) -> &'a str {
    let start = format!("{name} proc near");
    let end = format!("{name} endp");
    text.split(start.as_str()).nth(1).and_then(|rest| rest.split(end.as_str()).next()).expect("a body")
}

/// QB rtinit.c at -O2 and -O3 was 766 B against clang's 238: `run_down`, a walk
/// down a list that calls itself first, was copied into itself and into
/// `qb_dispatch` (nine bodies in a chain of `test; mov [rsp+x]`) for a call
/// that runs once per component at start-up. One indirect call per copy: nine
/// then, five at m64's byte price (the sheet's 156).
#[test]
fn a_list_walk_called_from_a_branch_is_not_copied_into_its_caller_on_m64() {
    let source = "typedef unsigned char byte;\ntypedef struct Comp { struct Comp *next; void (*v[8])(void); } Comp;\nComp *comps;\nstatic void run_down(Comp *c, byte slot)\n{\n    if (c) {\n        run_down(c->next, slot);\n        if (c->v[slot])\n            c->v[slot]();\n    }\n}\nvoid qb_dispatch(byte slot)\n{\n    Comp *c;\n    if (slot >= 4)\n        run_down(comps, slot);\n    else\n        for (c = comps; c; c = c->next)\n            if (c->v[slot])\n                c->v[slot]();\n}\n";
    for level in ["-O2", "-O3"] {
        let text = assembly("listwalk", source, level);
        let indirect =
            text.matches("call rax").count() + text.matches("call rcx").count() + text.matches("call rdx").count();
        assert!(indirect <= 5, "{level}: {indirect} indirect calls, so copies of run_down:\n{text}");
    }
}

/// A recursion that makes one call of itself and keeps a frame (`volatile` pad)
/// that no tail-call elimination can remove: gcc copies it into itself. It was
/// copied nowhere: the pass assumed the pin's bar on frames in a recursive
/// caller (stackover -O3 675,016 instrs, gcc 607,410).
#[test]
fn a_linear_recursion_with_a_frame_is_copied_into_itself_on_m64() {
    let text = assembly(
        "frame",
        "int deep(int n)\n{\n    volatile char pad[48];\n    pad[0] = (char)n;\n    if (n == 0) return 0;\n    return 1 + deep(n - 1) + pad[0] - (char)n;\n}\n",
        "-O3",
    );
    let stores = body(&text, "deep").matches("mov byte ptr [rsp").count();
    assert!(stores >= 3, "`deep` has {stores} pad stores, so no copy of itself in it:\n{text}");
}

/// A linear recursion that tail-call elimination turns into a loop is no
/// recursion to copy (gcc runs `tailr1` first): copying it peeled the loop
/// (recpow +3.7% clk).
#[test]
fn a_linear_recursion_that_becomes_a_loop_is_not_copied_on_m64() {
    let text =
        assembly("loop", "long sum(long n)\n{\n    if (n == 0) return 0;\n    return n + sum(n - 1);\n}\n", "-O3");
    assert!(!body(&text, "sum").contains("call sum"), "the recursion is a loop:\n{text}");
    assert!(body(&text, "sum").lines().count() < 30, "`sum` was copied into itself:\n{text}");
}
