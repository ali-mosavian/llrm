//! `splitLargeGEPOffsets` on the arm64 addressing modes.

use crate::cgpaddr::CgpAddr;
use crate::testing::parsed;

fn run(source: &str) -> String {
    let mut module = parsed(source);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(CgpAddr);
    manager
        .run_module(
            &mut module,
            std::rc::Rc::new(llrm_arm64::machine::Arm64Machine { platform: llrm_arm64::machine::Platform::Linux }),
        )
        .unwrap();
    crate::testing::printed(&module)
}

const FIELDS: &str =
    "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"

; s->a = v; s->b = v + 1; s->c = v + 2 with a at 11936, b at 12938 and c at 21000
define void @f(ptr %s, i16 %v) {
  %a = getelementptr i8, ptr %s, i64 11936
  store i16 %v, ptr %a, align 2
  %b = getelementptr i8, ptr %s, i64 12938
  store i16 %v, ptr %b, align 2
  %c = getelementptr i8, ptr %s, i64 21000
  store i16 %v, ptr %c, align 2
  ret void
}
";

/// QuickrBasic `dbug_eval` -Os: struct fields at 0x2ea0 and beyond, each a
/// `mov` of its own offset and a register-offset access, where the pin makes
/// one `add` of the first offset and reaches the rest from it. The field 9064
/// farther is out of reach of the first base (an `ldrh` reaches 8190) and gets
/// a base of its own.
#[test]
fn geps_of_one_base_at_large_offsets_share_a_new_base_and_a_far_one_starts_another() {
    let text = run(FIELDS);
    assert_eq!(text.matches("getelementptr i8, ptr %s, i64 11936").count(), 1, "{text}");
    assert_eq!(text.matches("i64 1002").count(), 1, "{text}");
    assert_eq!(text.matches("getelementptr i8, ptr %s, i64 21000").count(), 1, "{text}");
    assert!(!text.contains("i64 12938"), "{text}");
}

/// QuickrBasic `exec_loop` -O3: constant offsets read in a loop were made
/// once before it by `splitLargeGEPOffsets` (`add x22, x21, #2552`), three
/// registers held across the loop where the pin reads `[x21, #2552]`: the
/// pin goes round again and sinks the rebased `gep`s to the loop's block. The
/// repro's loop held two extra values and ours spilled in the full function (16
/// reloads against none).
#[test]
fn a_gep_rebased_by_the_split_is_sunk_to_the_loop_that_reads_it() {
    let text = run(
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"

define void @f(ptr %p, i32 %n) {
entry:
  %a = getelementptr i8, ptr %p, i64 30256
  %b = getelementptr i8, ptr %p, i64 27704
  br label %loop
loop:
  %i = phi i32 [ 0, %entry ], [ %j, %loop ]
  %x = load i32, ptr %a, align 4
  %y = load i32, ptr %b, align 4
  %s = add i32 %x, %y
  %j = add i32 %i, 1
  %c = icmp eq i32 %j, %n
  br i1 %c, label %exit, label %loop
exit:
  ret void
}
",
    );
    let body = text.split("loop:").nth(1).and_then(|rest| rest.split("exit:").next()).unwrap_or("");
    assert!(body.contains("i64 2552"), "the rebased offset stays out of the loop:\n{text}");
}
