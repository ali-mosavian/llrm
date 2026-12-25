//! A prerequisite a test needs and the machine lacks (a binary, a variable, a
//! fresh build) is an environment fault, never a code failure: one report for
//! every test, `environment fault: <what is missing>; build it with
//! `<command>``, so a harness reads it apart from a red.

use std::ffi::OsString;
use std::path::Path;

pub const PREFIX: &str = "environment fault:";

#[allow(dead_code, reason = "each test file includes this module; not all of them need a prerequisite")]
pub fn message(
    what: &str,
    build_with: &str,
) -> String {
    format!("{PREFIX} {what}; build it with `{build_with}`")
}

/// The report for `path` when it is not a file.
#[allow(dead_code, reason = "each test file includes this module; not all of them need a prerequisite")]
pub fn require_file(
    path: &Path,
    build_with: &str,
) -> Result<(), String> {
    if path.is_file() { Ok(()) } else { Err(message(&format!("{} is missing", path.display()), build_with)) }
}

/// The value of `name`, or the report that it is not set.
#[allow(dead_code, reason = "each test file includes this module; not all of them need a prerequisite")]
pub fn require_var(
    name: &str,
    build_with: &str,
) -> Result<OsString, String> {
    std::env::var_os(name).ok_or_else(|| message(&format!("{name} is not set"), build_with))
}

/// Stop the test unless each of `tools` answers `--version`.
#[allow(dead_code, reason = "each test file includes this module; not all of them need a prerequisite")]
pub fn require_commands(
    tools: &[&str],
    build_with: &str,
) {
    for tool in tools {
        if !std::process::Command::new(tool).arg("--version").output().is_ok_and(|said| said.status.success()) {
            fail(message(&format!("{tool} is missing"), build_with));
        }
    }
}

/// Stop the test with the report.
#[allow(dead_code, reason = "each test file includes this module; not all of them need a prerequisite")]
pub fn fail(report: String) -> ! {
    panic!("{report}")
}
