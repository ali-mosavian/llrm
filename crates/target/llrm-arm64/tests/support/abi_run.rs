//! Our llc's object linked with gcc's half and run under qemu. A missing tool
//! is an environment fault; a failed compile, link or run asserts.

#![allow(dead_code)] // each test uses one of `run`, `run_module`

use std::process::Command;

pub const TARGET: &str = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
                          target triple = \"aarch64-unknown-linux-gnu\"\n";

fn run_command(command: &mut Command) {
    let said = command.output().expect("the command starts");
    assert!(
        said.status.success(),
        "{command:?} {}\n{}{}",
        said.status,
        String::from_utf8_lossy(&said.stdout),
        String::from_utf8_lossy(&said.stderr)
    );
}

/// `ir`, which states no target, and `c`: see `run_module`.
pub fn run(
    ir: &str,
    c: &str,
) {
    run_module(&format!("{TARGET}{ir}"), c);
}

/// `module` compiled by llrm-arm64-llc at `-O1`, `c` by gcc, linked and run.
pub fn run_module(
    module: &str,
    c: &str,
) {
    for (tool, package) in [("aarch64-linux-gnu-gcc", "gcc-aarch64-linux-gnu"), ("qemu-aarch64", "qemu-user")] {
        if Command::new(tool).arg("--version").output().is_err() {
            panic!("environment fault: {tool} is missing; build it with `apt install {package}`");
        }
    }
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path();
    let (ll, source, object, program) = (dir.join("r.ll"), dir.join("d.c"), dir.join("r.o"), dir.join("r"));
    std::fs::write(&ll, module).unwrap();
    std::fs::write(&source, c).unwrap();
    run_command(Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc")).args(["-O1", "-o"]).arg(&object).arg(&ll));
    run_command(Command::new("aarch64-linux-gnu-gcc").arg("-static").arg(&source).arg(&object).arg("-o").arg(&program));
    run_command(Command::new("qemu-aarch64").arg(&program));
}
