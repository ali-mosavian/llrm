//! A reserved call area is the frame's lowest bytes. A frame that pushes its
//! registers after the locals' `sub` (inline asm keeps it from being laid out
//! registers first) stored each call's argument at [esp] over the last saved
//! register: `caller`'s values came back wrong (m64 27 for 7535 at -O1, -O2
//! and -Os). The tests/run/c programs, compiled for the x86 targets, linked
//! with a `report` that prints and run on the host.

#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::{Path, PathBuf};
use std::process::Command;

const M32: (&str, &[&str], &[&str]) = ("x86_32-linux", &["-march=i486", "-mabi=sysv"], &["-m32"]);
const M64: (&str, &[&str], &[&str]) = ("x86_64-linux", &[], &[]);

/// `function`'s lines of the listing of tests/run/c/`program`.c, and what the
/// program printed, at `level` for `target`.
fn built_and_run(
    program: &str,
    (target, flags, link): (&str, &[&str], &[&str]),
    level: &str,
    function: &str,
) -> (Vec<String>, String) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let source = root.join(format!("tests/run/c/{program}.c"));
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("call-area-{}-{program}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let report = dir.join("report.c");
    std::fs::write(&report, "#include <stdio.h>\nvoid report(long value) { printf(\"%ld\\n\", value); }\n").unwrap();
    let llc: PathBuf =
        std::env::var_os("LLRM_LLC").map_or_else(|| target_dir::of(&root).join("release/llrm-llc"), Into::into);
    let compile = |output: &str, out: &Path| {
        let made = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
            .env("LLRM_CC_TARGET", target)
            .env("LLRM_LLC", &llc)
            .args([level, "-w", output])
            .args(flags)
            .arg("-o")
            .arg(out)
            .arg(&source)
            .output()
            .unwrap();
        assert!(made.status.success(), "{target} {level}: {}", String::from_utf8_lossy(&made.stderr));
    };
    let listing = dir.join(format!("{target}{level}.s"));
    compile("-S", &listing);
    let body = std::fs::read_to_string(&listing)
        .unwrap()
        .lines()
        .skip_while(|line| line.trim() != format!("{function} proc near"))
        .take_while(|line| line.trim() != format!("{function} endp"))
        .map(str::to_owned)
        .collect();
    let object = dir.join(format!("{target}{level}.o"));
    compile("-c", &object);
    let exe = dir.join(format!("{target}{level}.out"));
    let linked = Command::new("gcc")
        .args(link)
        .args(["-static", "-no-pie", "-o"])
        .arg(&exe)
        .arg(&object)
        .arg(&report)
        .output()
        .unwrap();
    assert!(linked.status.success(), "{target} {level}: {}", String::from_utf8_lossy(&linked.stderr));
    let ran = Command::new(&exe).output().unwrap();
    (body, String::from_utf8_lossy(&ran.stdout).into_owned())
}

fn expected(program: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../../tests/run/c/{program}.out")))
        .unwrap()
}

#[test]
fn test_call_arguments_stored_from_sp_leave_the_saved_registers_whole() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    // Where a function's calls store from SP: m64's `seven` (its seventh
    // argument). m32 pushes them unless the call frame byte model chooses the
    // area for `one`; it is run either way.
    for (target, function, premise) in [(M32, "one", None), (M64, "seven", Some("[rsp],"))] {
        for level in ["-O1", "-O2", "-Os"] {
            let (body, printed) = built_and_run("call_area_below_saved", target, level, function);
            if let Some(sp) = premise {
                assert!(
                    body.iter().any(|line| line.contains(sp)),
                    "{} {level}: premise: `{function}` stores an argument at {sp}\n{}",
                    target.0,
                    body.join("\n")
                );
            }
            assert_eq!(
                printed,
                expected("call_area_below_saved"),
                "{} {level}: a saved register was overwritten\n{}",
                target.0,
                body.join("\n")
            );
        }
    }
}

/// The area kept every register off a shrink wrap: m32 `wrapped` pushed ESI
/// and EDI at its entry for the hot path only (QuickrBasic's
/// `lh_take_from_strings` at -Os and -O2). The cold path stores `take`'s
/// argument at [esp] with nothing saved; the registers are saved past it.
#[test]
fn test_a_call_area_keeps_the_saves_off_the_cold_path() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    // -Os: the call frame byte model keeps the area there; at -O2 the one
    // argument is pushed.
    for level in ["-Os"] {
        let (body, printed) = built_and_run("call_area_shrink_wrapped", M32, level, "wrapped");
        let at = |what: &dyn Fn(&str) -> bool| body.iter().position(|line| what(line.trim()));
        let stored = at(&|line| line.starts_with("mov") && line.contains("[esp],"));
        let call = at(&|line| line.starts_with("call") && line.contains("take"));
        let pushed = at(&|line| {
            line.starts_with("push") && (line.ends_with("esi") || line.ends_with("edi") || line.ends_with("ebx"))
        });
        assert!(
            stored.is_some() && call.is_some(),
            "{level}: premise: the cold path stores `take`'s argument at [esp]\n{}",
            body.join("\n")
        );
        assert!(pushed > call, "{level}: a register is saved before the cold path's call\n{}", body.join("\n"));
        // The area's `sub` meets the locals' with nothing pushed between: one
        // adjustment (two cost 3 bytes more).
        let adjusts = |line: &String| line.trim().starts_with("sub") && line.contains("esp,");
        assert!(
            !body.windows(2).any(|pair| adjusts(&pair[0]) && adjusts(&pair[1])),
            "{level}: two adjacent `sub esp`\n{}",
            body.join("\n")
        );
        assert_eq!(printed, expected("call_area_shrink_wrapped"), "{level}\n{}", body.join("\n"));
    }
}
