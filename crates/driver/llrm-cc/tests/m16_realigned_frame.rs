//! m16: a local aligned past what the stack keeps realigns the frame as the
//! pin does (`and esp, -N`, X86FrameLowering::emitPrologue, L1677 at the pin)
//! and every local of that frame is reached from the stack pointer. The
//! frame was never realigned: `aligned(16)` locals lay 10 bytes off
//! (over_aligned_local_after_even_pushes -O1 and -O2 printed 10 for 0).
//! Needs the pinned clang (`LLRM_PIN_CLANG`) and the Open Watcom headers
//! (tools/ow-fetch.sh).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// `source` compiled at m16 (Open Watcom, `regparm3`): the assembly, or the
/// refusal.
fn compiled(
    source: &str,
    level: &str,
) -> Result<String, String> {
    compiled_as("x86_16-wat", &["-mabi=regparm3"], source, level)
}

/// `source` compiled for the m16 `target` with `flags`: the assembly, or the
/// refusal.
fn compiled_as(
    target: &str,
    flags: &[&str],
    source: &str,
    level: &str,
) -> Result<String, String> {
    static CALLS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = scratch::dir(&format!("m16realign-{call}"));
    std::fs::write(dir.join("f.c"), source).unwrap();
    let done = tools::cc(target)
        .env("LLRM_LLC", tools::llc())
        .args([level, "-w", "-S", "-march=i486"])
        .args(flags)
        .arg("-o")
        .arg(dir.join("f.s"))
        .arg(dir.join("f.c"))
        .output()
        .unwrap();
    if !done.status.success() {
        return Err(String::from_utf8_lossy(&done.stderr).into_owned());
    }
    Ok(std::fs::read_to_string(dir.join("f.s")).unwrap())
}

fn function<'a>(
    asm: &'a str,
    name: &str,
) -> Vec<&'a str> {
    let lines = asm.lines().map(str::trim);
    lines
        .skip_while(|line| !line.starts_with(&format!("_{name}")) || !line.contains(" proc "))
        .take_while(|line| !line.ends_with(" endp"))
        .collect()
}

const TWO: &str = "void use(void *);
int aligned_one(int a, int b, int i) { __attribute__((aligned(16))) int over[8]; int plain[8]; over[i] = a; plain[i] = b; use(over); use(plain); return over[i] + plain[i] + a; }
int plain_one(int a, int i) { int plain[8]; plain[i] = a; use(plain); return plain[i]; }
";

#[test]
fn a_far_function_with_an_aligned_local_realigns_and_reaches_every_local_from_sp() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    for level in ["-O0", "-O1", "-O2", "-Os"] {
        let asm = compiled(TWO, level).unwrap_or_else(|why| panic!("{level}: {why}"));
        let body = function(&asm, "aligned_one");
        let text = body.join("\n");
        assert!(body.iter().any(|line| line.contains(" far")), "{level}: premise, a far function:\n{text}");
        assert!(body.contains(&"and esp, 65520"), "{level}: not realigned:\n{text}");
        // The arguments lie above the frame register, the locals not below it.
        // `lea sp, [bp-N]` is the epilogue taking the pushes back, as the
        // pin's.
        let below: Vec<&&str> = body
            .iter()
            .filter(|line| !line.starts_with("lea sp,"))
            .filter(|line| line.contains("[bp-") || line.contains("[bp+si") || line.contains("[bp+di"))
            .collect();
        assert!(below.is_empty(), "{level}: locals through bp: {below:?}\n{text}");
        // A frame that asks for nothing is not realigned.
        let other = function(&asm, "plain_one").join("\n");
        assert!(!other.contains("and esp") && !other.contains("[esp"), "{level}:\n{other}");
    }
}

/// The pin keeps this with a base pointer (`X86RegisterInfo::hasBasePointer`)
/// that is not translated: it is refused by name, never compiled off its
/// alignment (`f` compiled, its array two-aligned).
#[test]
fn an_aligned_local_beside_an_alloca_is_refused() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let alloca = "void use(void *, void *);\nvoid f(int n) { __attribute__((aligned(16))) char a[16]; use(a, __builtin_alloca(n)); }\n";
    let refused = compiled(alloca, "-O2").expect_err("with a dynamic alloca");
    assert!(refused.contains("with a dynamic alloca is not realigned"), "{refused}");
}

/// A long returned in `dx:ax` and spilled is `push dx; push ax; pop dword
/// [cell]` at -Os; in a realigned frame the cell is addressed from the stack
/// pointer after the pop takes its bytes back. The pop was refused ("with the
/// stack pointer written in the body"), so `main` failed to compile
/// (over_aligned_local_after_even_pushes -Os). tests/run/c
/// over_aligned_local_pop_to_memory runs it.
#[test]
fn a_pop_to_memory_in_a_realigned_frame_is_addressed_after_the_pop() {
    if !tools::needs("x86_16-dos") {
        return;
    }
    let source = include_str!("../../../../tests/run/c/over_aligned_local_pop_to_memory.c");
    let asm = compiled_as("x86_16-dos", &[], source, "-Os").unwrap_or_else(|why| panic!("{why}"));
    let body = function(&asm, "main");
    let text = body.join("\n");
    assert!(body.contains(&"and esp, 65520"), "premise, realigned:\n{text}");
    assert!(body.iter().any(|line| line.starts_with("pop dword ptr [esp")), "premise, a pop to a cell:\n{text}");
}
