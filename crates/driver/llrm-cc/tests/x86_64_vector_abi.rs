//! x86-64: 128-bit vectors by value (SysV: xmm0-7, then 16 aligned bytes of
//! stack; the result in xmm0) were refused ("a <4 x i32> value"). The callee
//! file and the caller file are built, each by ours and by the pin's clang, in
//! every pairing, and the program prints what the all-clang build prints:
//! one side's argument placement is the other's, whichever compiled it. Needs a
//! host `cc` for the link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn vectors_cross_between_our_functions_and_the_pins_in_every_pairing() {
    let llc = tools::llc();
    let clang = tools::require("LLRM_PIN_CLANG").expect("the pin's clang");
    let dir = scratch::dir("vector-abi");
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    let expected = std::fs::read_to_string(tests.join("vector_abi.out")).unwrap();
    let compile = |ours: bool, level: &str, source: &str, object: &Path| {
        let run = if ours {
            tools::cc("x86_64-linux")
                .env("LLRM_LLC", &llc)
                .args(["-m64", "-fno-pic", level, "-w", "-c", "-o"])
                .arg(object)
                .arg(tests.join(source))
                .output()
                .unwrap()
        } else {
            Command::new(&clang)
                .args(["-fno-pic", "-O1", "-w", "-c", "-o"])
                .arg(object)
                .arg(tests.join(source))
                .output()
                .unwrap()
        };
        assert!(
            run.status.success(),
            "{source} by {} at {level}: {}",
            if ours { "ours" } else { "clang" },
            String::from_utf8_lossy(&run.stderr)
        );
    };
    for level in ["-O0", "-O1", "-O2", "-O3"] {
        for (callee_ours, main_ours) in [(true, false), (false, true), (true, true)] {
            let (callee, main) = (dir.join("callee.o"), dir.join("main.o"));
            compile(callee_ours, level, "vector_abi_callee.c", &callee);
            compile(main_ours, level, "vector_abi_main.c", &main);
            let exe = dir.join("a.out");
            let link = Command::new("cc")
                .args(["-static", "-no-pie", "-o"])
                .arg(&exe)
                .arg(&callee)
                .arg(&main)
                .output()
                .unwrap();
            assert!(link.status.success(), "{}", String::from_utf8_lossy(&link.stderr));
            let out = Command::new(&exe).output().unwrap();
            assert_eq!(
                String::from_utf8_lossy(&out.stdout),
                expected,
                "callee by {} and main by {} at {level}",
                if callee_ours { "ours" } else { "clang" },
                if main_ours { "ours" } else { "clang" }
            );
        }
    }
}
