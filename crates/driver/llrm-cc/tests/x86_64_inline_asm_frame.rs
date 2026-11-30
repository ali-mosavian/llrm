//! x86-64 -O2 and -Os: an inline `cvtss2si` (register operands only) does not
//! keep the frame register. Any inline code did, so `push rbp; mov rbp, rsp`
//! stood in a function with no frame object of its own and the allocator lost
//! `rbp` (QB `exec_loop`, three `pfpu_rint32`: 22,365 B against 22,253 once it
//! is free). At -Os only m32 freed it: QB m64 -Os `exec_loop` lost `rbp` and
//! kept 161 table `lea`s once its dispatch was copied (16,549 B, 16,246 with
//! `rbp` free). Needs `LLRM_LLC`.

use std::path::Path;
use std::process::Command;

fn assembly(level: &str, source: &str) -> String {
    let llc = std::env::var_os("LLRM_LLC").expect("LLRM_LLC is not set: this test needs it and does not skip");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("ia-{}-{level}-{source}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let asm = dir.join("a.s");
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "x86_64-linux")
        .env("LLRM_LLC", llc)
        .args([level, "-w", "-fno-pic", "-S", "-o"])
        .arg(&asm)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c").join(source))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(&asm).unwrap()
}

#[test]
fn an_inline_register_only_sse_instruction_keeps_no_frame_pointer() {
    for level in ["-O2", "-Os"] {
        let text = assembly(level, "x86_64_inline_asm_frame.c");
        assert!(!text.contains("mov rbp, rsp"), "{level}: frame pointer kept:\n{text}");
    }
}

/// The body of `name` in `text`: from its label to the next procedure.
fn procedure<'a>(
    text: &'a str,
    name: &str,
) -> &'a str {
    let from = text.find(&format!("{name} proc")).unwrap_or_else(|| panic!("no {name}:\n{text}"));
    let rest = &text[from..];
    &rest[..rest.find("endp").unwrap_or(rest.len())]
}

/// An asm block was a `call` to the frame decisions: a leaf with one kept a
/// stack adjustment (`sub rsp, 24 ... add rsp, 24`, or `push rax ... pop rax`
/// for its alignment) the pin does not have; it has the red zone. Cost: 2-3
/// instructions per call of QB's `control` (fldcw), 4 calls per statement pair
/// in dbl_fn.bas.
#[test]
fn a_leaf_with_an_asm_block_uses_the_red_zone() {
    for level in ["-O2", "-Os"] {
        let text = assembly(level, "x86_64_inline_asm_leaf.c");
        let body = procedure(&text, "control");
        for adjust in ["sub rsp", "add rsp", "push", "pop"] {
            assert!(!body.contains(adjust), "{level}: `{adjust}` in a leaf with only an asm block:\n{body}");
        }
    }
}

/// Any inline code that was not x87 or SSE register operations kept the frame
/// register (`push rbp; mov rbp, rsp; ... leave`): the pin's `hasFPImpl` has no
/// inline-asm term, only a clobbered stack pointer. A `nop` block cost the
/// frame and `rbp` as a value register.
#[test]
fn an_asm_block_that_leaves_the_stack_pointer_alone_keeps_no_frame_register() {
    for level in ["-O2", "-Os"] {
        let text = assembly(level, "x86_64_inline_asm_leaf.c");
        let body = procedure(&text, "barrier");
        assert!(!body.contains("rbp"), "{level}: frame register kept for an asm block:\n{body}");
    }
}
