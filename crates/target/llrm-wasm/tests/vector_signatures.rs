use std::path::Path;
use std::process::Command;

/// A vector crosses a call a lane to a parameter, and comes back through a
/// pointer when it is more than one: an object built here links with one built
/// by the pin only if the signatures agree. Expected lines:
/// `llc -O2 tests/ir/vector_signatures.ll` of the pin (d1106deb71cc, wasm32).
/// `<1 x i32>` was refused (`vector with no register class`).
#[test]
fn a_vector_signature_is_the_pins() {
    let ir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/ir/vector_signatures.ll");
    let made = Command::new(env!("CARGO_BIN_EXE_llrm-wasm-llc"))
        .args(["-O2", "-S", "-o", "-"])
        .arg(&ir)
        .output()
        .expect("llrm-wasm-llc");
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let text = String::from_utf8_lossy(&made.stdout).into_owned();
    let said: Vec<String> = text
        .lines()
        .filter(|line| line.trim_start().starts_with(".functype"))
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    let lanes = |count: usize| vec!["i32"; count].join(", ");
    for expected in [
        format!(".functype a ({}) -> ()", lanes(33)),
        ".functype b (i32, f32, f32, f32, f32, i32) -> ()".to_owned(),
        format!(".functype c ({}) -> ()", lanes(4)),
        format!(".functype d ({}) -> ()", lanes(5)),
        ".functype e (i32, i64, i64, f64, f64) -> ()".to_owned(),
        ".functype f (i32) -> (i32)".to_owned(),
        format!(".functype g ({}) -> ()", lanes(9)),
    ] {
        assert!(said.contains(&expected), "{expected}\n{said:#?}");
    }
}
