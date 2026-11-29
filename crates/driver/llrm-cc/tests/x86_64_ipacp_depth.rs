//! x86-64 ipa-cp on recursions. Needs `LLRM_LLC`.

use std::path::Path;
use std::process::Command;

/// gcc runs `tailr1` before ipa-cp: `fib(n - 2)` is a loop, so `fib(n - 1)`
/// passes a phi and nothing is cloned. Seven clones were made for 18, 17 and 16
/// down a chain that folds nothing: fib -O2 +52% clk (3106 -> 4709).
#[test]
fn a_tree_recursion_called_with_a_constant_is_not_cloned_on_m64() {
    let llc = std::env::var_os("LLRM_LLC").expect("LLRM_LLC is not set: this test needs it and does not skip");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("ipacp-fib-m64-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("f.c"),
        "extern void report(long v);\nstatic int fib(int n)\n{\n    if (n < 2) return n;\n    return fib(n - 1) + fib(n - 2);\n}\nlong bench_fib(int n)\n{\n    return fib(n);\n}\nint bench_main_(void)\n{\n    report(bench_fib(20));\n    return 0;\n}\n",
    )
    .unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-m64", "-O2", "-w", "-S", "-o"])
        .arg(dir.join("f.s"))
        .arg(dir.join("f.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(dir.join("f.s")).unwrap();
    assert!(!text.contains("constprop"), "fib was cloned for the constants of its own calls:\n{text}");
}
