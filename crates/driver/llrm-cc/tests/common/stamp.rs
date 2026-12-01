//! A binary built from another commit than this test binary is an environment
//! fault, never a red: the six llrm-cc reds of 2026-11-30 were
//! `cargo test -p llrm-cc` run against an `llrm-llc` (and an `llrm-m68k-llc`)
//! it does not rebuild, built from another commit.
//!
//! Limit: the stamp names the commit, not the tree; a binary built from a
//! dirty tree at the same commit passes (only the sha is compared).
#![allow(dead_code, reason = "each test file includes this module; not all of them run an llc")]

#[path = "env_fault.rs"]
mod env_fault;

use std::path::{Path, PathBuf};

pub const BUILD_WITH: &str = "cargo build --workspace --bins";

/// The commit this test binary was built from (llrm-cc's `build.rs` stamp).
pub const OWN: &str = env!("LLRM_BUILD_SHA");

/// The report for `binary` when its `--version` is not `own`'s commit.
pub fn require_at(
    binary: &Path,
    own: &str,
) -> Result<(), String> {
    let (_, built) = llrm_support::version::read(binary).map_err(|why| env_fault::message(&why, BUILD_WITH))?;
    let sha = built.split('+').next().unwrap_or_default();
    if sha == own {
        return Ok(());
    }
    Err(env_fault::message(&format!("{} is built from {sha}, this test from {own}", binary.display()), BUILD_WITH))
}

/// `llc` and the backends beside it (`llrm-*-llc`), each built from `own`.
/// Outside a git tree (`own` is `unknown`) there is nothing to compare.
pub fn require_beside(
    llc: &Path,
    own: &str,
) -> Result<(), String> {
    if own == "unknown" {
        return Ok(());
    }
    require_at(llc, own)?;
    require_backends_beside(llc, own, "")
}

/// The backends beside the driver the test runs. `LLRM_LLC` names only the
/// default llc; llrm-cc runs every other target's `llrm-*-llc` from its own
/// directory, so a stale `llrm-m68k-llc` there passed beside a fresh
/// `LLRM_LLC`.
pub fn require_driver_backends(
    driver: &Path,
    own: &str,
) -> Result<(), String> {
    if own == "unknown" {
        return Ok(());
    }
    require_backends_beside(driver, own, "llrm-llc")
}

/// Not `skip`: the default llc, which `LLRM_LLC` replaces for the driver.
fn require_backends_beside(
    program: &Path,
    own: &str,
    skip: &str,
) -> Result<(), String> {
    let Some(dir) = program.parent().filter(|dir| dir.is_dir()) else { return Ok(()) };
    let mut beside: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
            name != skip && name.starts_with("llrm-") && name.ends_with("-llc") && path.is_file()
        })
        .collect();
    beside.sort();
    beside.iter().try_for_each(|path| require_at(path, own))
}
