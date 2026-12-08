//! A callee-saved push placed after a call leaves that call's stack off its
//! alignment, for the frame's pad counts the pushes: x86-64 `f` was `sub rsp,
//! 144; call get; ... push rbx` (QuickrBasic's `count_from_here`), every call
//! before the push 8 bytes off, and a callee storing with `movaps` faults.
//! Built for the Linux x86 targets and run against callees that print how far
//! off each call finds the stack.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::process::Command;

const PROGRAM: &str = "\
int get(void);
void use(char *);
void sink(int);
__attribute__((noinline)) void one_register(void) {
    char a[136];
    if (get()) {
        int x = get();
        use(a);
        sink(x);
    }
}
__attribute__((noinline)) void two_registers(void) {
    char a[136];
    if (get()) {
        int x = get();
        int y = get();
        use(a);
        sink(x);
        sink(y);
    }
}
int main(void) {
    one_register();
    two_registers();
    return 0;
}
";

/// Each callee prints the bytes its caller's stack was off 16 by: the stack at
/// the call is two words above the callee's frame pointer.
const CALLEES: &str = "\
#include <stdint.h>
#include <stdio.h>
#define OFF printf(\"%d\\n\", (int)(((uintptr_t)__builtin_frame_address(0) + 2 * sizeof(void *)) % 16))
int get(void) { OFF; return 1; }
void use(char *a) { (void)a; OFF; }
void sink(int x) { (void)x; OFF; }
";

#[test]
fn test_every_call_finds_the_stack_aligned_when_saves_are_shrink_wrapped() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    let dir = scratch::dir("call-stack-aligned");
    let (source, callees) = (dir.join("p.c"), dir.join("callees.c"));
    std::fs::write(&source, PROGRAM).unwrap();
    std::fs::write(&callees, CALLEES).unwrap();
    let targets: [(&str, &[&str], &[&str]); 2] =
        [("x86_32-linux", &["-march=i486", "-mabi=sysv"], &["-m32"]), ("x86_64-linux", &[], &[])];
    for (target, flags, link) in targets {
        for level in ["-O1", "-O2", "-Os"] {
            let object = dir.join(format!("{target}{level}.o"));
            let made = tools::cc(target)
                .env("LLRM_LLC", tools::llc())
                .args([level, "-w", "-c"])
                .args(flags)
                .arg("-o")
                .arg(&object)
                .arg(&source)
                .output()
                .unwrap();
            assert!(made.status.success(), "{target} {level}: {}", String::from_utf8_lossy(&made.stderr));
            let exe = dir.join(format!("{target}{level}.out"));
            let linked = Command::new("gcc")
                .args(link)
                .args(["-static", "-no-pie", "-fno-omit-frame-pointer", "-o"])
                .arg(&exe)
                .arg(&object)
                .arg(&callees)
                .output()
                .unwrap();
            assert!(linked.status.success(), "{target} {level}: {}", String::from_utf8_lossy(&linked.stderr));
            let ran = Command::new(&exe).output().unwrap();
            let off = String::from_utf8_lossy(&ran.stdout).into_owned();
            // one_register calls get, get, use, sink; two_registers get, get,
            // get, use, sink, sink.
            assert_eq!(off, "0\n".repeat(10), "{target} {level}: bytes off at each call");
        }
    }
}
