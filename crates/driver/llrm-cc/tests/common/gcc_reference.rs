//! Runs functions built by llrm-cc and by gcc under one gcc-built `main` and
//! compares what each prints, at -O1, -O2 and -Os.

use std::path::Path;
use std::process::Command;

use super::{scratch, tools};

/// The x86 rows a host gcc links: target, its flags, gcc's mode.
pub const X86: [(&str, &[&str], &str); 2] =
    [("x86_32-linux", &["-march=i486", "-mabi=sysv"], "-m32"), ("x86_64-linux", &[], "-m64")];

/// `source` built by gcc and by llrm-cc with `flags` (both compilers), each
/// linked with `main` (built with `defines`) and `-lm`, prints the same.
pub fn runs_as_gccs_build(
    name: &str,
    source: &str,
    main: &str,
    flags: &[&str],
    defines: &[&str],
) {
    for (target, target_flags, gcc_mode) in X86 {
        if !tools::needs(target) {
            continue;
        }
        let dir = scratch::dir(&format!("{name}-{target}{}", flags.join("")));
        std::fs::write(dir.join("f.c"), source).unwrap();
        std::fs::write(dir.join("main.c"), main).unwrap();
        let run = |object: &Path| {
            let exe = object.with_extension("out");
            let linked = Command::new("gcc")
                .args([gcc_mode, "-static", "-no-pie", "-o"])
                .arg(&exe)
                .arg(object)
                .arg(dir.join("main.c"))
                .args(defines)
                .arg("-lm")
                .output()
                .unwrap();
            assert!(linked.status.success(), "{target}: {}", String::from_utf8_lossy(&linked.stderr));
            String::from_utf8_lossy(&Command::new(&exe).output().unwrap().stdout).into_owned()
        };
        let reference = dir.join("gcc.o");
        let built = Command::new("gcc")
            .args([gcc_mode, "-O2", "-c"])
            .args(flags)
            .arg("-o")
            .arg(&reference)
            .arg(dir.join("f.c"))
            .output()
            .unwrap();
        assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
        let expected = run(&reference);
        for level in ["-O1", "-O2", "-Os"] {
            let object = dir.join(format!("f{level}.o"));
            let made = tools::cc(target)
                .env("LLRM_LLC", tools::llc())
                .args([level, "-w", "-c", "-o"])
                .arg(&object)
                .args(target_flags)
                .args(flags)
                .arg(dir.join("f.c"))
                .output()
                .unwrap();
            assert!(made.status.success(), "{target} {level} {flags:?}: {}", String::from_utf8_lossy(&made.stderr));
            assert_eq!(run(&object), expected, "{target} {level} {flags:?}");
        }
    }
}
