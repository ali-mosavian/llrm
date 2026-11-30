//! Where cargo put the release binaries: `CARGO_TARGET_DIR` when it is set,
//! else `<root>/target`. The tests named `<root>/target/release/llrm-llc`,
//! which does not exist when the runner builds elsewhere, and every compile in
//! the file failed with "No such file or directory".

#[path = "env_fault.rs"]
mod env_fault;
#[path = "stamp.rs"]
mod stamp;

use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub fn of(root: &Path) -> PathBuf {
    from(root, std::env::var_os("CARGO_TARGET_DIR"))
}

pub fn from(
    root: &Path,
    set: Option<OsString>,
) -> PathBuf {
    set.map(PathBuf::from).unwrap_or_else(|| root.join("target"))
}

/// The llc to run: `LLRM_LLC` when it is set, else the release `llrm-llc` the
/// gate builds. A test that panicked without `LLRM_LLC` failed every batch; an
/// llc, a backend beside it or a backend beside the driver built from another
/// commit is an environment fault.
#[allow(dead_code, reason = "each test file includes this module; not all of them run llc")]
pub fn llc(root: &Path) -> OsString {
    resolve(root, Path::new(env!("CARGO_BIN_EXE_llrm-cc-bin")))
}

#[allow(dead_code, reason = "each test file includes this module; not all of them run llc")]
pub fn resolve(
    root: &Path,
    driver: &Path,
) -> OsString {
    let llc = std::env::var_os("LLRM_LLC").unwrap_or_else(|| of(root).join("release/llrm-llc").into());
    if let Err(report) = stamp::require_beside(Path::new(&llc), stamp::OWN)
        .and_then(|()| stamp::require_driver_backends(driver, stamp::OWN))
    {
        env_fault::fail(report);
    }
    llc
}
