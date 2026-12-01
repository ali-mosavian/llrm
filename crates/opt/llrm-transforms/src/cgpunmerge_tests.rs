//! `tryUnmergingGEPsAcrossIndirectBr` on a computed-goto dispatch.

use llrm_mir::tti::{ArithOp, CastKind, CmpSel, Cost, CostKind, ImmUser, MemoryOp, OperandInfo, Ty};

use crate::cgpunmerge::geps_unmerged;
use crate::testing::{parsed, printed};

/// The base class's prices, a constant wider than 32 bits dear, and whether
/// the target expands its `indirectbr` (wasm, z80, 6502).
struct Shaped {
    expands: bool,
}

impl llrm_mir::tti::Tti for Shaped {
    fn cmp_sel_cost(
        &self,
        op: CmpSel,
        ty: Ty,
        kind: CostKind,
    ) -> Cost {
        llrm_mir::tti::Basic.cmp_sel_cost(op, ty, kind)
    }

    fn memory_op_cost(
        &self,
        op: MemoryOp,
        ty: Ty,
        kind: CostKind,
        stored_constant: bool,
    ) -> Cost {
        llrm_mir::tti::Basic.memory_op_cost(op, ty, kind, stored_constant)
    }

    fn cf_instr_cost(
        &self,
        phi: bool,
        kind: CostKind,
    ) -> Cost {
        llrm_mir::tti::Basic.cf_instr_cost(phi, kind)
    }

    fn int_imm_cost(
        &self,
        imm: i128,
        _: u32,
    ) -> Cost {
        if i32::try_from(imm).is_ok() { Cost::BASIC } else { Cost::EXPENSIVE }
    }

    fn int_imm_cost_inst(
        &self,
        op: ImmUser,
        index: u32,
        imm: i128,
        bits: u32,
    ) -> Cost {
        llrm_mir::tti::Basic.int_imm_cost_inst(op, index, imm, bits)
    }

    fn is_truncate_free(
        &self,
        from: Ty,
        to: Ty,
    ) -> bool {
        llrm_mir::tti::Basic.is_truncate_free(from, to)
    }

    fn is_legal_addressing_mode(
        &self,
        base_gv: bool,
        base_offset: i64,
        has_base_reg: bool,
        scale: i64,
    ) -> bool {
        llrm_mir::tti::Basic.is_legal_addressing_mode(base_gv, base_offset, has_base_reg, scale)
    }

    fn cast_cost(
        &self,
        op: CastKind,
        dst: Ty,
        src: Ty,
        kind: CostKind,
    ) -> Cost {
        llrm_mir::tti::Basic.cast_cost(op, dst, src, kind)
    }

    fn arithmetic_cost(
        &self,
        op: ArithOp,
        ty: Ty,
        kind: CostKind,
        first: OperandInfo,
        second: OperandInfo,
    ) -> Cost {
        llrm_mir::tti::Basic.arithmetic_cost(op, ty, kind, first, second)
    }

    fn expands_indirect_br(&self) -> bool {
        self.expands
    }
}

/// A bytecode loop: `h1` reads the next opcode's word, `h2` skips an operand
/// (`pc + 8`), `h3` steps back half a word. `TERM` is the dispatch's
/// terminator, `H2` the body of `h2`.
fn dispatch(
    term: &str,
    h2: &str,
) -> String {
    format!(
        "target datalayout = \"e-m:e-i64:64-n8:16:32:64-S128\"

@table = internal constant [4 x ptr] [ptr blockaddress(@f, %h1), ptr blockaddress(@f, %h2), ptr blockaddress(@f, %h3), ptr blockaddress(@f, %done)]

define i32 @f(ptr %code) {{
entry:
  br label %d

d:
  %pc = phi ptr [ %code, %entry ], [ %next, %h1 ], [ %far, %h2 ], [ %back, %h3 ]
  %next = getelementptr inbounds i8, ptr %pc, i64 4
  %op = load i32, ptr %pc, align 4
  %w = sext i32 %op to i64
  %slot = getelementptr inbounds [4 x ptr], ptr @table, i64 0, i64 %w
  %t = load ptr, ptr %slot, align 8
  {term}

h1:
  %v = load i32, ptr %next, align 4
  br label %d

h2:
{h2}
  br label %d

h3:
  %back = getelementptr inbounds nuw i8, ptr %pc, i64 2
  br label %d

done:
  ret i32 %op
}}
"
    )
}

const INDIRECT: &str = "indirectbr ptr %t, [label %h1, label %h2, label %h3, label %done]";
const SKIP: &str = "  %far = getelementptr inbounds i8, ptr %pc, i64 8";

