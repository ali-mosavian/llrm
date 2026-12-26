//! A local is at the alignment it was asked for: the frame realigns the soft
//! stack for any above the 1 it keeps. An `alloca ... align 2` was once taken
//! at its word on a frame that gave 1: the mid-end folded `ptr & 1` to 0 for a
//! local at an odd address (2026-11-09: on sim65 `use` saw bit 0 = 1 while
//! `probe` returned 0).

mod common;

use llrm_6502::driver::{Level, Request, assembly};

fn probe() -> String {
    format!(
        "target datalayout = \"{}\"\n{}",
        common::pipeline::datalayout(),
        "\ndeclare void @use(ptr)\n\ndefine i8 @probe() {\nentry:\n  %x = alloca i16, align 2\n  call void @use(ptr %x)\n  %i = ptrtoint ptr %x to i16\n  %m = and i16 %i, 1\n  %r = trunc i16 %m to i8\n  ret i8 %r\n}\n"
    )
}

#[test]
fn a_local_aligned_past_what_the_frame_keeps_realigns_the_stack() {
    for (align, mask) in [(2, 254), (4, 252), (8, 248), (16, 240)] {
        for level in [Level::O0, Level::O2, Level::Os] {
            let text = assembly(&probe().replace("align 2", &format!("align {align}")), &Request::new(level)).unwrap();
            assert!(text.contains(&format!("and #{mask}")), "{level:?}: no rounding of rs0 to {align}:\n{text}");
        }
    }
}

#[test]
fn an_align_2_local_on_an_odd_frame_has_the_address_bit_the_code_returns() {
    let compiled = assembly(&probe(), &Request::new(Level::O2)).unwrap();
    let functions: String =
        compiled.lines().filter(|line| !line.contains(" = $")).map(|line| format!("{line}\n")).collect();
    // `g` has a one-byte frame; `use` keeps the low bit of the pointer it is
    // given.
    let extra = format!(
        "{functions}
g:
  lda rc0
  bne g1
  dec rc1
g1:
  dec rc0
  jsr probe
  tax
  inc rc0
  bne g2
  inc rc1
g2:
  txa
  rts
use:
  lda rc2
  and #1
  sta seen
  rts
.segment \"BSS\"
seen: .res 1
.segment \"CODE\"
"
    );
    let main = "  lda #0\n  sta rc0\n  lda #$F0\n  sta rc1\n  jsr g\n  cmp seen\n  beq same\n  lda #1\n  rts\nsame:\n  lda #0\n";
    assert_eq!(common::run_with("alloca-align-two", main, &extra), 0);
}
