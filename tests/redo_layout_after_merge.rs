//! The layout is made again after the tail merge changes the blocks
//! (`MachineBlockPlacement::runOnMachineFunction`).

mod common;

/// bench/queens at -Os m32: the merged `mov ebp, edi` left the loop's latch as
/// `je Exit / jmp Top`, a branch not taken and a jump every trip. Since #10479
/// -Os placement is priced by size, so the latch may be `jne Top / jmp Exit`
/// with the exit block placed early; the property is the size: `place` stays at
/// 52 instructions (the pin's llc makes 58 of the same IR, which carries
/// `optsize`: d1106deb71cc, `-O2`, `-mcpu=i486`). At -O1 and -O2 ours has one
/// `jne / jmp` pair where the pin has none: row M32-LATCH-JMP in
/// `docs/working/above-main-rows.md`.
#[test]
fn test_a_loop_latch_after_a_tail_merge_stays_the_size_it_was() {
    let source = format!("{}/bench/queens/queens.c", env!("CARGO_MANIFEST_DIR"));
    let scratch = tempfile::tempdir().unwrap();
    let output = common::cc::llrm_c()
        .current_dir(scratch.path())
        .args(["-Os", "-m32", "-mabi=sysv", "-march=i486", "-S", "-o", "a.s", &source])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let text = std::fs::read_to_string(scratch.path().join("a.s")).unwrap();
    let place = text.split("_place proc").nth(1).and_then(|rest| rest.split("_place endp").next()).unwrap();
    let instructions = place
        .lines()
        .skip(1)
        .filter(|line| {
            line.starts_with(|c: char| c == ' ' || c == '\t')
                && line.trim_start().starts_with(|c: char| c.is_ascii_lowercase())
        })
        .count();
    assert!(instructions <= 52, "{instructions} instructions: {text}");
}

/// The runtime of examples/channels.nib at -m32 -O2 with `LLRM_VERIFY=1`: the
/// layout made again kept the table of frequencies of the merged body, and the
/// verifier stopped `@N$BRES` ("block 0x2 runs 1.000 times, its predecessors
/// 0.383"), so channels did not build in the behavioural tier.
#[test]
fn test_the_layout_made_again_after_a_tail_merge_leaves_a_table_that_verifies() {
    let root = env!("CARGO_MANIFEST_DIR");
    let scratch = tempfile::tempdir().unwrap();
    let nib = |args: &[&str]| {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_llrm-nib"))
            .current_dir(scratch.path())
            .env("LLRM_VERIFY", "1")
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    };
    nib(&[&format!("{root}/examples/channels.nib"), "-m32", "-O2", "--procedure-segments", "-o", "program.obj"]);
    let runtime = format!("{root}/crates/frontends/nib/src/runtime/runtime.nib");
    nib(&[
        &runtime,
        "-m32",
        "-O2",
        "--procedure-segments",
        "-Wno-target-width",
        "--used-by",
        "program.obj",
        "-o",
        "runtime.obj",
    ]);
}
