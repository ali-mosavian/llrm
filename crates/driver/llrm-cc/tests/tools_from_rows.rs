//! A test's tools come from its row, as llrm-cc checks them. check_modules_*
//! asserted `LLRM_PIN_CLANG` while `x86_32-wat` refuses without
//! `LLRM_CLANG_M16`: with the default clang found, they panicked on the
//! refusal.

#[path = "common/tools.rs"]
mod tools;

#[test]
fn each_row_names_the_clang_llrm_cc_runs_for_it() {
    for (row, clang) in
        [("x86_32-wat", "LLRM_CLANG_M16"), ("m68k-68000", "LLRM_CLANG_M68K"), ("x86_64-linux", "LLRM_PIN_CLANG")]
    {
        assert_eq!(tools::row_tools(row).0.first().map(String::as_str), Some(clang), "{row}");
    }
}

/// Run by `a_gate_run_missing_a_tool_is_red` alone; on its own a skip.
#[test]
fn needs_a_tool_no_host_has() {
    let _ = tools::require("LLRM_TOOL_NO_HOST_HAS");
}

/// A gate run (`LLRM_GATE=1`) of a test missing its tool passed: the skip line
/// went to libtest's capture, which shows a passing test's output to no one.
#[test]
fn a_gate_run_missing_a_tool_is_red() {
    let run = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "needs_a_tool_no_host_has"])
        .env("LLRM_GATE", "1")
        .env_remove("LLRM_TOOL_NO_HOST_HAS")
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&run.stdout);
    assert!(!run.status.success(), "passed under LLRM_GATE:\n{out}");
    assert!(out.contains("environment fault: LLRM_TOOL_NO_HOST_HAS is missing"), "the failure is the gate's fault, naming the tool:\n{out}");
}