/// `text` after the step, and whether it changed anything.
fn run(
    text: &str,
    expands: bool,
) -> (String, bool) {
    let mut module = parsed(text);
    let changed = {
        let llrm_mir::module::Module { context, globals, .. } = &mut module;
        let function = globals
            .iter_mut()
            .find_map(|global| match &mut global.kind {
                llrm_mir::module::GlobalKind::Function(function) => Some(function),
                _ => None,
            })
            .expect("@f");
        geps_unmerged(context, &Shaped { expands }, function)
    };
    (printed(&module), changed)
}

/// computed_goto x86_64 -Os: each handler kept the old `pc` beside `pc + 4`
/// (`mov %rsi,%r8; add $4,%rsi`, 3 B a handler, .text 320 against the pin's
/// 298) because `gep %pc, 8` and `gep %pc, 4` in the handlers kept `%pc`
/// live across the `indirectbr`.
#[test]
fn a_pointer_offset_again_past_an_indirectbr_is_read_through_its_live_offset() {
    let (text, changed) = run(&dispatch(INDIRECT, SKIP), false);
    assert!(changed, "{text}");
    assert!(text.contains("%far = getelementptr inbounds i8, ptr %next, i64 4"), "{text}");
    // A negative offset keeps no `nuw`.
    assert!(text.contains("%back = getelementptr inbounds i8, ptr %next, i64 -2"), "{text}");
    assert!(!text.contains("ptr %pc, i64 8") && !text.contains("ptr %pc, i64 2"), "{text}");
}

#[test]
fn a_dispatch_that_is_no_indirectbr_is_left_alone() {
    let term = "switch i64 %w, label %done [i64 0, label %h1\n    i64 1, label %h2\n    i64 2, label %h3]";
    let (text, changed) = run(&dispatch(term, SKIP), false);
    assert!(!changed, "{text}");
}

#[test]
fn a_base_read_past_the_block_by_other_than_a_gep_is_left_alone() {
    let h2 = "  %x = load i32, ptr %pc, align 4\n  %far = getelementptr inbounds i8, ptr %pc, i64 8";
    let (text, changed) = run(&dispatch(INDIRECT, h2), false);
    assert!(!changed, "{text}");
}

#[test]
fn an_offset_dear_to_make_is_left_alone() {
    let h2 = "  %far = getelementptr inbounds i8, ptr %pc, i64 8589934596";
    let (text, changed) = run(&dispatch(INDIRECT, h2), false);
    assert!(!changed, "{text}");
}

/// A target that runs `geps_unmerged` and expands its `indirectbr`.
struct Expanding;

impl llrm_mir::target::Machine for Expanding {
    fn foreign_span(
        &self,
        selectors: (i64, i64),
        offsets: (i64, i64),
        width: i64,
    ) -> Option<(i64, i64)> {
        llrm_mir::target::Neutral.foreign_span(selectors, offsets, width)
    }

    fn spaces(&self) -> llrm_mir::spaces::Spaces {
        llrm_mir::target::Neutral.spaces()
    }

    fn costs(&self) -> llrm_mir::target::OperationCosts {
        llrm_mir::target::Neutral.costs()
    }

    fn registers(&self) -> i64 {
        llrm_mir::target::Neutral.registers()
    }

    fn call_registers(&self) -> i64 {
        llrm_mir::target::Neutral.call_registers()
    }

    fn address_forms(&self) -> Vec<llrm_mir::target::AddressForm> {
        llrm_mir::target::Neutral.address_forms()
    }

    fn tti(&self) -> Option<std::rc::Rc<dyn llrm_mir::tti::Tti>> {
        Some(std::rc::Rc::new(Shaped { expands: true }))
    }
}

/// The pin expands an `indirectbr` to a switch first of the target's
/// `addIRPasses`, before LSR and CodeGenPrepare; ours expanded it last, so
/// `cgpaddr` saw the `indirectbr` of wasm, z80 and the 6502.
#[test]
fn a_target_that_expands_its_indirectbr_does_so_before_lsr_and_codegenprepare() {
    let mut module = parsed(&dispatch(INDIRECT, SKIP));
    let stages = llrm_mir::program::Program::lend(&mut module, std::rc::Rc::new(Expanding), |program| {
        program.exports.entries.insert("f".to_owned());
        crate::pipeline::recorded(program, &crate::pipeline::Applied::default())
    })
    .and_then(|done| done)
    .unwrap();
    let passes: Vec<&str> = stages.iter().map(|stage| stage.pass).collect();
    let expanded = passes.iter().position(|&pass| pass == "indirectbr-expand").expect("expanded");
    assert!(!passes[..expanded].iter().any(|&pass| matches!(pass, "lsr" | "cgpaddr")), "{passes:?}");
    assert!(expanded + 1 < passes.len(), "nothing ran after the expansion: {passes:?}");
}
