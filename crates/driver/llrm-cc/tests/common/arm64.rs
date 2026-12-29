//! What an arm64 Linux program is linked against, for a test that runs one
//! under qemu-aarch64.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// The root holding the cross packages, which
/// tools/targets/build-arm64-sysroot.sh of the tree `root` unpacks. Not the
/// caller's `LLRM_ARM64_SYSROOT`: a machine may name a directory that has the
/// headers and not the libraries where the link looks for them.
pub fn sysroot(root: &Path) -> PathBuf {
    static MADE: OnceLock<PathBuf> = OnceLock::new();
    MADE.get_or_init(|| {
        for tool in ["ld.lld", "qemu-aarch64"] {
            let found = Command::new("which").arg(tool).output().is_ok_and(|out| out.status.success());
            assert!(found, "an arm64 Linux run needs `{tool}` on the PATH");
        }
        let made = Command::new(root.join("tools/targets/build-arm64-sysroot.sh"))
            .output()
            .expect("tools/targets/build-arm64-sysroot.sh runs");
        assert!(made.status.success(), "no arm64 sysroot: {}", String::from_utf8_lossy(&made.stderr));
        PathBuf::from(String::from_utf8_lossy(&made.stdout).trim())
    })
    .clone()
}
