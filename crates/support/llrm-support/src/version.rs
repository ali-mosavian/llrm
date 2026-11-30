//! `--version` of a binary: the commit it was compiled from and whether that
//! tree had changes.
//!
//! The line is `NAME SHA` with `+dirty` (the tree had changes) and
//! `+incremental` (an incremental build: its instruction counts are not the
//! cost gate's) after it, read by `tools/stamp.py`. It is printed and checked,
//! never hashed into anything the compiler writes.

/// The line `--version` prints.
pub fn line(
    name: &str,
    sha: &str,
    dirty: &str,
    incremental: &str,
) -> String {
    let dirty = if dirty == "1" { "+dirty" } else { "" };
    let incremental = if incremental == "1" { "+incremental" } else { "" };
    format!("{name} {sha}{dirty}{incremental}")
}

/// Prints the line and returns true if the arguments are `--version`.
pub fn asked(
    argv: &[String],
    name: &str,
    sha: &str,
    dirty: &str,
    incremental: &str,
) -> bool {
    let asked = argv.len() == 1 && argv[0] == "--version";
    if asked {
        println!("{}", line(name, sha, dirty, incremental));
    }
    asked
}

/// What `binary --version` says: the name and the commit (`SHA`, with its
/// `+dirty` and `+incremental` marks when it has them). The one reader of the
/// line [`line`] writes.
pub fn read(binary: &std::path::Path) -> Result<(String, String), String> {
    let out = std::process::Command::new(binary)
        .arg("--version")
        .output()
        .map_err(|error| format!("{} does not run: {error}", binary.display()))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut words = text.split_whitespace();
    match (out.status.success(), words.next(), words.next()) {
        (true, Some(name), Some(sha)) => Ok((name.to_owned(), sha.to_owned())),
        _ => Err(format!("{} --version printed {text:?}", binary.display())),
    }
}

/// A test's check that `binary` answers `--version` with `name` and the commit
/// its package was built from (`sha`, the package's `LLRM_BUILD_SHA`). A
/// backend whose llc printed nothing could not be told from another build's in
/// a dist.
pub fn assert_answers(
    binary: &str,
    name: &str,
    sha: &str,
) {
    let (said, found) = read(std::path::Path::new(binary)).unwrap_or_else(|why| panic!("{why}"));
    assert!(said == name && found.starts_with(sha), "{binary} --version: {said} {found}, wanted {name} {sha}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_gives_the_name_and_the_sha_of_the_line() {
        let dir = std::env::temp_dir().join(format!("version_read_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let script = dir.join("llrm-llc");
        std::fs::write(&script, "#!/bin/sh\necho 'llrm-llc abc+dirty'\n").unwrap();
        std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
        assert_eq!(read(&script), Ok(("llrm-llc".to_owned(), "abc+dirty".to_owned())));
        assert!(read(&dir.join("absent")).is_err());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_dirty_tree_shows_in_the_line() {
        assert_eq!(line("llrm-c", "abc", "0", "0"), "llrm-c abc");
        assert_eq!(line("llrm-c", "abc", "1", "0"), "llrm-c abc+dirty");
    }

    /// The object writer ran 13% more instructions in an incremental build of
    /// the same commit (9.5 -> 10.9 Minstr, #5744): the stamp says which.
    #[test]
    fn an_incremental_build_shows_in_the_line() {
        assert_eq!(line("llrm-llc", "abc", "0", "1"), "llrm-llc abc+incremental");
        assert_eq!(line("llrm-llc", "abc", "1", "1"), "llrm-llc abc+dirty+incremental");
    }

    #[test]
    fn only_a_lone_version_flag_asks() {
        assert!(asked(&["--version".to_owned()], "llrm-c", "abc", "0", "0"));
        assert!(!asked(&["--version".to_owned(), "x.c".to_owned()], "llrm-c", "abc", "0", "0"));
    }
}
