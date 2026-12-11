//! m16 `-Os` kept the pin's `srl (shl x, c1), c2` -> `and`: the runtime's `ad`
//! (32-bit `(x << 16) >> 12`, 8 B as two shifts) and `far_move` (16-bit `(x <<
//! 4) >> 1`, 5 B) grew +3 and +2 B as a shift and a mask, +16 B in every bench
//! EXE (#11585). The pair must stay two shifts at m16 `-Os`, and fold as the
//! pin does at speed and on m32.

use llrm_codegen::backend::cpu;
use llrm_target::Target;

fn datalayout(toml: &str) -> String {
    toml.lines()
        .find_map(|line| line.strip_prefix("datalayout = \"")?.strip_suffix('"'))
        .expect("datalayout.toml states a datalayout")
        .to_owned()
}

fn ops(
    datalayout: &str,
    bits: u32,
    arch: &dyn Target,
    size: bool,
    cpu_name: &str,
) -> Vec<String> {
    let text = format!(
        "target datalayout = \"{datalayout}\"\ndefine i{bits} @f(i{bits} %x) {{\n  %a = shl i{bits} %x, {}\n  %b = lshr i{bits} %a, {}\n  ret i{bits} %b\n}}\n",
        bits / 2,
        bits / 2 - 4
    );
    crate::install();
    let module = llrm_mir::parse::module(&text).expect("parses");
    let profile = cpu::tuned_for(arch, cpu_name, size).expect("a cpu");
    let done = super::dag_function::selected(&module, "f", arch, profile, &[]).unwrap_or_else(|e| panic!("{}", e.0));
    done.body
        .blocks
        .iter()
        .flat_map(|block| block.insns.iter())
        .filter_map(|insn| insn.what.as_ref()?.name.as_ref().map(|name| name.to_string()))
        .collect()
}

fn m16(
    bits: u32,
    size: bool,
) -> Vec<String> {
    ops(&datalayout(llrm_x86_m16::DATALAYOUT_TOML), bits, &llrm_x86_m16::M16, size, "386")
}

#[test]
fn a_32_bit_pair_stays_two_shifts_at_m16_os() {
    let ops = m16(32, true);
    assert!(!ops.contains(&"and".to_owned()), "shl 16; shr 12 is 8 B, shl 4 and a 32-bit and 11 B: {ops:?}");
}

#[test]
fn a_16_bit_pair_stays_two_shifts_at_m16_os() {
    let ops = m16(16, true);
    assert!(!ops.contains(&"and".to_owned()), "shl 4; shr 1 is 5 B, shl 3 and an and 7 B: {ops:?}");
}

#[test]
fn the_pair_folds_to_a_mask_as_the_pin_does_at_m16_speed() {
    for bits in [16, 32] {
        let ops = m16(bits, false);
        assert!(ops.contains(&"and".to_owned()), "{bits} bits: {ops:?}");
    }
}

#[test]
fn the_pair_folds_to_a_mask_as_the_pin_does_at_m32_os() {
    let layout = datalayout(llrm_x86_m32::DATALAYOUT_TOML);
    let ops = ops(&layout, 32, &llrm_x86_m32::M32, true, "486");
    assert!(ops.contains(&"and".to_owned()), "{ops:?}");
}
