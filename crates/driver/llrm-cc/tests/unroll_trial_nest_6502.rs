//! A trial compile (DEVIATE UNROLL-TRIAL) unrolls a whole nest in one run and
//! keeps the order it was tuned on: handed to the loop pass manager's worklist
//! (the loops an unroll made run the chain before the loops waiting) the trial
//! left rotate_small's 3 x 16 nest rolled at -O2: 766 B and 74,626 clocks
//! where the nest folds to 80 B and 693.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

#[test]
fn a_trial_unrolls_a_nest_of_known_trips_whole_at_6502_o2() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let out = scratch::dir("unroll-trial-nest-6502").join("a.s");
    std::fs::create_dir_all(out.parent().unwrap()).unwrap();
    let run = tools::cc("6502-sim65")
        .args(["-O2", "-w", "-S", "-o"])
        .arg(&out)
        .arg(root.join("tests/run/c/rotate_small.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(&out).unwrap();
    let lines = text.lines().count();
    assert!(lines < 150, "{lines} lines of assembly: the nest stayed rolled (423 lines)\n{text}");
    assert!(!text.contains("__lshrqi3"), "a shift helper is still called\n{text}");
}
