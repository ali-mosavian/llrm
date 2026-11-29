//! A reserved call area is the frame's lowest bytes. A frame that pushes its
//! registers after the locals' `sub` (inline asm keeps it from being laid out
//! registers first) stored each call's argument at [esp] over the last saved
//! register: `caller`'s values came back wrong (m64 27 for 7535 at -O1, -O2
//! and -Os). `tests/run/c/call_area_below_saved.c`, compiled for both x86
//! targets, linked with a `report` that prints and run on the host.

#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::Path;
use std::process::Command;

#[test]
fn test_call_arguments_stored_from_sp_leave_the_saved_registers_whole() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let source = root.join("tests/run/c/call_area_below_saved.c");
    let expected = std::fs::read_to_string(root.join("tests/run/c/call_area_below_saved.out")).unwrap();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("call-area-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let report = dir.join("report.c");
    std::fs::write(&report, "#include <stdio.h>\nvoid report(long value) { printf(\"%ld\\n\", value); }\n").unwrap();
    let llc = std::env::var_os("LLRM_LLC").unwrap_or_else(|| target_dir::of(&root).join("release/llrm-llc").into());
    // Where a function's calls store from SP: m64's `seven` (its seventh
    // argument). m32 pushes them unless the call frame byte model chooses the
    // area for `one`; it is run either way.
    for (target, flags, link, premise) in [
        ("x86_32-linux", vec!["-march=i486", "-mabi=sysv"], vec!["-m32"], None),
        ("x86_64-linux", vec![], vec![], Some(("seven", "[rsp],"))),
    ] {
        for level in ["-O1", "-O2", "-Os"] {
            let compile = |output: &str, out: &Path| {
                let made = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
                    .env("LLRM_CC_TARGET", target)
                    .env("LLRM_LLC", &llc)
                    .args([level, "-w", output])
                    .args(&flags)
                    .arg("-o")
                    .arg(out)
                    .arg(&source)
                    .output()
                    .unwrap();
                assert!(made.status.success(), "{target} {level}: {}", String::from_utf8_lossy(&made.stderr));
            };
            let listing = dir.join(format!("{target}{level}.s"));
            compile("-S", &listing);
            let listing = std::fs::read_to_string(&listing).unwrap();
            let function = premise.map_or("one", |(function, _)| function);
            let body: Vec<&str> = listing
                .lines()
                .skip_while(|line| line.trim() != format!("{function} proc near"))
                .take_while(|line| line.trim() != format!("{function} endp"))
                .collect();
            if let Some((function, sp)) = premise {
                assert!(
                    body.iter().any(|line| line.contains(sp)),
                    "{target} {level}: premise: `{function}` stores an argument at {sp}\n{}",
                    body.join("\n")
                );
            }
            let object = dir.join(format!("{target}{level}.o"));
            compile("-c", &object);
            let exe = dir.join(format!("{target}{level}.out"));
            let linked = Command::new("gcc")
                .args(&link)
                .args(["-static", "-no-pie", "-o"])
                .arg(&exe)
                .arg(&object)
                .arg(&report)
                .output()
                .unwrap();
            assert!(linked.status.success(), "{target} {level}: {}", String::from_utf8_lossy(&linked.stderr));
            let ran = Command::new(&exe).output().unwrap();
            assert_eq!(
                String::from_utf8_lossy(&ran.stdout),
                expected,
                "{target} {level}: a saved register was overwritten\n{}",
                body.join("\n")
            );
        }
    }
}
