//! At m16 the front end names a routine `_memcpy`, and the library table read
//! that name as is: no pass saw a library call. `memcpy(d, s, 4)` stayed a
//! call where m32 copies two words (FREESTANDING-MEM keeps the `mem*`
//! routines builtin under `-ffreestanding`, as GCC does).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "void *memcpy(void *, const void *, unsigned);
int strcmp(const char *, const char *);
void copy(char *d, const char *s) { memcpy(d, s, 4); }
int empty(const char *s) { return strcmp(s, \"\") == 0; }
";

fn listing(level: &str) -> String {
    let dir = scratch::dir("m16-library-calls-fold");
    std::fs::write(dir.join("s.c"), SOURCE).unwrap();
    let out = dir.join(format!("s{level}.s"));
    let made = tools::cc("x86_16-dos")
        .env("LLRM_LLC", tools::llc())
        .args([level, "-w", "-S", "-o"])
        .arg(&out)
        .arg(dir.join("s.c"))
        .output()
        .unwrap();
    assert!(made.status.success(), "{level}: {}", String::from_utf8_lossy(&made.stderr));
    std::fs::read_to_string(&out).unwrap()
}

#[test]
fn a_decorated_memcpy_is_a_library_call_at_m16() {
    if !tools::needs("x86_16-dos") {
        return;
    }
    for level in ["-O2", "-Os"] {
        let text = listing(level);
        assert!(!text.contains("_memcpy"), "{level}: memcpy stayed a call:\n{text}");
        // `-ffreestanding`'s "no-builtins": `strcmp` is no library call.
        assert!(text.contains("_strcmp"), "{level}: strcmp folded under no-builtins:\n{text}");
    }
}
