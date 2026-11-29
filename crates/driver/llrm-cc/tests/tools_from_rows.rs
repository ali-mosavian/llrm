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
