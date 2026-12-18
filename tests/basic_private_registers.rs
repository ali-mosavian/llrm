//! m16: a BASIC procedure nothing outside the program calls takes `regparm3`
//! (calling.toml `private_from`): arguments in AX, DX, CX, a LONG back in EAX,
//! no `ret N`. One whose frame the runtime's entry builds keeps BASIC's stack
//! arguments: B$ENRA takes CX and BX and does not keep AX, so the arguments
//! were lost (tests/run/qb/private_registers printed `v 0  10  0`).

use std::process::Command;

/// The lines of `name`'s procedure in `asm`.
fn procedure<'a>(
    asm: &'a str,
    name: &str,
) -> Vec<&'a str> {
    asm.lines()
        .map(str::trim)
        .skip_while(|line| !line.starts_with(&format!("{name} proc")))
        .take_while(|line| !line.starts_with(&format!("{name} endp")))
        .collect()
}

#[test]
fn test_a_private_procedure_takes_registers_and_a_runtime_framed_one_keeps_the_stack() {
    let scratch = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_llrm-qb"))
        .current_dir(scratch.path())
        .arg(format!("{}/tests/run/qb/private_registers.bas", env!("CARGO_MANIFEST_DIR")))
        .args(["--dialect", "qb45", "-Os", "-march=i486", "-m16", "--whole-program", "-fno-inline-functions"])
        .args(["-S", "-o", "a.s"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let asm = std::fs::read_to_string(scratch.path().join("a.s")).unwrap();
    let mix = procedure(&asm, "MIX");
    let show = procedure(&asm, "SHOW");
    assert!(mix.iter().any(|line| line.starts_with("call MIX")), "premise, a recursive call:\n{}", mix.join("\n"));
    assert!(show.iter().any(|line| line.contains("B$ENR")), "premise, a runtime frame:\n{}", show.join("\n"));
    assert!(mix.contains(&"ret") && !mix.iter().any(|line| line.contains("[bp+")), "MIX:\n{}", mix.join("\n"));
    assert!(show.contains(&"retf 6"), "SHOW:\n{}", show.join("\n"));
}
