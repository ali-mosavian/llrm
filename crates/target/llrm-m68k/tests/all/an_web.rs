//! A pointer sum that only addresses read stayed in data registers and was
//! copied to an address register at its use: QB link.c `build` has 107
//! register moves against gcc's 40. The sum is added in the address register.

use llrm_m68k::compile::{Options, text_with};
use llrm_m68k::dagisel::hooks::Cpu;

const DATALAYOUT: &str = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16";

fn asm(
    ir: &str,
    cpu: Cpu,
) -> String {
    let module = llrm_mir::parse::module(&format!("target datalayout = \"{DATALAYOUT}\"\n{ir}")).expect("parses");
    text_with(&module, "g", cpu, Options { size: true, ..Options::default() }).expect("compiles")
}

/// `char *p = mem_base + s->off + 30; do { *p += *p; p += 16; } while (--n)`:
/// a loaded base plus a loaded offset plus 30.
const LOADED_SUM: &str = "@mem_base = external global ptr, align 2
define void @g(ptr %s, i32 %n) {
entry:
  %base = load ptr, ptr @mem_base, align 2
  %slot = getelementptr i8, ptr %s, i32 68
  %off = load i32, ptr %slot, align 2
  %sum = getelementptr i8, ptr %base, i32 %off
  %start = getelementptr i8, ptr %sum, i32 30
  br label %l
l:
  %i = phi i32 [ %n, %entry ], [ %i1, %l ]
  %p = phi ptr [ %start, %entry ], [ %p1, %l ]
  %v = load i8, ptr %p, align 1
  %w = shl i8 %v, 1
  store i8 %w, ptr %p, align 1
  %p1 = getelementptr i8, ptr %p, i32 16
  %i1 = add i32 %i, -1
  %c = icmp eq i32 %i1, 0
  br i1 %c, label %x, label %l
x:
  ret void
}";

#[test]
fn a_loaded_pointer_sum_is_added_in_the_address_register() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let out = asm(LOADED_SUM, cpu);
        assert!(out.contains("adda.l\t("), "{cpu:?}: no add of the loaded offset in the address register:\n{out}");
        assert!(!out.contains("add.l\t(68,"), "{cpu:?}: the offset is still added in a data register:\n{out}");
    }
}

/// The same walk from a loaded base plus a register index.
const REGISTER_SUM: &str = "@mem_base = external global ptr, align 2
define void @g(i32 %i, i32 %n) {
entry:
  %base = load ptr, ptr @mem_base, align 2
  %start = getelementptr i8, ptr %base, i32 %i
  br label %l
l:
  %k = phi i32 [ %n, %entry ], [ %k1, %l ]
  %p = phi ptr [ %start, %entry ], [ %p1, %l ]
  %v = load i8, ptr %p, align 1
  %w = shl i8 %v, 1
  store i8 %w, ptr %p, align 1
  %p1 = getelementptr i8, ptr %p, i32 16
  %k1 = add i32 %k, -1
  %c = icmp eq i32 %k1, 0
  br i1 %c, label %x, label %l
x:
  ret void
}";

/// The loaded sum is tested against null first: the branch reads the codes of
/// the add, which `adda` does not set.
const TESTED_SUM: &str = "@mem_base = external global ptr, align 2
define void @g(ptr %s, i32 %n) {
entry:
  %base = load ptr, ptr @mem_base, align 2
  %slot = getelementptr i8, ptr %s, i32 68
  %off = load i32, ptr %slot, align 2
  %sum = getelementptr i8, ptr %base, i32 %off
  %z = icmp eq ptr %sum, null
  br i1 %z, label %x, label %l
l:
  %i = phi i32 [ %n, %entry ], [ %i1, %l ]
  %p = phi ptr [ %sum, %entry ], [ %p1, %l ]
  %v = load i8, ptr %p, align 1
  %w = shl i8 %v, 1
  store i8 %w, ptr %p, align 1
  %p1 = getelementptr i8, ptr %p, i32 16
  %i1 = add i32 %i, -1
  %c = icmp eq i32 %i1, 0
  br i1 %c, label %x, label %l
x:
  ret void
}";

/// A loaded base plus a scaled register index.
const SCALED_SUM: &str = "@mem_base = external global ptr, align 2
define void @g(i32 %i, i32 %n) {
entry:
  %base = load ptr, ptr @mem_base, align 2
  %j = shl i32 %i, 2
  %start = getelementptr i8, ptr %base, i32 %j
  br label %l
l:
  %k = phi i32 [ %n, %entry ], [ %k1, %l ]
  %p = phi ptr [ %start, %entry ], [ %p1, %l ]
  %v = load i8, ptr %p, align 1
  %w = shl i8 %v, 1
  store i8 %w, ptr %p, align 1
  %p1 = getelementptr i8, ptr %p, i32 16
  %k1 = add i32 %k, -1
  %c = icmp eq i32 %k1, 0
  br i1 %c, label %x, label %l
x:
  ret void
}";

/// The offset is a stack argument, read by the add in place: `adda.l (4,%sp)`.
#[test]
fn a_memory_addend_is_added_in_the_address_register() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let out = asm(REGISTER_SUM, cpu);
        assert!(out.contains("adda.l\t(4,%sp), %a"), "{cpu:?}:\n{out}");
        assert!(!out.contains("add.l\t(4,%sp)"), "{cpu:?}:\n{out}");
    }
}

/// A scaled index is a data value, added to the loaded base in its register.
#[test]
fn a_register_addend_is_added_in_the_address_register() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let out = asm(SCALED_SUM, cpu);
        assert!(out.contains("adda.l\t%d0, %a"), "{cpu:?}:\n{out}");
        assert!(!out.contains("add.l\t%d0, %d"), "{cpu:?}:\n{out}");
    }
}

/// The branch on the sum reads the codes of its `add.l`, which `adda` does not
/// set: the sum stays in a data register (`adda` there branched on the codes
/// of the load before it).
#[test]
fn a_sum_whose_codes_a_branch_reads_stays_in_a_data_register() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let out = asm(TESTED_SUM, cpu);
        assert!(out.contains("add.l\t(68,%a0), %d1\n\tbeq"), "{cpu:?}:\n{out}");
        assert!(!out.contains("adda.l"), "{cpu:?}:\n{out}");
    }
}
