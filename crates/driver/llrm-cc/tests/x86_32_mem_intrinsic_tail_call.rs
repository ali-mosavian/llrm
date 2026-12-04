//! A `memmove` call ending the function, with the caller's own parameters as
//! its arguments, is `jmp memmove` as the pin has it. The builder asked the
//! sibling-call check with no arguments, so every stack-passed one failed
//! `MatchingStackOffset` and the call stayed `call memmove ; add esp ; ret`.
//! A call whose `ret` is not the destination stays a call.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "typedef unsigned size_t;
void *memmove(void *, const void *, size_t);
void *copy_ret(void *d, const void *s, unsigned n) { return memmove(d, s, n); }
void copy_rt(void *d, const void *s, unsigned n) { memmove(d, s, n); }
char *copy_past(char *d, const char *s, unsigned n) { memmove(d, s, n); return d + n; }
";

fn listing() -> String {
    let dir = scratch::dir("x86-mem-tail");
    std::fs::write(dir.join("a.c"), SOURCE).unwrap();
    let run = tools::cc("x86_32-linux")
        .args(["-m32", "-march=i486", "-O2", "-w", "-S", "-o"])
        .arg(dir.join("a.s"))
        .arg(dir.join("a.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(dir.join("a.s")).unwrap()
}

/// The instructions of `name`, trimmed.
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
fn a_memmove_ending_the_function_is_a_jmp() {
    let text = listing();
    for name in ["copy_ret", "copy_rt"] {
        let lines = body(&text, name);
        assert!(
            lines.contains(&"jmp memmove") && !lines.iter().any(|one| one.starts_with("call")),
            "{name} is not a jump to memmove:\n{}",
            lines.join("\n")
        );
    }
}

#[test]
fn a_memmove_whose_return_is_not_the_destination_stays_a_call() {
    let lines = body(&listing(), "copy_past").join("\n");
    assert!(lines.contains("call memmove"), "{lines}");
}
