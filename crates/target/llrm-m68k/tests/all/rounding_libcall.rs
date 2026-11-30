//! `floor`, `ceil`, `trunc`, `round`, `roundeven` and `nearbyint` of a C
//! program reached the m68k backend as `llvm.floor.f64` and the rest, which it
//! refused ("a rounding intrinsic without its library call"): any C file that
//! called `floor` failed to build (QuickrBasic `pfpu.c`, 68000 and 68020). They
//! are calls of the C library (a call or a tail `bra`), as on x86.

use llrm_m68k::dagisel::hooks::Cpu;
use llrm_m68k::driver::{self, Level};

const DATALAYOUT: &str = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16";

fn text(
    op: &str,
    ty: &str,
    mangled: &str,
    cpu: Cpu,
) -> Result<String, String> {
    let ir = format!(
        "target datalayout = \"{DATALAYOUT}\"\n\
         declare {ty} @llvm.{op}.{mangled}({ty})\n\
         define {ty} @f({ty} %x) {{ %r = call {ty} @llvm.{op}.{mangled}({ty} %x) ret {ty} %r }}"
    );
    driver::assembly(&ir, cpu, Level::O2)
}

#[test]
fn a_rounding_intrinsic_is_a_call_of_its_c_routine() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        for op in ["floor", "ceil", "trunc", "round", "roundeven", "nearbyint"] {
            for (ty, mangled, suffix) in [("double", "f64", ""), ("float", "f32", "f")] {
                let out = text(op, ty, mangled, cpu).unwrap_or_else(|why| panic!("{cpu:?} {op}.{ty}: {why}"));
                assert!(out.contains(&format!("\t{op}{suffix}\n")), "{cpu:?} {op}.{ty}:\n{out}");
            }
        }
    }
}
