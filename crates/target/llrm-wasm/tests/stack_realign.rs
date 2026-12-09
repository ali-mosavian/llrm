use std::path::Path;
use std::process::Command;

/// A slot aligned past the stack's 16 bytes stopped the compile (`needs stack
/// realignment, not supported yet`), so a C vector of 32 bytes or more did. The
/// pin keeps the incoming stack pointer in a base pointer and masks the new one
/// (`hasBP`). Run under node: each slot is aligned, holds its value, and the
/// stack pointer is back after the return.
#[test]
fn a_slot_aligned_past_the_stack_is_aligned_and_the_stack_pointer_returns() {
    let dir = std::env::temp_dir().join(format!("llrm-wasm-realign-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ir/stack_realign.ll");
    for level in ["-O0", "-O2", "-Os"] {
        let made = Command::new(env!("CARGO_BIN_EXE_llrm-wasm-llc"))
            .args([level, "-filetype=obj", "-o"])
            .arg(dir.join("f.o"))
            .arg(&ir)
            .output()
            .expect("llrm-wasm-llc");
        assert!(made.status.success(), "{level}: {}", String::from_utf8_lossy(&made.stderr));
        let linked = Command::new("wasm-ld")
            .args(["--no-entry", "--export-all", "--export=__stack_pointer"])
            .arg(dir.join("f.o"))
            .arg("-o")
            .arg(dir.join("f.wasm"))
            .output()
            .expect("wasm-ld");
        assert!(linked.status.success(), "{}", String::from_utf8_lossy(&linked.stderr));
        let script = "const m = new WebAssembly.Module(require('fs').readFileSync(process.env.MODULE));
             const e = new WebAssembly.Instance(m, {}).exports;
             const sp = e.__stack_pointer;
             let bad = 0;
             // a stack pointer 16 past a multiple of 64, so alignment is not by luck
             for (const shift of [0, 16, 32, 48]) {
               sp.value = 65536 - shift;
               for (const [name, n, want] of [['fixed', 5, 10], ['leaf', 9, 9], ['dynamic', 40, 40], ['variable', 24, 24], ['mixed', 24, 24]]) {
                 const got = e[name](n);
                 if (got !== want || sp.value !== 65536 - shift) { bad++; console.log(name, shift, got, sp.value); }
               }
             }
             console.log(bad);";
        let ran = Command::new("node").args(["-e", script]).env("MODULE", dir.join("f.wasm")).output().expect("node");
        assert!(ran.status.success(), "{level}: {}", String::from_utf8_lossy(&ran.stderr));
        let out = String::from_utf8_lossy(&ran.stdout).into_owned();
        assert_eq!(out.lines().last(), Some("0"), "{level}: {out}");
    }
    std::fs::remove_dir_all(&dir).ok();
}
