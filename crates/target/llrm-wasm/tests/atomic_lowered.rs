use std::path::Path;
use std::process::Command;

/// Without the `atomics` feature a read-modify-write or a compare-exchange
/// stopped the compile (`` `rmwadd` is not lowered without atomics yet ``);
/// the pin's `LowerAtomicPass` makes it a load, the operation and a store.
/// Linked and run under node: the old and the stored value of each.
#[test]
fn without_atomics_a_read_modify_write_runs_as_a_load_an_operation_and_a_store() {
    let dir = std::env::temp_dir().join(format!("llrm-wasm-atomic-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ir/atomic_lowered.ll");
    for level in ["-O0", "-O2"] {
        let made = Command::new(env!("CARGO_BIN_EXE_llrm-wasm-llc"))
            .args([level, "-filetype=obj", "-o"])
            .arg(dir.join("f.o"))
            .arg(&ir)
            .output()
            .expect("llrm-wasm-llc");
        assert!(made.status.success(), "{level}: {}", String::from_utf8_lossy(&made.stderr));
        let linked = Command::new("wasm-ld")
            .args(["--no-entry", "--export-all"])
            .arg(dir.join("f.o"))
            .arg("-o")
            .arg(dir.join("f.wasm"))
            .output()
            .expect("wasm-ld");
        assert!(linked.status.success(), "{}", String::from_utf8_lossy(&linked.stderr));
        let script = "const m = new WebAssembly.Module(require('fs').readFileSync(process.env.MODULE));
             const e = new WebAssembly.Instance(m, {}).exports;
             const edge = [0, 1, 9, -1, -3, 200, 0x7fffffff, -0x80000000];
             const s = (x) => BigInt.asIntN(32, x), u = (x) => BigInt.asUintN(32, x);
             const both = (old, now) => u(old) | (u(now) << 32n);
             const ops = {
               xchg: (a, b) => b, add: (a, b) => a + b, sub: (a, b) => a - b,
               and: (a, b) => a & b, nand: (a, b) => ~(a & b), or: (a, b) => a | b, xor: (a, b) => a ^ b,
               max: (a, b) => s(a) > s(b) ? a : b, min: (a, b) => s(a) <= s(b) ? a : b,
               umax: (a, b) => u(a) > u(b) ? a : b, umin: (a, b) => u(a) <= u(b) ? a : b,
             };
             let bad = 0;
             const check = (name, got, want) => {
               if (BigInt.asUintN(64, BigInt(got)) !== BigInt.asUintN(64, want)) { bad++; console.log(name, got, want); }
             };
             for (const x of edge) for (const y of edge) {
               const a = BigInt(x), b = BigInt(y);
               for (const [name, f] of Object.entries(ops)) check(name, e[name](x, y), both(a, f(a, b)));
               const n = a & 255n, k = b & 255n;
               check('umin8', e.umin8(x, y), n | ((n <= k ? n : k) << 8n));
               check('add64', e.add64(a << 20n, b), (a << 20n) ^ BigInt.asIntN(64, (a << 20n) + b));
               for (const [expected, hit] of [[x, true], [x ^ 5, false]])
                 check('cas', e.cas(x, expected, y), both(a, hit ? b : a) ^ (hit ? 1n << 63n : 0n));
             }
             console.log(bad);";
        let ran = Command::new("node").args(["-e", script]).env("MODULE", dir.join("f.wasm")).output().expect("node");
        assert!(ran.status.success(), "{level}: {}", String::from_utf8_lossy(&ran.stderr));
        let out = String::from_utf8_lossy(&ran.stdout).into_owned();
        assert_eq!(out.lines().last(), Some("0"), "{level}: {out}");
    }
    std::fs::remove_dir_all(&dir).ok();
}
