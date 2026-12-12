//! arm64 -O1 threads jumps (DEVIATE JUMPTHREAD-O1). Without it a constant exit
//! flag was set and tested at once: an inlined search's `return 0` gave
//! `mov x0, xzr; str x0, [x2]; cbz x0`, and QuickrBasic had 398 such sites
//! (gcc 16) in 7.5 KB.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "int g(void);\n\
static int *look(int *p, int n) { for (int i = 0; i < n; i++) if (p[i]) return p + i; return 0; }\n\
int find(int *p, int n, int **c) { *c = look(p, n); return *c ? 0 : g(); }\n";

/// The assembly's branches on a 64-bit register against zero: the pointer
/// `find` has just set, tested again.
fn pointer_tests(extra: &[&str]) -> usize {
    let dir = scratch::dir(&format!("a64-jt-o1-{}", extra.len()));
    let (c, asm) = (dir.join("a.c"), dir.join("a.s"));
    std::fs::write(&c, SOURCE).unwrap();
    let run = tools::cc("arm64-linux").args(["-O1", "-w", "-S", "-o"]).arg(&asm).args(extra).arg(&c).output().unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(&asm).unwrap();
    text.lines().map(str::trim_start).filter(|line| line.starts_with("cbz x") || line.starts_with("cbnz x")).count()
}

#[test]
fn a_constant_exit_flag_is_not_set_then_tested() {
    // The pin's llc -O1 on this IR tests it twice, once in a copy of the tail.
    assert!(pointer_tests(&["-fno-thread-jumps"]) > 0, "premise: the pin's pipeline tests it");
    assert_eq!(pointer_tests(&[]), 0);
}
