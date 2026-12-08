//! clang's `-f[no-]vectorize` reached clang alone: the vectorizer, which is
//! the backend's, widened loops under `-fno-vectorize`, and left them scalar
//! under `-O1 -fvectorize`, where the pin widens.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn the_vectorize_switch_decides_whether_a_loop_is_widened() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/add_seven.c");
    let cases: &[(&[&str], bool)] = &[
        (&["-O2"], true),
        (&["-O2", "-fno-vectorize"], false),
        (&["-O2", "-fno-tree-loop-vectorize"], false),
        (&["-O1"], false),
        (&["-O1", "-fvectorize"], true),
    ];
    for &(flags, widened) in cases {
        let listing = scratch::dir("vectorize-switch").join("a.s");
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", tools::llc())
            .args(["-m64", "-w", "-fno-unroll-loops", "-S", "-o"])
            .arg(&listing)
            .args(flags)
            .arg(&source)
            .output()
            .unwrap();
        assert!(run.status.success(), "{flags:?}: {}", String::from_utf8_lossy(&run.stderr));
        let text = std::fs::read_to_string(&listing).unwrap();
        assert_eq!(text.contains("paddd"), widened, "{flags:?}\n{text}");
    }
}
