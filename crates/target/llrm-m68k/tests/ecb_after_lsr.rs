//! A computed-goto loop kept its phi-only latch block through isel: the pin
//! runs `CodeGenPrepare` after `LoopStrengthReduce` (TargetPassConfig.cpp
//! #L874, #L1113), so loop-simplify's latch is merged back and every handler
//! jumps straight to the dispatch; the m68k merged it before its own LSR, which
//! made it again. Early tail duplication then saw a dispatch block with two
//! predecessors and copied it into the latch (exec_loop of QuickrBasic: 45
//! spill stores in the dispatch block).
//!
//! The pin's count is from `llc -mtriple=m68k-unknown-linux-gnu -mcpu=M68020
//! -O1 -stop-before=early-tailduplication` on this loop's IR as the m68k
//! mid-end leaves it: `bb.1.dispatch` has 7 predecessors (entry, six
//! handlers) and no latch block, 9 blocks in all.

use llrm_m68k::compile::{NarrowMultiplies, mid_end_for_narrowing};
use llrm_m68k::dagisel::hooks::Cpu;

/// Six handlers that end in the dispatch, which jumps through `blockaddress`es.
const LOOP: &str = "
target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"
@tbl = internal constant [7 x ptr] [ptr blockaddress(@run, %h0), ptr blockaddress(@run, %h1), ptr blockaddress(@run, %h2), ptr blockaddress(@run, %h3), ptr blockaddress(@run, %h4), ptr blockaddress(@run, %h5), ptr blockaddress(@run, %done)]
define i32 @run(ptr %code, i32 %n, ptr %p) {
entry:
  br label %dispatch
dispatch:
  %pc = phi ptr [ %code, %entry ], [ %pc0, %h0 ], [ %pc1, %h1 ], [ %pc2, %h2 ], [ %pc3, %h3 ], [ %pc4, %h4 ], [ %pc5, %h5 ]
  %acc = phi i32 [ 0, %entry ], [ %a0, %h0 ], [ %a1, %h1 ], [ %a2, %h2 ], [ %a3, %h3 ], [ %a4, %h4 ], [ %a5, %h5 ]
  %op = load i8, ptr %pc, align 1
  %idx = zext i8 %op to i32
  %slot = getelementptr [7 x ptr], ptr @tbl, i32 0, i32 %idx
  %dst = load ptr, ptr %slot, align 2
  indirectbr ptr %dst, [label %h0, label %h1, label %h2, label %h3, label %h4, label %h5, label %done]
h0:
  %pc0 = getelementptr i8, ptr %pc, i32 1
  %v0 = load i32, ptr %p, align 2
  %a0 = add i32 %acc, %v0
  br label %dispatch
h1:
  %pc1 = getelementptr i8, ptr %pc, i32 2
  %v1 = load i32, ptr %p, align 2
  %a1 = xor i32 %acc, %v1
  br label %dispatch
h2:
  %pc2 = getelementptr i8, ptr %pc, i32 3
  %v2 = load i32, ptr %p, align 2
  %a2 = sub i32 %acc, %v2
  br label %dispatch
h3:
  %pc3 = getelementptr i8, ptr %pc, i32 4
  %v3 = load i32, ptr %p, align 2
  %a3 = or i32 %acc, %v3
  br label %dispatch
h4:
  %pc4 = getelementptr i8, ptr %pc, i32 5
  %v4 = load i32, ptr %p, align 2
  %a4 = and i32 %acc, %v4
  br label %dispatch
h5:
  %pc5 = getelementptr i8, ptr %pc, i32 6
  %v5 = load i32, ptr %p, align 2
  %a5 = add i32 %acc, %v5
  br label %dispatch
done:
  ret i32 %acc
}
";

#[test]
fn a_computed_goto_loop_has_no_latch_block_after_the_target_mid_end() {
    let module = llrm_mir::parse::module(LOOP).expect("parses");
    let done = mid_end_for_narrowing(&module, Cpu::M68020, NarrowMultiplies::Off, false, true).expect("mid-end");
    let text = llrm_mir::print::module(&done);
    let blocks: Vec<&str> =
        text.lines().filter(|line| !line.starts_with(' ') && line.ends_with(':') && !line.contains(' ')).collect();
    assert_eq!(blocks.len(), 9, "the pin has 9 blocks; the latch made again is the tenth: {blocks:?}");
}
