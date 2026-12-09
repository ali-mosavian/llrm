use std::path::Path;
use std::process::Command;

/// Every vector value stopped the compile (`a <32 x i16> value` from the
/// pipeline, `aggregate or vector value` at -O0): wasm has no vector register
/// without `simd128`, and the pin halves each vector down to its lanes.
/// Linked and run under node, each lane against JavaScript's arithmetic.
#[test]
fn without_vector_registers_a_vector_is_computed_lane_by_lane() {
    let dir = std::env::temp_dir().join(format!("llrm-wasm-vector-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ir/vector_lowered.ll");
    for level in ["-O0", "-O1", "-O2", "-O3", "-Os"] {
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
             const P = 1024, Q = 2048, R = 3072;
             const view = new DataView(e.memory.buffer);
             let seed = 12345, bad = 0;
             const byte = () => (seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) >>> 24;
             const lanes = (at, count, size, signed) => Array.from({ length: count }, (_, i) =>
               size === 1 ? (signed ? view.getInt8(at + i) : view.getUint8(at + i))
               : size === 2 ? view.getInt16(at + 2 * i, true) : view.getInt32(at + 4 * i, true));
             const check = (name, got, want) => {
               if (got.join() !== want.join()) { bad++; if (bad < 8) console.log(name, got.join(), 'want', want.join()); }
             };
             for (let round = 0; round < 50; round++) {
               for (let i = 0; i < 64; i++) { view.setUint8(P + i, byte()); view.setUint8(Q + i, byte()); view.setUint8(R + i, 0); }
               if (round % 5 === 0) view.setInt32(P, 0, true);
               e.add16(P, Q, R);
               const a16 = lanes(P, 32, 2), b16 = lanes(Q, 32, 2);
               check('add16', lanes(R, 32, 2), a16.map((x, i) => (x + b16[i]) << 16 >> 16));
               const a = lanes(P, 8, 4), b = lanes(Q, 8, 4);
               e.call(P, Q, R);
               check('call', lanes(R, 4, 4), (a[0] === 0 ? b : a.map((x, i) => Math.imul(x, b[i]))).slice(0, 4));
               e.pick(P, Q, R);
               const four = a.slice(0, 4), other = b.slice(0, 4), into = [...four];
               into[2] = other[1];
               const both = [...into, ...other];
               const s = [3, 6, 0, 2].map((i) => both[i]);
               check('pick', lanes(R, 4, 4), s.map((x, i) => x < other[i] ? x : four[i]));
               e.either(P, Q, R);
               check('either', lanes(R, 4, 4), (a[0] < b[0] ? a : b).slice(0, 4));
               check('one', [view.getInt32(R + 16, true)], [(b[0] + b[0]) | 0]);
               e.odd(P, Q, R);
               check('odd', lanes(R, 3, 4), [0, 1, 2].map((i) => (a[i] - b[i]) | 0));
               e.convert(P, Q, R);
               const sa = lanes(P, 4, 1, true), zb = lanes(Q, 4, 1, false);
               check('convert', lanes(R, 4, 4), sa.map((x, i) => 2 * (x + zb[i])));
               const at = round % 4, x = lanes(Q, 1, 4)[0];
               const put = (from, i, value) => from.map((old, j) => j === i ? value : old);
               e.put(P, R, at, x);
               check('put4', lanes(R, 4, 4), put(a.slice(0, 4), at, x));
               check('put16', lanes(R + 16, 16, 1, false), put(lanes(P, 16, 1, false), 5 * at, x & 255));
               check('put3', lanes(R + 32, 3, 4), put(a.slice(0, 3), at % 3, x));
               check('put1', lanes(R + 48, 8, 2), put(lanes(P, 8, 2).map((v) => v < 0 ? 1 : 0), at, x & 1));
               e.reduce(P, Q, R);
               check('reduce', lanes(R, 1, 4), [a.reduce((x, y) => (x + y) | 0, 0)]);
             }
             console.log(bad);";
        let ran = Command::new("node").args(["-e", script]).env("MODULE", dir.join("f.wasm")).output().expect("node");
        assert!(ran.status.success(), "{level}: {}", String::from_utf8_lossy(&ran.stderr));
        let out = String::from_utf8_lossy(&ran.stdout).into_owned();
        assert_eq!(out.lines().last(), Some("0"), "{level}: {out}");
    }
    std::fs::remove_dir_all(&dir).ok();
}
