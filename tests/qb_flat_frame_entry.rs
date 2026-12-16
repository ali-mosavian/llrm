//! A flat procedure's frame entry (`call B$ENRA`) leaves the procedure's own
//! register arguments alone.
//!
//! An ON ERROR handler took ERR in EAX (the private convention) and the entry
//! was `mov eax, 0 / call B$ENRA / mov ecx, eax`: it printed `error 0` for
//! `ERROR 11` at -O1, -O2 and -Os. The size now follows the call as a dword and
//! B$ENRA keeps EAX, ECX and EDX.

use std::process::Command;

const SOURCE: &str = "ON ERROR GOTO h\nERROR 11\nPRINT \"done\"\nEND\nh:\nPRINT \"error\"; ERR\nRESUME NEXT\n";

fn listing(level: &str) -> String {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("a.bas"), SOURCE).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_llrm-qb"))
        .current_dir(scratch.path())
        .args(["a.bas", "--dialect", "qb45", "-fqb-runtime=llrm", "-m32", level, "-S", "-o", "a.s"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    std::fs::read_to_string(scratch.path().join("a.s")).unwrap()
}

/// The handler's entry: no register is written before `call B$ENRA`, and the
/// call carries the frame size, so `mov ecx, eax` copies what the caller
/// passed.
#[test]
fn test_a_handlers_register_argument_survives_the_frame_entry_at_every_level() {
    for level in ["-O1", "-O2", "-Os"] {
        let text = listing(level);
        let body = text.split("__main$handler proc near").nth(1).unwrap_or_else(|| panic!("{level}: {text}"));
        let before = body.split("call near ptr B$ENRA").next().unwrap();
        assert!(body.contains("call near ptr B$ENRA\n    db "), "{level}: {text}");
        assert!(
            !before.contains("mov eax") && !before.contains("mov ecx") && !before.contains("mov edx"),
            "{level}: {text}"
        );
    }
}
