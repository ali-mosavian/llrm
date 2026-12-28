//! A stack object of a size known at run time: every function with one was
//! refused (`CannotSelect(DynamicStackAlloc)`).

use llrm_spike_mf::mfunc::{Block, Inst, Kind, MFunction, Operand, Reg};
use llrm_spike_mf::regalloc::Assignment;
use llrm_z80::compile::{StackRefusal, stack_slot_report, text};
use llrm_z80::driver::{Level, Request};
use llrm_z80::reg;
use llrm_z80::regalloc::Class;

const LEVELS: [Level; 6] = [Level::O0, Level::O1, Level::O2, Level::O3, Level::Os, Level::Oz];

fn compiled(
    body: &str,
    level: Level,
) -> String {
    let ir = format!(
        "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8\"\n\
         declare void @use(ptr)\ndefine void @f(i16 %n) {{\n{body}  ret void\n}}\n"
    );
    text(&ir, "f", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{level:?}: {why}"))
}

/// The object is at SP and the frame is found again through IX; the call that
/// reads the object is no tail call, which would free it first.
#[test]
fn the_stack_pointer_moves_down_by_the_size() {
    for level in LEVELS {
        let out = compiled("  %a = alloca i8, i16 %n\n  call void @use(ptr %a)\n", level);
        let at = |line: &str| out.find(line).unwrap_or_else(|| panic!("{level:?}: no {line}\n{out}"));
        assert!(at("add ix, sp") < at("sbc hl"), "{out}");
        assert!(at("sbc hl") < at("ld sp, hl") && at("ld sp, hl") < at("call _use"), "{out}");
        assert!(at("call _use") < at("ld sp, ix"), "{out}");
    }
}

#[test]
fn an_alignment_past_the_stacks_is_masked_into_the_stack_pointer() {
    let out = compiled("  %a = alloca i8, i16 %n, align 32\n  call void @use(ptr %a)\n", Level::O2);
    let mask = out.find("and a, #224").unwrap_or_else(|| panic!("{out}"));
    assert!(mask < out.find("ld sp, hl").expect("SP is written"), "{out}");
}

/// `ld hl, #k; add hl, sp` is off by the size of the object below the frame.
#[test]
fn the_address_of_a_frame_object_does_not_count_from_a_stack_pointer_that_moves() {
    let body = "  %x = alloca [9 x i8]\n  %a = alloca i8, i16 %n\n  call void @use(ptr %a)\n  call void @use(ptr %x)\n";
    let out = compiled(body, Level::O2);
    assert_eq!(out.matches("add hl, sp").count(), 1, "one read of SP, for the object\n{out}");
    assert!(out.contains("push ix\n\tpop hl"), "{out}");
}

/// `bc` saved round a call and, in between, `middle`.
fn saved_round(middle: Vec<Inst>) -> MFunction<Class> {
    let bc = Reg::Phys(reg::BC);
    let mut insts = vec![Inst::new(Kind::Op("SPILL16"), vec![Operand::Frame(0), Operand::Use(bc)])];
    insts.extend(middle);
    insts.push(Inst::new(Kind::Op("RELOAD16"), vec![Operand::Def(bc), Operand::Frame(0)]));
    let mut function = MFunction::new("f");
    function.blocks = vec![Block { id: 0, insts, phis: Vec::new() }];
    function
}

/// A `pop` after SP moved reads the object, not what was pushed.
#[test]
fn a_slot_held_while_the_stack_pointer_moves_stays_in_the_frame() {
    let write = || Inst::new(Kind::Op("SPWRITE"), vec![Operand::Use(Reg::Phys(reg::HL))]);
    let call = || Inst::new(Kind::Op("CALL"), vec![Operand::Symbol("_use".to_owned(), 0)]);
    let none = Assignment(Vec::new());
    let held = saved_round(vec![call(), write()]);
    let mut over_blocks = held.clone();
    let reload = over_blocks.blocks[0].insts.split_off(3);
    over_blocks.blocks.push(Block { id: 1, insts: reload, phis: Vec::new() });
    for mut function in [held, over_blocks] {
        let report = stack_slot_report(&mut function, &none, true);
        assert_eq!((report.pushed, report.refused), (vec![], vec![(0, StackRefusal::StackPointerMoves)]));
    }
    let mut before = saved_round(vec![call()]);
    before.blocks[0].insts.insert(0, write());
    assert_eq!(stack_slot_report(&mut before, &none, true).pushed, [0], "SP moved before the push");
}
