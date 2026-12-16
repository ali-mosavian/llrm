//! At m16 the alloca raise to a type's preferred alignment stops at the
//! datalayout's stack alignment (`S16`, `kept_stack_align = 2`), as the pin's
//! `tryEnforceAlignment` does. Needs the pinned clang (`LLRM_PIN_CLANG`) and
//! the Open Watcom headers (`{ow}`, tools/ow-fetch.sh).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

fn has(
    code: &[u8],
    pattern: &[u8],
) -> bool {
    code.windows(pattern.len()).any(|window| window == pattern)
}

/// The m16 clang gives a packed local `align 1`. The pin's backend datalayout
/// names no `S`, so it raised the local to 4; with `S16` the raise stops at 2
/// bytes of stack alignment. The test was pinned to the unbounded raise and
/// failed from #8570 on. Its 70-byte clear shows the alignment: `rep stosd`
/// and `stosw` at 4, `rep stosw` below.
#[test]
fn a_packed_local_is_not_raised_past_the_stack_alignment() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let dir = scratch::dir("m16raise");
    std::fs::write(
        dir.join("d.c"),
        "typedef struct { float x, y, z; short d; } Plane;\n\
         extern void use(Plane *);\n\
         void f(void)\n\
         {\n\
             Plane planes[5] = {0};\n\
             planes[1].y = 1.0f;\n\
             use(planes);\n\
         }\n",
    )
    .unwrap();
    let run = tools::cc("x86_16-wat")
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-w", "-c", "-march=i386", "-o"])
        .arg(dir.join("d.o"))
        .arg(dir.join("d.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let code = std::fs::read(dir.join("d.o")).unwrap();
    assert!(has(&code, &[0xf3, 0xab]), "no `rep stosw`");
    assert!(!has(&code, &[0xf3, 0x66, 0xab]), "a `rep stosd` zeroes the local: the raise passed the stack alignment");
}
