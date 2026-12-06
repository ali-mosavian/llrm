//! A function greedy refuses is an error of the compile.

/// idioms.c `-O3 -fllrm-vect-very-cheap` and QuickrBasic suggest.c `-O1`:
/// greedy refused a function, the driver printed a line, finished it with the
/// linear scan and exited 0 with an object. `LLRM_ARM64_REFUSE_GREEDY` makes
/// greedy refuse every function, as no input is left that does.
#[test]
fn a_refused_function_fails_the_compile_and_writes_no_object() {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.o"));
    std::fs::write(&input, include_str!("data/very_cheap_sum.ll")).unwrap();
    let llc = |refuse: bool| {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"));
        command.args(["-O2", "-o"]).arg(&output).arg(&input);
        command.env_remove("LLRM_ARM64_REFUSE_GREEDY");
        if refuse {
            command.env("LLRM_ARM64_REFUSE_GREEDY", "1");
        }
        command.output().unwrap()
    };
    let said = llc(false);
    assert!(
        said.status.success() && output.exists(),
        "premise: it compiles: {}",
        String::from_utf8_lossy(&said.stderr)
    );
    std::fs::remove_file(&output).unwrap();
    let said = llc(true);
    let stderr = String::from_utf8_lossy(&said.stderr);
    assert!(!said.status.success(), "exit {:?}: {stderr}", said.status.code());
    assert!(stderr.contains("greedy refused"), "{stderr}");
    assert!(!output.exists(), "an object was written");
}
