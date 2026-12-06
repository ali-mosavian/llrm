//! A value kept across a call in a stack slot was spilled with `movem.l %d0,
//! (d,%sp)` (6 B) and reloaded with `movem.l (d,%sp), %d3` (6 B) where `move.l`
//! is 4 B: the pin keeps the codes with `movem`, and the codes are dead at
//! nearly every spill (select_of_constants: 812 spills).

use llrm_m68k::compile::{Options, items_with, text_with};
use llrm_m68k::dagisel::hooks::Cpu;
use llrm_m68k::object::{executable, start, write_executable};

use crate::support;

/// `f() = sink(g(1), ..., g(count))`, with `g(a) = (a ^ 5) + a`: every result
/// is live until `sink` sums them.
fn module(count: i32) -> llrm_mir::module::Module {
    let calls: String = (1..=count).map(|n| format!("  %c{n} = call i32 @g(i32 {n})\n")).collect();
    let params: Vec<String> = (1..=count).map(|n| format!("i32 %p{n}")).collect();
    let args: Vec<String> = (1..=count).map(|n| format!("i32 %c{n}")).collect();
    let mut sums = String::new();
    let mut last = "%p1".to_owned();
    for n in 2..=count {
        sums += &format!("  %s{n} = add i32 {last}, %p{n}\n");
        last = format!("%s{n}");
    }
    let ir = format!(
        "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"
define internal i32 @g(i32 %a) #0 {{
  %x = xor i32 %a, 5
  %r = add i32 %x, %a
  ret i32 %r
}}
define internal i32 @sink({}) #0 {{
{sums}  ret i32 {last}
}}
define i32 @f() {{
{calls}  %r = call i32 @sink({})
  ret i32 %r
}}
attributes #0 = {{ noinline }}",
        params.join(", "),
        args.join(", ")
    );
    llrm_mir::parse::module(&ir).expect("parses")
}

fn options() -> Options {
    Options { size: true, ..Options::default() }
}

#[test]
fn spills_are_moves_where_the_codes_are_dead() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let text = text_with(&module(16), "f", cpu, options()).expect("compiles");
        let single =
            text.lines().filter(|line| line.contains("movem.l") && !line.contains('/') && !line.contains('-')).count();
        let moves = text.lines().filter(|line| line.contains("move.l\t%d") && line.contains(",%sp)")).count();
        assert!(moves > 0 && single == 0, "{cpu:?}: {single} single-register movem, {moves} moves:\n{text}");
    }
}

/// The sum of `(a ^ 5) + a` for 1..=16 is 272, 16 as an exit code.
#[test]
fn a_function_with_move_spills_still_adds_up() {
    let Some(qemu) = support::qemu() else { return };
    let mut all = start("f", &[]);
    for name in ["f", "g", "sink"] {
        all.extend(items_with(&module(16), name, Cpu::M68000, options()).expect("compiles"));
    }
    let path = support::unique_path("spill_moves");
    write_executable(&path, &executable(&all).unwrap()).unwrap();
    let code = support::run(&qemu, &[], &path);
    std::fs::remove_file(&path).ok();
    assert_eq!(code, Some(16));
}

mod flags_between_compare_and_branch {
    use llrm_m68k::dagisel::hooks::Cpu;
    use llrm_m68k::mfunc::{Block, Class, MFunction};
    use llrm_m68k::reg;
    use llrm_m68k::regalloc::Assignment;
    use llrm_m68k::spillmove::spills_as_moves;
    use llrm_m68k::timing::Price;
    use llrm_spike_mf::{Inst, Kind, Operand, Reg};

    fn op(
        name: &'static str,
        operands: Vec<Operand>,
    ) -> Inst {
        Inst::new(Kind::Op(name), operands)
    }

    fn test_slot() -> Inst {
        let mut inst = op("TST32p", vec![Operand::Imm(0), Operand::Frame(1)]);
        inst.sets_flags = true;
        inst
    }

    fn reload() -> Inst {
        op("MOVM32mp_P", vec![Operand::Def(Reg::Phys(reg::D0)), Operand::Imm(0), Operand::Frame(2)])
    }

    /// A constant `moveq` the allocator may place anywhere: `preserve_flags`
    /// never takes its codes as a branch's.
    fn moveq() -> Inst {
        let mut inst = op("MOVI32ri", vec![Operand::Def(Reg::Phys(reg::D7)), Operand::Imm(15)]);
        inst.sets_flags = true;
        inst.rematerializable = true;
        inst
    }

    fn branch() -> Inst {
        let mut inst = op("Bne8", vec![Operand::Block(1)]);
        inst.reads_flags = true;
        inst.terminator = true;
        inst
    }

    fn kinds_after(insts: Vec<Inst>) -> Vec<String> {
        let mut function = MFunction::new("f");
        function.classes = vec![Class::Dr32; 1];
        function.blocks.push(Block { id: 0, insts, phis: vec![] });
        spills_as_moves(&mut function, &Assignment(vec![reg::D0]), Cpu::M68000, Price::Size);
        function.blocks[0].insts.iter().map(|inst| format!("{:?}", inst.kind)).collect()
    }

    /// QuickrBasic synth.c at -O2 on a 68000 gave the wrong checksum: the
    /// reload became `move.l` (sets the codes) between a `tst.l` and its
    /// `bne`, because this pass took the `moveq` after it for the codes'
    /// setter. The branch then read the reload's codes, not the `tst`'s.
    #[test]
    fn a_reload_between_a_test_and_its_branch_stays_a_movem_past_a_moveq() {
        let order = kinds_after(vec![test_slot(), reload(), moveq(), branch()]);
        assert_eq!(order, ["Op(\"TST32p\")", "Op(\"MOVM32mp_P\")", "Op(\"MOVI32ri\")", "Op(\"Bne8\")"]);
    }

    #[test]
    fn a_reload_before_the_test_is_a_move() {
        let order = kinds_after(vec![reload(), test_slot(), moveq(), branch()]);
        assert_eq!(order[0], "Op(\"MOV32rp\")");
    }
}
