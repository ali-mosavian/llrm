//! m32 -Os chooses pushes or a reserved call area by the bytes of the cleanup
//! the emitter makes: `pop ecx` in a cold block, `add esp, 4` in a loop. Priced
//! as pops everywhere, a loop's one-word calls became `push` + `add esp, 4`
//! (4 B against `mov [esp], r` 3): overflow_builtins main 1,175 B against the
//! pin's 1,146.

use std::path::Path;
use std::process::Command;

fn listing(source: &str) -> String {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("cfcleanup-{}", std::process::id()));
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
