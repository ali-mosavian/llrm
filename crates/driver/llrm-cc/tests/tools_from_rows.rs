//! A test's tools come from its row, as llrm-cc checks them. check_modules_*
//! asserted `LLRM_PIN_CLANG` while `x86_32-wat` refuses without
//! `LLRM_CLANG_M16`: with the default clang found, they panicked on the
//! refusal.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

#[test]
fn each_row_names_the_clang_llrm_cc_runs_for_it() {
    for (row, clang) in [
        ("x86_32-wat", "LLRM_CLANG_M16"),
        ("m68k-68000", "LLRM_CLANG_M68K"),
        ("6502-sim65", "LLRM_CLANG_M68K"),
        ("x86_64-linux", "LLRM_PIN_CLANG"),
    ] {
        assert_eq!(tools::row_tools(row).0.first().map(String::as_str), Some(clang), "{row}");
    }
}

/// The child of the two tests below: a test that needs a tool no host has,
/// run alone; on its own a pass.
#[test]
fn a_child_missing_its_tool() {
    match std::env::var("LLRM_TOOLS_CHILD").as_deref() {
        Ok("required") => {
            tools::require("LLRM_TOOL_NO_HOST_HAS");
        }
        Ok("pin") => {
            tools::require("LLRM_PIN_CLANG");
        }
        Ok("optional") => {
            assert!(tools::require_in("LLRM_TOOL_NO_HOST_HAS", true).is_none());
        }
        _ => {}
    }
}

fn child(case: &str) -> std::process::Output {
    std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "a_child_missing_its_tool"])
        .env("LLRM_TOOLS_CHILD", case)
        .env_remove("LLRM_TOOL_NO_HOST_HAS")
        .env_remove("LLRM_PIN_CLANG")
        .env("PATH", python_dir())
        .output()
        .unwrap()
}

/// A PATH that holds python3 and nothing else: tools/tool_default.py runs, and
/// no tool of toolchain/tool-defaults is found on it.
fn python_dir() -> std::ffi::OsString {
    let path = std::env::var_os("PATH").unwrap();
    let dir = std::env::split_paths(&path).find(|dir| dir.join("python3").exists()).expect("python3 on PATH");
    static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let call = CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let only = scratch::dir(&format!("python-only-{call}"));
    std::os::unix::fs::symlink(dir.join("python3"), only.join("python3")).unwrap();
    only.into_os_string()
}

/// A required tool missing off a gate passed: the skip line went to libtest's
/// capture, and 247 llrm-cc tests read green on a machine with no tools.
#[test]
fn a_required_tool_missing_is_an_environment_fault_off_a_gate_too() {
    let run = child("required");
    let out = String::from_utf8_lossy(&run.stdout);
    assert!(!run.status.success(), "passed with the tool missing:\n{out}");
    assert!(
        out.contains(&format!("{} LLRM_TOOL_NO_HOST_HAS is missing", tools::env_fault::PREFIX)),
        "the failure names the tool as the machine's fault:\n{out}"
    );
}

/// An optional tool is skipped, and the skip line reaches the runner beside
/// the passing test, which libtest's capture would hide.
#[test]
fn an_optional_tool_missing_prints_its_skip_line_past_the_capture() {
    let run = child("optional");
    let err = String::from_utf8_lossy(&run.stderr);
    assert!(run.status.success(), "{err}");
    assert!(
        err.contains("skipped a_child_missing_its_tool: LLRM_TOOL_NO_HOST_HAS is missing: set LLRM_TOOL_NO_HOST_HAS"),
        "no skip line without --nocapture:\n{err}"
    );
}

/// With the variable unset and the executable not on PATH, a pin-clang test
/// went on with a clang from a path that is one machine's: the fault names the
/// variable and says how to supply it.
#[test]
fn a_tool_on_neither_the_variable_nor_the_path_is_a_fault_naming_both() {
    let run = child("pin");
    let out = String::from_utf8_lossy(&run.stdout);
    assert!(!run.status.success(), "passed with no clang:\n{out}");
    assert!(
        out.contains(&format!("{} LLRM_PIN_CLANG is missing", tools::env_fault::PREFIX))
            && out.contains("put llrm-pin-clang on PATH or set LLRM_PIN_CLANG"),
        "{out}"
    );
}
