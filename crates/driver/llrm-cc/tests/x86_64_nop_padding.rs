//! x86-64 alignment padding is the pin's single long nop. Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// The pin's x86-64 pads of up to 15 bytes are one nop (`TuningFast15ByteNOP`:
/// up to five `0x66` prefixes on the 10-byte form); ours stopped at 10 bytes,
/// so a 14-byte pad before the loop of `rectwo` -O1 was two nops, both executed
/// on every call: 1,826,340 instructions against the pin's 1,777,720.
#[test]
fn a_loop_pad_over_ten_bytes_is_one_nop_on_m64() {
    let dir = scratch::dir("nop-padding");
    let source = dir.join("r.c");
    std::fs::write(
        &source,
        "static long paths(int n, int m)\n{\n    if (n == 0 || m == 0) return 1;\n    return paths(n - 1, m) + paths(n, m - 1);\n}\nlong bench(int n)\n{\n    return paths(n, n);\n}\n",
    )
    .unwrap();
    let object = dir.join("r.o");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-m64", "-O1", "-w", "-c", "-o"])
        .arg(&object)
        .arg(&source)
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let bytes = std::fs::read(&object).unwrap();
    // The 10-byte nop with its prefixes: at least three of them, 13 bytes or
    // more.
    let long_nop = [0x66, 0x66, 0x66, 0x2e, 0x0f, 0x1f, 0x84];
    assert!(
        bytes.windows(long_nop.len()).any(|window| window == long_nop),
        "no nop of 13 bytes or more: the pad before the loop is two instructions"
    );
}
