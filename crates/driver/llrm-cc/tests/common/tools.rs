//! The tools a test runs: the variable when it is set, else the path
//! toolchain/tool-defaults gives when it exists. A test without one prints one
//! skip line and returns; under `LLRM_GATE` it fails.
#![allow(dead_code, reason = "each test file includes this module; not all of them run every tool")]

#[path = "env_fault.rs"]
mod env_fault;
#[path = "target_dir.rs"]
mod target_dir;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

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

/// `tool(name)`, or `None` after a skip line that says how to set it.
pub fn require(name: &str) -> Option<PathBuf> {
    let found = tool(name);
    if found.is_none() {
        match default(name) {
            Some(path) => skip(name, &format!("set {name}, or build the tool at {}", path.display())),
            None => skip(name, &format!("set {name}")),
        }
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

/// Whether every tool `target` needs is here; a skip line for the first one
/// missing.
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

/// Whether the Open Watcom tree is whole; a skip line when it is not.
pub fn ow() -> bool {
    let present = llrm_cc::ow_present();
    if !present {
        skip("the Open Watcom tree", "run tools/ow-fetch.sh");
    }
    present
}

/// One skip line, or under a gate run (`LLRM_GATE`) an environment fault:
/// libtest captures a passing test's output, so a gate sees no skip line.
pub fn skip(
    missing: &str,
    how: &str,
) {
    if std::env::var_os("LLRM_GATE").is_some() {
        env_fault::fail(env_fault::message(&format!("{missing} is missing"), how));
    }
    eprintln!("skipped {}: {missing} is missing: {how}", std::thread::current().name().unwrap_or("a test"));
}
