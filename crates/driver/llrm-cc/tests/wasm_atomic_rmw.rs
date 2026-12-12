//! `tests/run/c/atomic_rmw_loop.c` on wasm32, which has no atomics by default:
//! llrm-cc refused it (`` `rmwadd` is not lowered without atomics yet ``).
//! Linked and run under node against the program's expected output, which the
//! pin's clang gives too. Needs `LLRM_CLANG_WASM`, `wasm-ld` and `node`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_program_of_read_modify_writes_runs_on_wasm() {
    let Some(clang) = tools::require("LLRM_CLANG_WASM") else { return };
    let wasm_llc = Path::new(env!("CARGO_BIN_EXE_llrm-cc-bin")).with_file_name("llrm-wasm-llc");
    if !wasm_llc.is_file() {
        tools::missing(&wasm_llc.display().to_string(), "cargo build --workspace --bins");
    }
    let dir = scratch::dir("wasm-atomic-rmw");
    let run_tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/run/c");
    let expected = std::fs::read_to_string(run_tests.join("atomic_rmw_loop.out")).unwrap();
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::copy(env!("CARGO_BIN_EXE_llrm-cc-bin"), bin.join("llrm-cc-bin")).unwrap();
    std::fs::copy(&wasm_llc, bin.join("llrm-wasm-llc")).unwrap();
    let script = "const m = new WebAssembly.Module(require('fs').readFileSync(process.env.MODULE));
         const env = { report: (value) => console.log(value) };
         const e = new WebAssembly.Instance(m, { env }).exports;
         e.__main_void ? e.__main_void() : e.main(0, 0);";
    for level in ["-O1", "-O2", "-Os"] {
        let made = Command::new(bin.join("llrm-cc-bin"))
            .env("LLRM_CC_TARGET", "wasm32")
            .env("LLRM_CLANG_WASM", &clang)
            .args([level, "-c", "-o"])
            .arg(dir.join("p.o"))
            .arg(run_tests.join("atomic_rmw_loop.c"))
            .output()
            .unwrap();
        assert!(made.status.success(), "{level}: {}", String::from_utf8_lossy(&made.stderr));
        let linked = Command::new("wasm-ld")
            .args(["--no-entry", "--export-all", "--allow-undefined"])
            .arg(dir.join("p.o"))
            .arg("-o")
            .arg(dir.join("p.wasm"))
            .output()
            .expect("wasm-ld");
        assert!(linked.status.success(), "{level}: {}", String::from_utf8_lossy(&linked.stderr));
        let ran = Command::new("node").args(["-e", script]).env("MODULE", dir.join("p.wasm")).output().expect("node");
        assert!(ran.status.success(), "{level}: {}", String::from_utf8_lossy(&ran.stderr));
        assert_eq!(String::from_utf8_lossy(&ran.stdout), expected, "{level}");
    }
}
