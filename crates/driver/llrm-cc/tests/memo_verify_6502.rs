//! A selection `tail` takes from an earlier build of the 6502 compile is the
//! one its selection again gives (`LLRM_MEMO_VERIFY`). The key was the printed
//! function, which renumbers the blocks, and the code's labels keep their ids:
//! `main_b42` taken for a function whose build named it `main_b51` panicked on
//! `frameless` and `fix_unsigned64` at -O2.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

#[test]
fn a_selection_taken_from_an_earlier_build_is_the_one_selecting_again_gives() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    for program in ["frameless", "fix_unsigned64"] {
        let out = scratch::dir(&format!("memo-verify-6502-{program}")).join("a.s");
        std::fs::create_dir_all(out.parent().unwrap()).unwrap();
        let run = tools::cc("6502-sim65")
            .env("LLRM_MEMO_VERIFY", "1")
            .args(["-O2", "-w", "-S", "-o"])
            .arg(&out)
            .arg(root.join("tests/run/c").join(format!("{program}.c")))
            .output()
            .unwrap();
        assert!(run.status.success(), "{program}: {}", String::from_utf8_lossy(&run.stderr));
    }
}
