//! The run tests' linker: a bad object once printed `SKIPPED` and passed in ten
//! test files.

mod common;

use common::host_cc::{link_and_run, link_and_run_by};

#[test]
#[should_panic(expected = "cannot link")]
fn an_object_that_does_not_link_fails_the_test() {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("a.o"), "not an object").unwrap();
    link_and_run(scratch.path(), &["a.o"]);
}

#[test]
#[should_panic(expected = "exit status: 3")]
fn a_program_that_exits_nonzero_fails_the_test() {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("a.c"), "int main(void) { return 3; }\n").unwrap();
    link_and_run(scratch.path(), &["a.c"]);
}

#[test]
#[should_panic(expected = "environment fault:")]
fn a_machine_with_no_cc_is_an_environment_fault() {
    let scratch = tempfile::tempdir().unwrap();
    link_and_run_by("llrm-no-such-cc", scratch.path(), &["a.o"]);
}
