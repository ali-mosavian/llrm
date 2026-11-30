//! The tools a test runs: the variable when it is set, else the executable
//! toolchain/tool-defaults names on PATH. A tool the test needs and the machine
//! lacks is an environment fault, on or off a gate; only a tool that file marks
//! optional is skipped, and its skip line bypasses libtest's capture so a
//! runner sees it beside a passing test.
#![allow(dead_code, reason = "each test file includes this module; not all of them run every tool")]

#[path = "env_fault.rs"]
pub mod env_fault;
#[path = "target_dir.rs"]
mod target_dir;

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

pub fn llc() -> OsString {
    target_dir::llc(&root())
}

pub fn tool(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).map(PathBuf::from).or_else(|| on_path(name))
}

/// What tools/tool_default.py says of `name`: its first stdout line when it
/// exits 0.
fn tool_default(args: &[&str]) -> Option<String> {
    let out = Command::new("python3").arg(root().join("tools/tool_default.py")).args(args).output().ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    out.status.success().then(|| text.trim().to_owned())
}

fn on_path(name: &str) -> Option<PathBuf> {
    tool_default(&[name]).filter(|path| !path.is_empty()).map(PathBuf::from)
}

/// `tool(name)`; when it is missing, an environment fault, or for a tool
/// toolchain/tool-defaults marks optional `None` after a skip line.
pub fn require(name: &str) -> Option<PathBuf> {
    require_in(name, tool_default(&["--optional", name]).is_some())
}

/// `require` with the tool's optionality given.
pub fn require_in(
    name: &str,
    optional: bool,
) -> Option<PathBuf> {
    let found = tool(name);
    if found.is_none() {
        let how = tool_default(&["--hint", name]).unwrap_or_else(|| format!("set {name}"));
        absent(&format!("{name} is missing"), &how, optional);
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

/// llrm-cc for `target`, given the tools its row names; one missing is a fault.
pub fn cc(target: &str) -> Command {
    let mut cc = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"));
    cc.env("LLRM_CC_TARGET", target);
    for name in row_tools(target).0 {
        if let Some(path) = require(&name) {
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

/// An environment fault, reporting what is wrong with the machine and how to
/// mend it.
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
