//! A pointer argument read through at several places and also subtracted from
//! another was held in a data register and copied to an address register at
//! every dereference (QB link.c `link_resolve`: 17 `movea` from data
//! registers against gcc's 5). It is loaded into an address register once.

use llrm_m68k::compile::{Options, text_with};
use llrm_m68k::dagisel::hooks::Cpu;

const DATALAYOUT: &str = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16";

const IR: &str = "declare void @use(i32)
declare void @ext(ptr, i32)
define i32 @g(ptr %op, ptr %base) {
  %a = ptrtoint ptr %op to i32
  %b = ptrtoint ptr %base to i32
  %off = sub i32 %a, %b
  %c = load i8, ptr %op, align 1
  switch i8 %c, label %d [ i8 -83, label %x
                           i8 92, label %y
                           i8 17, label %z ]
x:
  call void @use(i32 %off)
  %p1 = getelementptr i8, ptr %op, i32 1
  %v1 = load i8, ptr %p1, align 1
  %e1 = zext i8 %v1 to i32
  br label %r
y:
  %p3 = getelementptr i8, ptr %op, i32 3
  call void @ext(ptr %p3, i32 %off)
  %p2 = getelementptr i8, ptr %op, i32 2
  %v2 = load i8, ptr %p2, align 1
  %e2 = zext i8 %v2 to i32
  br label %r
z:
  %p4 = getelementptr i8, ptr %op, i32 4
  %v4 = load i8, ptr %p4, align 1
  %e4 = zext i8 %v4 to i32
  %s = add i32 %off, %e4
  br label %r
d:
  %p5 = getelementptr i8, ptr %op, i32 5
  %v5 = load i8, ptr %p5, align 1
  %e5 = zext i8 %v5 to i32
  br label %r
r:
  %res = phi i32 [ %e1, %x ], [ %e2, %y ], [ %s, %z ], [ %e5, %d ]
  ret i32 %res
}";

/// `move.l %dN, %aM` (or `movea.l`): a value copied from a data register to an
/// address register.
fn copies_data_to_address(line: &str) -> bool {
    let line = line.trim_start();
    (line.starts_with("move.l\t%d") || line.starts_with("movea.l\t%d")) && line.contains(", %a")
}

#[test]
fn a_pointer_read_through_and_subtracted_is_loaded_into_an_address_register() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let module = llrm_mir::parse::module(&format!("target datalayout = \"{DATALAYOUT}\"\n{IR}")).expect("parses");
        let out = text_with(&module, "g", cpu, Options { size: true, ..Options::default() }).expect("compiles");
        let from_data = out.lines().filter(|l| copies_data_to_address(l)).count();
        assert!(from_data == 0, "{cpu:?}: {from_data} copies from a data register to an address register:\n{out}");
    }
}
