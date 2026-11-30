//! The shared machine stages saw an m68k load or store through a register as
//! plain arithmetic: `MachineCSE` merged a load after a call with the one
//! before it (QB `heap_resize`: wrong code at -O1 to -Os), and `MachineSink`
//! moved a load past a store. Executed on qemu-m68k.

use llrm_m68k::compile::{Options, items_with};
use llrm_m68k::dagisel::hooks::Cpu;
use llrm_m68k::object::{executable, start, write_executable};

use crate::support;

const HEADER: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"\n";

fn run(
    ir: &str,
    names: &[&str],
    argument: i64,
    shared_prelude: bool,
) {
    let Some(qemu) = support::qemu() else { return };
    let module = llrm_mir::parse::module(&format!("{HEADER}{ir}")).expect("parses");
    for cpu in [Cpu::M68000, Cpu::M68020] {
        for size in [false, true] {
            let mut all = start("f", &[argument]);
            for name in names {
                all.extend(
                    items_with(&module, name, cpu, Options { size, shared_prelude, ..Options::default() })
                        .expect("compiles"),
                );
            }
            let path = support::unique_path("shared_stage_memory");
            write_executable(&path, &executable(&all).unwrap()).unwrap();
            let model = if cpu == Cpu::M68000 { "m68000" } else { "m68020" };
            let code = support::run(&qemu, &["-cpu", model], &path);
            std::fs::remove_file(&path).ok();
            assert_eq!(code, Some(7), "{cpu:?} size={size}");
        }
    }
}

#[test]
fn a_load_after_a_call_reads_what_the_call_stored() {
    run(
        "define internal void @bump(ptr %p) noinline {
  %v = load i32, ptr %p
  %w = add i32 %v, 7
  store i32 %w, ptr %p
  ret void
}
define internal i32 @g(ptr %p) noinline {
  %z = icmp eq ptr %p, null
  br i1 %z, label %nil, label %go
nil:
  ret i32 0
go:
  %a = load i32, ptr %p
  call void @bump(ptr %p)
  %c = load i32, ptr %p
  %d = sub i32 %c, %a
  ret i32 %d
}
define i32 @f(i32 %n) {
  %slot = alloca i32
  store i32 %n, ptr %slot
  %r = call i32 @g(ptr %slot)
  ret i32 %r
}",
        &["f", "g", "bump"],
        100,
        false,
    );
}

/// `*q` is `*p`: the load is made before the store clears the word.
#[test]
fn a_load_is_not_sunk_past_a_store() {
    run(
        "define internal i32 @g(ptr %p, ptr %q, i32 %c) noinline {
  %x = load i32, ptr %p
  store i32 0, ptr %q
  %z = icmp eq i32 %c, 0
  br i1 %z, label %nil, label %use
nil:
  ret i32 0
use:
  ret i32 %x
}
define i32 @f(i32 %n) {
  %slot = alloca i32
  store i32 %n, ptr %slot
  %r = call i32 @g(ptr %slot, ptr %slot, i32 %n)
  ret i32 %r
}",
        &["f", "g"],
        7,
        true,
    );
}
