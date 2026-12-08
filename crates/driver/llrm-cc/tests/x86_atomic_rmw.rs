//! x86-m32 (`i486`) and x86-m64: `atomicrmw add/sub/or` and `cmpxchg` are `lock
//! xadd`, `lock add` and `lock cmpxchg` (`X86TargetLowering::lowerAtomicArith`,
//! `shouldExpandAtomicRMWInIR`). x86 selected only `xchg`: the same source was
//! refused ("`rmwadd monotonic` is not lowered for this target yet"; m64
//! "`cmpxchg monotonic`") and QuickrBasic's `pmou.c` did not compile on either.
//! Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

fn listing(
    target: &str,
    level: &str,
) -> String {
    let llc = tools::llc();
    let dir = scratch::dir(&format!("x86-rmw-{target}-{level}"));
    let asm = dir.join("a.s");
    let run = tools::cc(target)
        .env("LLRM_LLC", llc)
        .args(if target == "x86_32-linux" { vec!["-march=i486"] } else { vec![] })
        .args([level, "-w", "-S", "-o"])
        .arg(&asm)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/x86_atomic_rmw.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{target} {level}: {}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(&asm).unwrap()
}

fn function<'a>(
    listing: &'a str,
    name: &str,
) -> Vec<&'a str> {
    let start = listing.lines().position(|line| line.trim() == format!("{name} proc near")).expect("the function");
    listing.lines().skip(start).take_while(|line| line.trim() != format!("{name} endp")).map(str::trim).collect()
}

#[test]
fn x86_add_sub_or_and_cmpxchg_are_the_locked_instructions() {
    for target in ["x86_32-linux", "x86_64-linux"] {
        for level in ["-O1", "-Os"] {
            if target == "x86_64-linux" {
                // a 64-bit exchange: the form has one destination, which the
                // encoder refused (pmou.c)
                let text = listing(target, level);
                let body = function(&text, "swap64");
                assert!(body.iter().any(|line| line.starts_with("xchg ")), "{level}: {}", body.join("\n"));
            }
            let text = listing(target, level);
            let has = |name: &str, what: &str| {
                let body = function(&text, name);
                assert!(
                    body.iter().any(|line| line.starts_with(what)),
                    "{target} {level} {name}: {what}\n{}",
                    body.join("\n")
                );
            };
            // the result is read: `lock xadd`; unread: `lock add`/`lock or` of
            // the cell itself
            has("fetch_add", "lock xadd ");
            has("fetch_sub", "lock xadd ");
            has("add_only", "lock add ");
            has("or_only", "lock or ");
            has("cas", "lock cmpxchg ");
            // `xadd` and `cmpxchg` tie their register to the result: `lock xadd
            // w, edi` with the old value returned in eax was
            // selected on x86_64 (the tie was never made)
            has("fetch_add", "lock xadd dword ptr w, eax");
            has("fetch_sub", "lock xadd dword ptr w, eax");
            let cas = function(&text, "cas");
            let at = cas.iter().position(|line| line.starts_with("lock cmpxchg ")).unwrap();
            assert!(cas[..at].iter().any(|line| line.starts_with("mov eax, ")), "{target} {level}: {}", cas.join("\n"));
        }
    }
}

/// `-S` prints `xchg` without encoding it; `-c` hit the encoder, which refused
/// a 64-bit exchange (`swap64`, `take`: an indexed cell, pmou_press) with
/// "llrm-llc: swap64: Semantics(op=EXCHANGE ...".
#[test]
fn a_64_bit_exchange_encodes_to_an_object() {
    let llc = tools::llc();
    let dir = scratch::dir("x86-xchg64");
    for level in ["-O1", "-Os"] {
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", &llc)
            .args([level, "-w", "-c", "-o"])
            .arg(dir.join("a.o"))
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/x86_atomic_rmw.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
    }
}

/// `__atomic_fetch_{and,or,xor,nand,max,min}` with the result read was refused
/// on x86 ("needs AtomicExpandPass's compare-exchange loop, which is not
/// translated"). The program runs and prints what each operation leaves.
#[test]
fn a_read_modify_write_with_no_instruction_runs_as_a_compare_exchange_loop() {
    let llc = tools::llc();
    let run_tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/run/c");
    let expected = std::fs::read_to_string(run_tests.join("atomic_rmw_loop.out")).unwrap();
    for level in ["-O1", "-O2", "-Os"] {
        let dir = scratch::dir(&format!("x86-rmw-loop{level}"));
        let (object, program, report) = (dir.join("a.o"), dir.join("a"), dir.join("report.c"));
        std::fs::write(&report, "#include <stdio.h>\nvoid report(long v) { printf(\"%ld\\n\", v); }\n").unwrap();
        let built = tools::cc("x86_64-linux")
            .env("LLRM_LLC", &llc)
            .args([level, "-w", "-c", "-o"])
            .arg(&object)
            .arg(run_tests.join("atomic_rmw_loop.c"))
            .output()
            .unwrap();
        assert!(built.status.success(), "{level}: {}", String::from_utf8_lossy(&built.stderr));
        let linked = std::process::Command::new("gcc").arg(&object).arg(&report).arg("-o").arg(&program).output();
        let linked = linked.unwrap();
        assert!(linked.status.success(), "{level}: {}", String::from_utf8_lossy(&linked.stderr));
        let ran = std::process::Command::new(&program).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&ran.stdout), expected, "{level}");
    }
}
