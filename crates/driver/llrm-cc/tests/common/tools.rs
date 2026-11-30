//! The tools a test runs: the variable when it is set, else the path
//! toolchain/tool-defaults gives when it exists. A tool the test needs and the
//! machine lacks is an environment fault, on or off a gate; only a tool listed
//! in `OPTIONAL` is skipped, and its skip line bypasses libtest's capture so
//! a runner sees it beside a passing test.
#![allow(dead_code, reason = "each test file includes this module; not all of them run every tool")]

#[path = "env_fault.rs"]
mod env_fault;
#[path = "target_dir.rs"]
mod target_dir;

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The tools a test may run without; any other tool a row names is required.
const OPTIONAL: &[&str] = &[];

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

pub fn llc() -> OsString {
    target_dir::llc(&root())
}

pub fn tool(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from).or_else(|| default(name).filter(|path| path.exists()))
}

fn default(name: &str) -> Option<PathBuf> {
    let out = Command::new("python3").arg(root().join("tools/tool_default.py")).arg(name).output().ok()?;
    let path = String::from_utf8(out.stdout).ok()?;
    Some(path.trim()).filter(|path| !path.is_empty()).map(PathBuf::from)
}

/// `tool(name)`; when it is missing, an environment fault, or for an
/// `OPTIONAL` tool `None` after a skip line.
pub fn require(name: &str) -> Option<PathBuf> {
    require_in(name, OPTIONAL)
}

/// `require` with the optional tools named by the caller.
pub fn require_in(
    name: &str,
    optional: &[&str],
) -> Option<PathBuf> {
    let found = tool(name);
    if found.is_none() {
        let how = match default(name) {
            Some(path) => format!("set {name}, or build the tool at {}", path.display()),
            None => format!("set {name}"),
        };
        absent(&format!("{name} is missing"), &how, optional.contains(&name));
    }
    found
}

/// The variables `target`'s row names a tool by, and whether it needs the Open
/// Watcom tree: what llrm-cc checks before it runs.
pub fn row_tools(target: &str) -> (Vec<String>, bool) {
    let table = llrm_cc::targets_for(include_str!("../../targets.toml"), target).unwrap();
    let Some(row) = table.values().find(|row| table.len() == 1 || row.triple == target).or(table.get(target)) else {
        return (Vec::new(), false);
    };
    let words = || row.clang.iter().chain(&row.llc);
    let placeholders = words().filter_map(|word| Some(word.split("{env:").nth(1)?.split('}').next()?.to_owned()));
    let clang = row.clang_env.clone().unwrap_or_else(|| "LLRM_PIN_CLANG".into());
    (std::iter::once(clang).chain(placeholders).collect(), words().any(|word| word.contains("{ow}")))
}

/// Whether every tool `target` needs is here; a fault for the first required
/// one missing.
pub fn needs(target: &str) -> bool {
    let (names, ow_tree) = row_tools(target);
    names.iter().all(|name| require(name).is_some()) && (!ow_tree || ow())
}

/// llrm-cc for `target`, given the tools its row names.
pub fn cc(target: &str) -> Command {
    let mut cc = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"));
    cc.env("LLRM_CC_TARGET", target);
    for name in row_tools(target).0 {
        if let Some(path) = tool(&name) {
            cc.env(name, path);
        }
    }
    cc
}

/// Whether the Open Watcom tree is whole; an environment fault when it is not.
pub fn ow() -> bool {
    let present = llrm_cc::ow_present();
    if !present {
        absent("the Open Watcom tree is missing", "tools/ow-fetch.sh", false);
    }
    present
}

/// A required thing the machine lacks (a built binary, an installed tool): an
/// environment fault.
pub fn missing(
    what: &str,
    how: &str,
) {
    fault(&format!("{what} is missing"), how);
}

/// An environment fault: what is wrong with the machine, and how to mend it.
pub fn fault(
    what: &str,
    how: &str,
) {
    absent(what, how, false);
}

/// An environment fault, or when `optional` one skip line on the raw stderr:
/// `eprintln!` goes to libtest's capture, which shows a passing test's output
/// to no one.
fn absent(
    what: &str,
    how: &str,
    optional: bool,
) {
    if !optional {
        env_fault::fail(env_fault::message(what, how));
    }
    let name = std::thread::current().name().unwrap_or("a test").to_owned();
    let _ = writeln!(std::io::stderr(), "skipped {name}: {what}: {how}");
}
