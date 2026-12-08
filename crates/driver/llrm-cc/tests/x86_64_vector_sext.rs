//! x86-64: a vector sign extension shifted after every width it passed
//! through (`psraw`, then `psrad`), where the pin unpacks to the result's
//! width and shifts once, and takes a 64-bit lane's high half from `pcmpgtd`.
//! rep_count -O2, whose byte sums into `long` extend four times each, was
//! 11,282 B against the pin `llc`'s 7,474 B on the same IR.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn a_vector_sign_extension_shifts_once_as_the_pin_does() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    let dir = scratch::dir("vector-sext");
    let compile = |output: &Path, flags: &[&str]| {
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", tools::llc())
            .args(["-m64", "-O2", "-w"])
            .args(flags)
            .arg("-o")
            .arg(output)
            .arg(here.join("vector_sext.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    };
    let program = dir.join("a.out");
    compile(&program, &[]);
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), std::fs::read_to_string(here.join("vector_sext.out")).unwrap());

    let listing = dir.join("a.s");
    compile(&listing, &["-S"]);
    let text = std::fs::read_to_string(&listing).unwrap();
    // (function, psraw, psrad, pcmpgtd): pin clang d1106deb71cc, -O2 -S.
    // `i_to_l` compares once for both halves; the pin splits first and
    // compares twice.
    for (function, words, dwords, signs) in [
        ("c_to_s", 2, 0, 0),
        ("c_to_i", 0, 4, 0),
        ("c_to_l", 0, 4, 4),
        ("s_to_i", 0, 2, 0),
        ("s_to_l", 0, 2, 2),
        ("i_to_l", 0, 0, 1),
    ] {
        let body: Vec<&str> = text
            .lines()
            .skip_while(|line| *line != format!("{function} proc near"))
            .take_while(|line| !line.ends_with("endp"))
            .collect();
        assert!(!body.is_empty(), "{function}:\n{text}");
        let count =
            |mnemonic: &str| body.iter().filter(|line| line.split_whitespace().next() == Some(mnemonic)).count();
        assert_eq!((count("psraw"), count("psrad"), count("pcmpgtd")), (words, dwords, signs), "{function}: {body:#?}");
    }
}
