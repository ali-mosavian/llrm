//! `memory::operation` is the one classifier of what a load, a store or an
//! atomic does to memory. Private copies matched `Store | Load { volatile }`
//! and missed ordered atomic loads, read-modify-writes and fences
//! (`valuetracking::context`, `scev::expand_iv`, LICM's sink).

/// The predicates that classify an instruction's memory effects.
const PREDICATES: [&str; 10] = [
    "may_have_side_effects",
    "may_write_to_memory",
    "may_read_from_memory",
    "may_read_or_write_memory",
    "may_write",
    "may_read",
    "writes_memory",
    "reads_memory",
    "has_side_effects",
    "side_effects",
];

/// The body of each `fn name` in `text` that is one of [`PREDICATES`], and the
/// line it starts on.
fn predicate_bodies(text: &str) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find("fn ").map(|at| at + from) {
        from = at + 3;
        let rest = &text[from..];
        let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        let preceded = at == 0 || !text.as_bytes()[at - 1].is_ascii_alphanumeric();
        if !preceded || !PREDICATES.contains(&name.as_str()) || !rest[name.len()..].starts_with(['(', '<']) {
            continue;
        }
        let Some(open) = rest.find('{').map(|open| open + from) else { continue };
        let mut depth = 0;
        let close = text[open..]
            .char_indices()
            .find(|&(_, c)| {
                depth += i32::from(c == '{') - i32::from(c == '}');
                depth == 0
            })
            .map_or(text.len(), |(end, _)| open + end + 1);
        found.push((text[..at].lines().count() + 1, &text[open..close]));
    }
    found
}

fn offenders(sources: &[(String, String)]) -> Vec<String> {
    let mut found = Vec::new();
    for (path, text) in sources {
        if path.contains("/tests/") || path.ends_with("_tests.rs") || path.ends_with("llrm-mir/src/memory.rs") {
            continue;
        }
        for (line, body) in predicate_bodies(text) {
            if ["Opcode::Load", "Opcode::Store", "Opcode::Atomic"].iter().any(|opcode| body.contains(opcode)) {
                found.push(format!("{path}:{line}"));
            }
        }
    }
    found
}

fn sources() -> Vec<(String, String)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut found = Vec::new();
    let mut directories = vec![root.clone()];
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(&directory).expect("a directory").flatten() {
            let path = entry.path();
            if path.is_dir() {
                if path.file_name().is_some_and(|name| name != "target") {
                    directories.push(path);
                }
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let relative = path.strip_prefix(&root).unwrap_or(&path).to_string_lossy().into_owned();
                found.push((relative, std::fs::read_to_string(&path).unwrap_or_default()));
            }
        }
    }
    found
}

#[test]
fn no_memory_predicate_outside_memory_rs_matches_load_store_or_atomic_opcodes() {
    let found = offenders(&sources());
    assert!(found.is_empty(), "classify through llrm_mir::memory::operation or of:\n{}", found.join("\n"));
}

/// The scan's premise: it finds a private classifier.
#[test]
fn the_scan_finds_a_predicate_that_matches_a_store() {
    let text = "fn may_write(op: &Opcode) -> bool {\n    matches!(op, Opcode::Store { .. })\n}\nfn other() {}\n";
    assert_eq!(offenders(&[("opt/x/src/a.rs".to_owned(), text.to_owned())]), ["opt/x/src/a.rs:1"]);
    let calls = "fn may_write(op: &Opcode) -> bool {\n    matches!(op, Opcode::Call(_))\n}\n";
    assert!(offenders(&[("opt/x/src/a.rs".to_owned(), calls.to_owned())]).is_empty());
}
