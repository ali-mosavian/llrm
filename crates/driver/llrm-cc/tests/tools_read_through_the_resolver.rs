//! A test reads a tool through `tests/common/tools.rs`: the variable, else the
//! executable on PATH, else an environment fault naming the variable. A direct
//! `std::env::var("LLRM_PIN_CLANG")` skipped the PATH form and the fault, and
//! 137 tests carried their own copy of that lookup. Every variable
//! `toolchain/tool-defaults` names is read in one place; so is `LLRM_LLC`, the
//! llc the gate builds (two copies of its `release/llrm-llc` default found no
//! llc once the runner built elsewhere).

use std::path::{Path, PathBuf};

/// Read through the resolver though no tool-defaults row names them.
const BUILT: [&str; 1] = ["LLRM_LLC"];

fn tool_variables() -> Vec<String> {
    let table = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../toolchain/tool-defaults"))
        .expect("toolchain/tool-defaults reads");
    table
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_whitespace().next().map(str::to_owned))
        .chain(BUILT.map(str::to_owned))
        .collect()
}

/// The lines of `source` that read one of `variables` from the environment.
fn direct_reads(
    source: &str,
    variables: &[String],
) -> Vec<usize> {
    source
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim_start().starts_with("//"))
        .filter(|(_, line)| {
            ["env::var(", "env::var_os(", "env!(", "option_env!("]
                .iter()
                .any(|read| variables.iter().any(|name| line.contains(&format!("{read}\"{name}\""))))
        })
        .map(|(at, _)| at + 1)
        .collect()
}

fn sources(
    dir: &Path,
    out: &mut Vec<PathBuf>,
) {
    for entry in std::fs::read_dir(dir).expect("a directory reads").flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn a_direct_read_of_a_tool_variable_is_found() {
    let variables = vec!["LLRM_PIN_CLANG".to_owned()];
    let source = "let a = 1;\nlet c = std::env::var(\"LLRM_PIN_CLANG\");\n// std::env::var(\"LLRM_PIN_CLANG\")\nlet d = std::env::var_os(\"LLRM_PIN_CLANG\");\n";
    assert_eq!(direct_reads(source, &variables), vec![2, 4]);
}

#[test]
fn a_direct_read_of_the_built_llc_is_found() {
    let variables = tool_variables();
    let source = "let llc = std::env::var_os(\"LLRM_LLC\").unwrap_or_default();\n";
    assert_eq!(direct_reads(source, &variables), vec![1]);
}

#[test]
fn no_test_reads_a_tool_variable_but_the_resolver() {
    let variables = tool_variables();
    assert!(
        variables.contains(&"LLRM_PIN_CLANG".to_owned()) && variables.contains(&"LLRM_LLC".to_owned()),
        "{variables:?}"
    );
    let mut files = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests"), &mut files);
    let found: Vec<String> = files
        .iter()
        .filter(|path| {
            !path.ends_with("common/tools.rs")
                && !path.ends_with("common/target_dir.rs")
                && !path.ends_with("tools_read_through_the_resolver.rs")
        })
        .flat_map(|path| {
            let source = std::fs::read_to_string(path).expect("a source reads");
            direct_reads(&source, &variables)
                .into_iter()
                .map(|at| format!("{}:{at}", path.display()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(found.is_empty(), "read the tool through tools::require / tools::tool: {found:#?}");
}
