//! A load, a store that may reach its cell, then the same load: the shared
//! `MachineCSE` took the second load for the first, since an m68k load reaches
//! the shared stages as an operation on its address register, its memory read
//! declared but in no operand. `*a + *b` with `b = *p` read again after
//! `*q = r` printed `*a + *a` at every level. Executed with p == q on
//! qemu-m68k.

use std::path::Path;
use std::process::Command;

use llrm_m68k::driver::{Level, assembly, cpu_of};

use crate::support;

const IR: &str = include_str!("../data_rt/load_across_store.ll");

#[test]
fn a_load_after_a_store_reads_what_the_store_left() {
    let (Some(root), Some(qemu)) = (support::oracle_root(), support::qemu()) else { return };
    let tool = |name: &str| {
        let mut command = Command::new(format!("{root}/usr/bin/m68k-linux-gnu-{name}"));
        command.env("LD_LIBRARY_PATH", format!("{root}/usr/lib/x86_64-linux-gnu"));
        command
    };
    for cpu in ["68000", "68020"] {
        for level in [Level::O1, Level::O2, Level::Os] {
            let mut text =
                assembly(IR, cpu_of(cpu).unwrap(), level).unwrap_or_else(|why| panic!("{cpu} {level:?}: {why}"));
            for name in ["ptr_reload", "int_reload"] {
                text = text.replace(&format!("{name}:"), &format!(".globl {name}\n{name}:"));
            }
            let source = support::unique_path("reload-s");
            let object = support::unique_path("reload-o");
            let exe = support::unique_path("reload-exe");
            std::fs::write(&source, format!(".text\n{text}")).unwrap();
            assert!(tool("as").arg(format!("-m{cpu}")).arg("-o").arg(&object).arg(&source).status().unwrap().success());
            let main = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data_rt/load_across_store_main.c");
            let mut link = tool("gcc");
            link.args(["-msoft-float", &format!("-m{cpu}"), "-O1", "-nostdlib", "-static", "-ffreestanding"]);
            link.arg(main).arg(&object).arg("-o").arg(&exe);
            assert!(link.status().unwrap().success());
            let code = support::run(&qemu, &["-cpu", &format!("m{cpu}")], &exe);
            assert_eq!(code, Some(0), "{cpu} {level:?}: stale load (1 pointer, 2 int)\n{text}");
        }
    }
}
