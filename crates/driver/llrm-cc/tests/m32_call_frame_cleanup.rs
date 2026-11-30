//! m32 -Os chooses pushes or a reserved call area by the bytes of the cleanup
//! the emitter makes: `pop ecx` in a cold block, `add esp, 4` in a loop. Priced
//! as pops everywhere, a loop's one-word calls became `push` + `add esp, 4`
//! (4 B against `mov [esp], r` 3): overflow_builtins main 1,175 B against the
//! pin's 1,146.

use std::path::Path;
use std::process::Command;

fn listing(
    test: &str,
    source: &str,
) -> String {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("cfcleanup-{}-{test}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.c"), source).unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "x86_32-linux")
        .args(["-Os", "-m32", "-w", "-S", "-o"])
        .arg(dir.join("a.s"))
        .arg(dir.join("a.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(dir.join("a.s")).unwrap()
}

fn body<'a>(
    text: &'a str,
    name: &str,
) -> Vec<&'a str> {
    text.lines()
        .map(str::trim)
        .skip_while(|line| *line != format!("{name} proc near"))
        .take_while(|line| *line != format!("{name} endp"))
        .collect()
}

#[test]
fn m32_os_one_word_calls_push_where_the_cleanup_pops_and_not_in_a_loop() {
    let text = listing(
        "cleanup",
        "void g(int);\n\
         void s(int *);\n\
         void hot(int n) { int x; s(&x); for (int i = 0; i < n; i++) { g(i); g(i + x); } }\n\
         void cold(int a, int b) { g(a); g(b); g(a + b); }\n",
    );
    let hot = body(&text, "hot");
    assert!(!hot.windows(2).any(|two| two[0] == "call g" && two[1] == "add esp, 4"), "{hot:#?}");
    assert!(hot.contains(&"mov dword ptr [esp], edi"), "{hot:#?}");
    let cold = body(&text, "cold");
    assert_eq!(cold.iter().filter(|line| **line == "pop ecx").count(), 3, "{cold:#?}");
}

/// Two one-word calls and one with no argument, no locals: pushes pad each
/// pushed call by 12 (`sub esp, 12` before, `add esp, 16` after) and the
/// no-argument call needs the entry `sub esp, 12` besides. Priced as free pads
/// they won (tie), and the function grew from 104 B to 132 B. The reserved
/// area, one aligned `sub`, is smaller.
#[test]
fn m32_os_pushes_that_pad_every_call_lose_to_the_aligned_area() {
    let text = listing(
        "pads",
        "extern int mtx, flag;\n\
         extern int lock(int *);\n\
         extern void unlock(int *);\n\
         extern void tick(void);\n\
         int fire(void) { int ok = 0; if (!lock(&mtx)) { if (flag) tick(); ok = 1; unlock(&mtx); } return ok; }\n",
    );
    let fire = body(&text, "fire");
    assert!(!fire.iter().any(|line| line.starts_with("push")), "{fire:#?}");
    assert_eq!(fire.iter().filter(|line| line.starts_with("sub esp")).count(), 1, "{fire:#?}");
}
