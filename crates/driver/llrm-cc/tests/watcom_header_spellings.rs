//! Open Watcom's headers as the releases spell them, on the Watcom rows. Needs
//! the fork's clang (`LLRM_CLANG_M16`) and the Open Watcom tree.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// Open Watcom 2.0's released headers write `__declspec(aborts)`; the pinned
/// tree's say `__declspec(__aborts)`. Only the second was defined, so a program
/// of the first spelling stopped at "expected identifier".
#[test]
fn both_spellings_of_aborts_compile_and_end_the_function() {
    for row in ["x86_16-wat", "x86_32-wat"] {
        if !tools::needs(row) {
            continue;
        }
        let dir = scratch::dir(&format!("llrm-cc-spelling-{row}"));
        let c = dir.join("p.c");
        std::fs::write(
            &c,
            "__declspec(aborts) void stop(void);\n__declspec(__aborts) void halt(void);\n\
             int one(int a) { if (a) stop(); halt(); }\n",
        )
        .unwrap();
        let done = tools::cc(row)
            .env("LLRM_LLC", tools::llc())
            .args(["-O1", "-Werror=return-type", "-c", "-o"])
            .arg(dir.join("p.obj"))
            .arg(&c)
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(done.status.success(), "{row}: {}", String::from_utf8_lossy(&done.stderr));
    }
}
