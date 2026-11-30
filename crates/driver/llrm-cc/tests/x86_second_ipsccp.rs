//! SD443's second IPSCCP folds `@check_locals.y` and `@src` into `lr1`, whose
//! address `check_locals` took until inlining made its call direct; with one
//! IPSCCP (the pin's) the arguments stay and `memory_expansion` is 1332 B
//! bigger at m32 -O2; m64 loses them too (-3281 B of text). The
//! positive control of the SD443 A/B: the bench corpus never reached the pass.
//! Needs the Open Watcom tree (tools/ow-fetch.sh) and `LLRM_PIN_CLANG`.

#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

/// The interprocedural stage of `second_ipsccp.c` at -O2 for `target`.
fn stage(
    target: &str,
    flag: &str,
) -> Option<String> {
    if !tools::ow() {
        return None;
    }
    let pin_clang = tools::require("LLRM_PIN_CLANG")?;
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("x86-ipsccp-{target}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/second_ipsccp.c");
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_PIN_CLANG", &pin_clang)
        .env("LLRM_CC_TARGET", target)
        .args([flag, "-O2", "-w", "-c", "-o"])
        .arg(dir.join("d.o"))
        .arg(source)
        .arg("--dump")
        .arg(dir.join("stages"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let stage = std::fs::read_dir(dir.join("stages"))
        .unwrap()
        .map(|one| one.unwrap().path())
        .find(|path| path.file_name().unwrap().to_string_lossy().ends_with("-interprocedural.ll"))
        .expect("no interprocedural stage dumped");
    Some(std::fs::read_to_string(stage).unwrap())
}

#[test]
fn a_function_called_with_constants_after_inlining_loses_its_parameters_at_m32() {
    let Some(ir) = stage("x86_32-linux", "-m32") else { return };
    assert!(
        ir.contains("@lr1()"),
        "lr1 kept its parameters:\n{}",
        ir.lines().filter(|line| line.contains("@lr1(")).collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn a_function_called_with_constants_after_inlining_loses_its_parameters_at_m64() {
    let Some(ir) = stage("x86_64-linux", "-m64") else { return };
    assert!(
        ir.contains("@lr1()"),
        "lr1 kept its parameters:\n{}",
        ir.lines().filter(|line| line.contains("@lr1(")).collect::<Vec<_>>().join("\n")
    );
}
