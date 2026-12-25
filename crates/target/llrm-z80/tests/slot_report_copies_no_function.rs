//! A stack-slot report only asks which spill slots can be a stack. It copied
//! the function to be free to rewrite it, a heap block an instruction, and a
//! function is reported on several times for every allocation: copies of whole
//! functions were 10% of a compile. One test, so nothing else allocates.

use std::alloc::{GlobalAlloc, Layout, System};
use std::borrow::Cow;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use llrm_spike_mf::mfunc::{Block, Inst, Kind, MFunction, Operand, Reg};
use llrm_spike_mf::regalloc::Assignment;
use llrm_z80::compile::sink_spills;
use llrm_z80::reg;
use llrm_z80::regalloc::Class;

struct Counting;
static BLOCKS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call goes to `System`; the count changes no pointer.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(
        &self,
        layout: Layout,
    ) -> *mut u8 {
        BLOCKS.fetch_add(1, Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(
        &self,
        pointer: *mut u8,
        layout: Layout,
    ) {
        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// The spill sinks past a reload of a slot that was never saved, so the report
/// refuses that slot and the spill goes back: one copy of the function to go
/// back to, and none for the report.
#[test]
fn a_refused_sink_copies_the_function_once() {
    const LINES: usize = 2_000;
    let inst = |op, operands| Inst::new(Kind::Op(op), operands);
    let read = |slot, into| inst("RELOAD16", vec![Operand::Def(Reg::Phys(into)), Operand::Frame(slot)]);
    let mut insts = vec![
        inst("SPILL16", vec![Operand::Frame(0), Operand::Use(Reg::Phys(reg::BC))]),
        read(1, reg::DE),
        inst("DEF", vec![Operand::Def(Reg::Phys(reg::BC)), Operand::Imm(0)]),
        read(0, reg::BC),
    ];
    insts.extend((0..LINES).map(|_| inst("DEF", vec![Operand::Def(Reg::Phys(reg::HL)), Operand::Imm(0)])));
    let mut f: MFunction<Class> = MFunction::new("f");
    f.blocks = vec![Block { id: 0, insts, phis: Vec::new() }];
    let (mut f, assignment) = (Cow::Borrowed(&f), Assignment(Vec::new()));
    let before = BLOCKS.load(Relaxed);
    assert!(!sink_spills(&mut f, &assignment));
    let blocks = BLOCKS.load(Relaxed) - before;
    assert!(blocks < LINES * 3 / 2, "{blocks} heap blocks for {LINES} instructions");
}
