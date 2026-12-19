//! An x87 value the register allocator loads again for a compare is read by
//! the compare from its cell: `fcomp dword ptr [bp+10]`. It was `fld [bp+10];
//! fxch st(1); fcompp`, two instructions more, where an argument compared in
//! a loop with calls was not kept on the x87 stack (corpus ent_fog_tick).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::process::Command;

const FOG: &str = r#"
typedef struct { float x, y, z; } V;
int roll(void *w);
void play(void *s, void *p, short id, V *at);
void fog(char *w, void *p, float now, float *at, V *org)
{
    short k;
    V v;
    for (k = 0; k < 8; k++) {
        if (at[k] == 0.0f || now < at[k]) continue;
        at[k] = 0.0f;
        v = org[k];
        play(w + 100, p, (short) (106 + roll(w) % 5), &v);
    }
}
"#;

/// `now < at[k]` compares with the argument's cell, on m16 and m32.
#[test]
fn a_reloaded_value_is_compared_from_its_cell() {
    for (target, flags) in TARGETS {
        if !tools::needs(target) {
            continue;
        }
        let dir = scratch::dir(&format!("x87-compare-cell-{target}"));
        std::fs::write(dir.join("fog.c"), FOG).unwrap();
        for level in ["-O2", "-Os"] {
            let text = listing(&dir, "fog", target, flags, level);
            let compares = text.lines().filter(|line| line.trim_start().starts_with("fcomp dword ptr")).count();
            assert_eq!(compares, 1, "{target} {level}:\n{text}");
        }
    }
}

const MAIN: &str = r#"
#include <stdio.h>
typedef struct { float x, y, z; } V;
void fog(char *w, void *p, float now, float *at, V *org);
int roll(void *w) { (void)w; return 0; }
void play(void *s, void *p, short id, V *at) { (void)s; (void)p; printf("%d %d\n", id, (int)at->x); }
int main(void) {
    char w[200];
    float at[8] = { 0.0f, 1.0f, 5.0f, __builtin_nanf(""), 3.0f, -2.0f, 0.0f, 7.0f };
    V org[8];
    for (int k = 0; k < 8; k++) { org[k].x = (float)k; org[k].y = org[k].z = 0.0f; }
    fog(w, 0, 3.0f, at, org);
    return 0;
}
"#;

/// The elements not above 3 and not zero, NaN included (`3 < NaN` is false),
/// by hand.
const EXPECTED: &str = "106 1\n106 3\n106 4\n106 5\n";

#[test]
fn a_compare_from_the_cell_keeps_its_order() {
    assert_runs("fog", FOG, MAIN, EXPECTED);
}

/// The cells a compare must not read: `g` after a store, `now` after the
/// loop writes it.
const WRITTEN: &str = r#"
float g;
void tick(void);
int before_store(float x, float y) { float a = g; g = x; tick(); return a < y; }
int written_argument(float now, float *at, int n) {
    int seen = 0;
    for (int k = 0; k < n; k++) {
        if (now < at[k]) { seen++; now = at[k] * 2.0f; }
        tick();
    }
    return seen;
}
"#;

const WRITTEN_MAIN: &str = r#"
#include <stdio.h>
extern float g;
int before_store(float x, float y);
int written_argument(float now, float *at, int n);
void tick(void) {}
int main(void) {
    float at[5] = { 2.0f, 3.0f, 5.0f, 9.0f, 19.0f };
    g = 1.0f;
    printf("%d %d\n", before_store(5.0f, 3.0f), written_argument(1.0f, at, 5));
    return 0;
}
"#;

/// By hand: `a` is g's old 1 (1 < 3); `now` 1 -> 4 at 2, 10 at 5, 38 at 19.
const WRITTEN_EXPECTED: &str = "1 3\n";

#[test]
fn a_written_cell_is_not_compared_from() {
    assert_runs("written", WRITTEN, WRITTEN_MAIN, WRITTEN_EXPECTED);
}

/// A volatile read happens once: the value kept across a call is not read
/// again from `v` for its compares.
const VOLATILE: &str = r#"
volatile float v;
void tick(void);
int twice(float x, float y) { float a = v; tick(); return (a < x) + (a > y); }
"#;

#[test]
fn a_volatile_load_is_read_once() {
    for (target, flags) in TARGETS {
        if !tools::needs(target) {
            continue;
        }
        let dir = scratch::dir(&format!("x87-compare-volatile-{target}"));
        std::fs::write(dir.join("v.c"), VOLATILE).unwrap();
        for level in ["-O2", "-Os"] {
            let text = listing(&dir, "v", target, flags, level);
            let reads = text.lines().filter(|line| line.ends_with("ptr v") || line.ends_with("ptr _v")).count();
            assert_eq!(reads, 1, "{target} {level}:\n{text}");
        }
    }
}

const TARGETS: [(&str, &[&str]); 2] = [("x86_16-dos", &[]), ("x86_32-linux", &["-march=i486", "-mabi=sysv"])];

fn listing(
    dir: &std::path::Path,
    name: &str,
    target: &str,
    flags: &[&str],
    level: &str,
) -> String {
    let out = dir.join(format!("{name}{level}.s"));
    let run = tools::cc(target)
        .env("LLRM_LLC", tools::llc())
        .args([level, "-w", "-S"])
        .args(flags)
        .arg("-o")
        .arg(&out)
        .arg(dir.join(format!("{name}.c")))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(&out).unwrap()
}

/// `source` built at -O1/-O2/-Os for m32, linked with `main` by gcc, prints
/// `expected`.
fn assert_runs(
    name: &str,
    source: &str,
    main: &str,
    expected: &str,
) {
    if !cfg!(target_arch = "x86_64") || !tools::needs("x86_32-linux") {
        return;
    }
    let dir = scratch::dir(&format!("x87-compare-cell-{name}"));
    std::fs::write(dir.join("f.c"), source).unwrap();
    std::fs::write(dir.join("main.c"), main).unwrap();
    for level in ["-O1", "-O2", "-Os"] {
        let object = dir.join(format!("f{level}.o"));
        let made = tools::cc("x86_32-linux")
            .env("LLRM_LLC", tools::llc())
            .args([level, "-w", "-c", "-march=i486", "-mabi=sysv", "-o"])
            .arg(&object)
            .arg(dir.join("f.c"))
            .output()
            .unwrap();
        assert!(made.status.success(), "{level}: {}", String::from_utf8_lossy(&made.stderr));
        let exe = dir.join(format!("f{level}.out"));
        let linked = Command::new("gcc")
            .args(["-m32", "-static", "-no-pie", "-o"])
            .arg(&exe)
            .arg(&object)
            .arg(dir.join("main.c"))
            .output()
            .unwrap();
        assert!(linked.status.success(), "{level}: {}", String::from_utf8_lossy(&linked.stderr));
        let ran = Command::new(&exe).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&ran.stdout), expected, "{name} {level}");
    }
}
