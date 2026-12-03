//! Scratch dirs come from `scratch::dir`. A dir named by the pid alone was
//! shared by every test of one binary: two that picked one name raced, one
//! removing the dir while the other wrote into it.

#[path = "common/scratch.rs"]
mod scratch;

use std::path::{Path, PathBuf};

fn sources(
    dir: &Path,
    out: &mut Vec<PathBuf>,
) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn no_test_names_a_scratch_dir_by_pid() {
    // split so this file does not match itself
    let needles = [concat!("process::", "id()"), concat!("temp_", "dir()")];
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut files = Vec::new();
    sources(&tests, &mut files);
    files.sort();
    let mut hits = Vec::new();
    for file in files {
        let rel = file.strip_prefix(&tests).unwrap();
        if rel == Path::new("common/scratch.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap();
        for (n, line) in text.lines().enumerate() {
            if needles.iter().any(|needle| line.contains(needle)) {
                hits.push(format!("{}:{}", rel.display(), n + 1));
            }
        }
    }
    assert!(hits.is_empty(), "{} pid-named scratch sites, use scratch::dir:\n{}", hits.len(), hits.join("\n"));
}

/// Eight threads asking for one tag at once got one dir: each wiped the
/// others' files.
#[test]
fn parallel_calls_with_one_tag_get_distinct_dirs() {
    let start = std::sync::Barrier::new(8);
    let dirs: Vec<PathBuf> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..8)
            .map(|t| {
                let start = &start;
                s.spawn(move || {
                    start.wait();
                    let dir = scratch::dir("same");
                    let file = dir.join(format!("thread-{t}"));
                    std::fs::write(&file, t.to_string()).unwrap();
                    assert_eq!(std::fs::read_to_string(&file).unwrap(), t.to_string());
                    dir
                })
            })
            .collect();
        threads.into_iter().map(|t| t.join().unwrap()).collect()
    });
    let distinct: llrm_support::hash::HashSet<_> = dirs.iter().collect();
    assert_eq!(distinct.len(), 8, "{dirs:?}");
}
