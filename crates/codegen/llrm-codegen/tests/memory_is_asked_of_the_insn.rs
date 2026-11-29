//! Whether a machine instruction reads or writes memory is `Insn::may_load` /
//! `Insn::may_store` (`MCInstrDesc::mayLoad`/`mayStore`), and an operand's
//! shape is `Semantics::names_a_cell` / `writes_a_cell` / `has_a_cell`. A pass
//! that looked for a `Loc::Mem` operand itself missed what a target declares
//! elsewhere: an m68k load is an operation on its address register, so the
//! shared `MachineCSE` made two loads of `*p` across a store to it one, and an
//! arm64 `STR` names its cell as a source, so `MachineSink` moved it.

fn sources(
    dir: &std::path::Path,
    out: &mut Vec<std::path::PathBuf>,
) {
    for entry in std::fs::read_dir(dir).expect("a directory reads").flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "tests") {
                sources(&path, out);
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") && !path.to_string_lossy().ends_with("_tests.rs") {
            out.push(path);
        }
    }
}

#[test]
fn no_machine_pass_looks_for_a_memory_operand_itself() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    sources(&crates.join("codegen/llrm-codegen/src"), &mut files);
    sources(&crates.join("backend"), &mut files);
    sources(&crates.join("target"), &mut files);
    // instruction selection: operands before there is an instruction to ask
    let selection = std::path::Path::new("llrm-x86/src/select.rs");
    // `.any(|place| matches!(place, Loc::Mem(_)))`
    let own_test = regex::Regex::new(r"\.any\(\|[^|]*\|\s*matches!\([^,]+,\s*[\w:]*Loc::Mem\(_\)\)\)").unwrap();
    let found: Vec<String> = files
        .iter()
        .filter(|path| !path.ends_with(selection))
        .flat_map(|path| {
            std::fs::read_to_string(path)
                .expect("a source reads")
                .lines()
                .enumerate()
                .filter(|(_, line)| !line.trim_start().starts_with("//") && own_test.is_match(line))
                .map(|(at, _)| format!("{}:{}", path.display(), at + 1))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(found.is_empty(), "ask Insn::may_load/may_store or Semantics::names_a_cell/writes_a_cell: {found:#?}");
}
