//! A missing prerequisite reads as an environment fault, never as a code
//! failure and never as a pass: the first llrm-cc bisect read tests run without
//! `LLRM_LLC` as code failures and routed "never green" rows from them.

#[path = "common/env_fault.rs"]
mod env_fault;

use std::path::Path;

#[test]
fn an_absent_binary_is_an_environment_fault_naming_the_file_and_the_build_command() {
    let report =
        env_fault::require_file(Path::new("/nonexistent/release/llrm-wasm-llc"), "cargo build --workspace --bins")
            .unwrap_err();
    assert!(report.starts_with(env_fault::PREFIX), "{report}");
    assert!(
        report.contains("/nonexistent/release/llrm-wasm-llc") && report.contains("cargo build --workspace --bins"),
        "{report}"
    );
}

#[test]
fn a_present_file_is_no_fault() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    assert!(env_fault::require_file(&manifest, "unused").is_ok());
}

#[test]
fn an_unset_variable_is_an_environment_fault() {
    let report = env_fault::require_var("LLRM_ENV_FAULT_TEST_UNSET_VARIABLE", "export it").unwrap_err();
    assert!(
        report.starts_with(env_fault::PREFIX) && report.contains("LLRM_ENV_FAULT_TEST_UNSET_VARIABLE is not set"),
        "{report}"
    );
}
