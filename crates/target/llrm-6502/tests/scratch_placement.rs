//! The product link places the runtime's scratch cells in zero page, where an
//! operand is a byte shorter than in BSS. `image_bytes` priced them as BSS:
//! every trial that read it (save-drop, inline, multiply, divide) saw a runtime
//! routine a byte per cell reference too big.

mod common;

use common::pipeline::datalayout;
use llrm_6502::mulimage::{image_bytes, image_of_texts};

/// `__csave` holds the return address in `__ra` and `__ra+1`: four references.
/// Encoded: pla 1, sta zp 2, pla 1, sta zp 2, ldx # 2, lda zp,x 2, pha 1,
/// inx 1, dey 1, bne 2, lda zp 2, pha 1, lda zp 2, pha 1, rts 1 = 22 B (26 B
/// with the cells in BSS). Checked against the assembler: `ca65 --cpu 6502` of
/// `tools/6502/mkrt.split_rt(mos_rt.s, scratch_at=0x5A)["__csave"]`, then
/// `od65 --dump-segsize`: CODE 22 (with `scratch_at=None`, BSS: 26).
#[test]
fn a_routine_holding_scratch_cells_is_priced_with_them_in_zero_page() {
    let image = image_of_texts(&["f".to_owned()], &["  jsr __csave\n".to_owned()]);
    assert_eq!(image_bytes(&image), 22, "{image:?}");
}

/// The estimate a trial reads counts code, never the length of a symbol: the
/// same function calling a callee with a longer name is the same bytes
/// (`llrm-cc -c` file size counts the name, and read a 6502 growth that was not
/// there).
#[test]
fn a_longer_callee_name_is_the_same_code_bytes() {
    use llrm_6502::driver::{Level, Request, assembly};
    let bytes = |callee: &str| {
        let ir = format!(
            "target datalayout = \"{}\"\ndeclare i8 @{callee}(i8)\ndefine i8 @f(i8 %a) {{\n  %r = call i8 @{callee}(i8 %a)\n  ret i8 %r\n}}\n",
            datalayout()
        );
        let text = assembly(&ir, &Request::new(Level::Os)).unwrap_or_else(|e| panic!("{e}"));
        llrm_6502::timing::estimate(llrm_6502::dagisel::hooks::Cpu::Mos6502, &text).map(|e| e.bytes)
    };
    assert_eq!(bytes("g"), bytes("a_callee_with_a_much_longer_symbol_name"));
}
