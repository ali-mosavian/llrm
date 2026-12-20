//! At m16 the front end names a routine `_strcmp`, and the library table read
//! that name as is: no pass saw a library call, so `strcmp(s, "") == 0` and
//! `strlen(s) == 0` stayed calls, which the pin folds to a load of `*s`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "int strcmp(const char *, const char *);
unsigned strlen(const char *);
int empty(const char *s) { return strcmp(s, \"\") == 0; }
int none(const char *s) { return strlen(s) == 0; }
";

#[test]
fn a_string_routine_of_a_known_answer_folds_at_m16() {
    if !tools::needs("x86_16-dos") {
        return;
    }
    let dir = scratch::dir("m16-library-calls-fold");
    std::fs::write(dir.join("s.c"), SOURCE).unwrap();
    for level in ["-O2", "-Os"] {
        let out = dir.join(format!("s{level}.s"));
        let made = tools::cc("x86_16-dos")
            .env("LLRM_LLC", tools::llc())
            .args([level, "-w", "-S", "-o"])
            .arg(&out)
            .arg(dir.join("s.c"))
            .output()
            .unwrap();
        assert!(made.status.success(), "{level}: {}", String::from_utf8_lossy(&made.stderr));
        let text = std::fs::read_to_string(&out).unwrap();
        assert!(!text.contains("_strcmp") && !text.contains("_strlen"), "{level}: a call stayed:\n{text}");
    }
}
