//! An llc built from another commit than the tree under test turned six
//! llrm-cc tests red on 2026-11-30 (`value#26 at width 4 has no register`, the
//! pin's register pick, a saved register overwritten): the tests ran a stale
//! `target/debug/llrm-llc` that `cargo test -p llrm-cc` does not rebuild. They
//! now stop with an environment fault naming both commits.

#[path = "common/env_fault.rs"]
mod env_fault;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/stamp.rs"]
mod stamp;
#[path = "common/target_dir.rs"]
mod target_dir;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, MutexGuard};

/// One test at a time: a thread that forks while another holds a stub script
/// open for writing leaves that script "text file busy" for its exec (45 of
/// 200 runs failed).
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

const OLD: &str = "0123456789abcdef0123456789abcdef01234567";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// A directory holding `names`, each a program that prints `<name> <sha>`.
fn backends(
    tag: &str,
    sha: &str,
    names: &[&str],
) -> PathBuf {
    let dir = scratch::dir(&format!("stale_llc_{tag}"));
    fs::create_dir_all(&dir).unwrap();
    for name in names {
        let path = dir.join(name);
        fs::write(&path, format!("#!/bin/sh\necho '{name} {sha}'\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    dir
}

/// This test binary's commit; none outside a git tree, where nothing is
/// compared.
fn own() -> Option<&'static str> {
    Some(stamp::OWN).filter(|sha| *sha != "unknown")
}

#[test]
fn an_llc_built_from_another_commit_is_an_environment_fault_naming_both() {
    let _serial = serial();
    let Some(own) = own() else { return };
    let dir = backends("old", OLD, &["llrm-llc"]);
    let report = stamp::require_beside(&dir.join("llrm-llc"), own).unwrap_err();
    assert!(report.starts_with(env_fault::PREFIX), "{report}");
    assert!(report.contains(OLD) && report.contains(own), "{report}");
    fs::remove_dir_all(dir).ok();
}

#[test]
fn a_backend_beside_a_current_llc_built_from_another_commit_is_a_fault() {
    let _serial = serial();
    let Some(own) = own() else { return };
    let dir = backends("beside", own, &["llrm-llc"]);
    let stale = backends("beside_old", OLD, &["llrm-m68k-llc"]);
    fs::copy(stale.join("llrm-m68k-llc"), dir.join("llrm-m68k-llc")).unwrap();
    let report = stamp::require_beside(&dir.join("llrm-llc"), own).unwrap_err();
    assert!(report.contains("llrm-m68k-llc") && report.contains(OLD), "{report}");
    fs::remove_dir_all(dir).ok();
    fs::remove_dir_all(stale).ok();
}

#[test]
fn an_llc_at_head_passes_with_its_dirty_and_incremental_marks() {
    let _serial = serial();
    let Some(own) = own() else { return };
    let dir = backends("head", &format!("{own}+dirty+incremental"), &["llrm-llc", "llrm-arm64-llc"]);
    assert_eq!(stamp::require_beside(&dir.join("llrm-llc"), own), Ok(()));
    fs::remove_dir_all(dir).ok();
}

/// llrm-cc runs a target's backend from the driver's own directory, whatever
/// `LLRM_LLC` says: a stale `llrm-m68k-llc` beside the driver passed with a
/// fresh `LLRM_LLC` (wasm-3 reported it; the six reds of 2026-11-30).
#[test]
fn a_stale_backend_beside_the_driver_is_a_fault_with_a_fresh_llrm_llc() {
    let _serial = serial();
    let Some(own) = own() else { return };
    let fresh = backends("drv_fresh", own, &["llrm-llc"]);
    let driver_dir = backends("drv_old", OLD, &["llrm-m68k-llc", "llrm-llc"]);
    let driver = driver_dir.join("llrm-cc-bin");
    assert_eq!(stamp::require_beside(&fresh.join("llrm-llc"), own), Ok(()), "premise: LLRM_LLC is fresh");
    let report = stamp::require_driver_backends(&driver, own).unwrap_err();
    assert!(report.starts_with(env_fault::PREFIX), "{report}");
    assert!(report.contains("llrm-m68k-llc") && report.contains(OLD), "{report}");
    fs::remove_dir_all(fresh).ok();
    fs::remove_dir_all(driver_dir).ok();
}

/// The driver's own `llrm-llc` is not run when `LLRM_LLC` is set.
#[test]
fn the_default_llc_beside_the_driver_is_not_compared() {
    let _serial = serial();
    let Some(own) = own() else { return };
    let driver_dir = backends("drv_default", OLD, &["llrm-llc"]);
    assert_eq!(stamp::require_driver_backends(&driver_dir.join("llrm-cc-bin"), own), Ok(()));
    fs::remove_dir_all(driver_dir).ok();
}

/// The helper a test runs the llc through, with a stale backend beside the
/// driver and a fresh `LLRM_LLC`. Run by the next test, in a child.
#[test]
#[ignore = "run by a_stale_backend_beside_the_driver_stops_the_test_that_resolves_it"]
fn resolves_the_llc_beside_a_stale_driver() {
    let dir = std::env::var_os("STALE_DRIVER_DIR").map(PathBuf::from).unwrap();
    let _ = target_dir::resolve(&root(), &dir.join("llrm-cc-bin"));
}

#[test]
fn a_stale_backend_beside_the_driver_stops_the_test_that_resolves_it() {
    let _serial = serial();
    let Some(own) = own() else { return };
    let fresh = backends("drv2_fresh", own, &["llrm-llc"]);
    let driver_dir = backends("drv2_old", OLD, &["llrm-m68k-llc"]);
    let ran = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "resolves_the_llc_beside_a_stale_driver", "--nocapture"])
        .env("LLRM_LLC", fresh.join("llrm-llc"))
        .env("STALE_DRIVER_DIR", &driver_dir)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(!ran.status.success(), "a stale backend beside the driver passed: {said}");
    assert!(said.contains("llrm-m68k-llc") && said.contains(OLD), "{said}");
    fs::remove_dir_all(fresh).ok();
    fs::remove_dir_all(driver_dir).ok();
}

/// The helper a test runs the llc through, under a stale `LLRM_LLC`: it must
/// stop, not hand the stale binary on. Run by the next test, in a child.
#[test]
#[ignore = "run by a_stale_llrm_llc_stops_the_test_that_resolves_it"]
fn resolves_the_llc() {
    let _ = target_dir::llc(&root());
}

#[test]
fn a_stale_llrm_llc_stops_the_test_that_resolves_it() {
    let _serial = serial();
    if own().is_none() {
        return;
    }
    let dir = backends("child", OLD, &["llrm-llc"]);
    let ran = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "resolves_the_llc", "--nocapture"])
        .env("LLRM_LLC", dir.join("llrm-llc"))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stderr);
    assert!(!ran.status.success(), "a stale llc passed: {said}");
    assert!(said.contains(env_fault::PREFIX) && said.contains(OLD), "{said}");
    fs::remove_dir_all(dir).ok();
}
