//! Linking with the host's `cc` and running the result. A link or a run that
//! fails fails the test: a bad object shows as a failed link. Only a machine
//! with no `cc` is an environment fault.

use std::path::Path;
use std::process::Command;

#[path = "../../crates/driver/llrm-cc/tests/common/env_fault.rs"]
mod env_fault;

/// What the program prints that `inputs` (objects, sources, libraries) link
/// into, in `dir`.
pub fn link_and_run(
    dir: &Path,
    inputs: &[&str],
) -> String {
    link_and_run_by("cc", dir, inputs)
}

/// `link_and_run` by the driver `cc`.
pub fn link_and_run_by(
    cc: &str,
    dir: &Path,
    inputs: &[&str],
) -> String {
    let linked = Command::new(cc)
        .current_dir(dir)
        .args(inputs)
        .args(["-o", "a"])
        .output()
        .unwrap_or_else(|error| env_fault::fail(env_fault::message(&format!("{cc}: {error}"), "apt install gcc")));
    assert!(linked.status.success(), "cannot link: {}", String::from_utf8_lossy(&linked.stderr));
    let ran = Command::new(dir.join("a")).output().unwrap();
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    assert!(ran.status.success(), "{}: {printed}", ran.status);
    printed
}
