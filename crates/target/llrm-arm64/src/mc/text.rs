//! `Inst` in the syntax LLVM's assembler reads and its `AArch64InstPrinter`
//! writes: the canonical spelling of each class, not the preferred alias
//! (`subs xzr, x0, x1` and not `cmp x0, x1`).

use std::fmt;

use super::inst::*;

/// A general register `n` of `width` bits; number 31 is the stack pointer where
/// `sp`, else the zero register.
/// `b`, `h`, `s`, `d`: the lane of `v1.s[2]`.
fn lane_letter(lanes: Arrangement) -> &'static str {
    match lanes {
        Arrangement::B16 => "b",
        Arrangement::H8 => "h",
        Arrangement::S4 | Arrangement::S2 => "s",
        Arrangement::D2 => "d",
        Arrangement::B8 => "b",
        Arrangement::H4 => "h",
    }
}

fn gpr(
    register: Gpr,
    width: Width,
    sp: bool,
) -> String {
    match (register.0, width, sp) {
        (31, Width::X, true) => "sp".into(),
        (31, Width::W, true) => "wsp".into(),
        (31, Width::X, false) => "xzr".into(),
        (31, Width::W, false) => "wzr".into(),
        (n, Width::X, _) => format!("x{n}"),
        (n, Width::W, _) => format!("w{n}"),
    }
}

fn fpr(
    register: Vreg,
    size: FpSize,
) -> String {
    format!("{}{}", size.letter(), register.0)
}

fn sized(
    register: Vreg,
    bytes: u8,
) -> String {
    let letter = match bytes {
        1 => 'b',
        2 => 'h',
        4 => 's',
        8 => 'd',
        _ => 'q',
    };
    format!("{letter}{}", register.0)
}

fn shift_name(shift: Shift) -> &'static str {
    ["lsl", "lsr", "asr", "ror"][shift as usize]
}

fn extend_name(extend: Extend) -> &'static str {
    ["uxtb", "uxth", "uxtw", "uxtx", "sxtb", "sxth", "sxtw", "sxtx"][extend as usize]
}

/// A branch or address target, with the relocation specifier `at` asks for
/// (`@PAGE`, `@PAGEOFF`, `@GOTPAGE`...).
fn target(
    target: &Target,
    specifier: &str,
) -> String {
    match target {
        Target::Offset(bytes) => format!("#{bytes}"),
        Target::Label(name) => name.clone(),
        Target::Symbol { name, addend: 0 } => format!("{name}{specifier}"),
        Target::Symbol { name, addend } => format!("{name}{specifier}{addend:+}"),
    }
}

/// Whether a load or store at `imm` takes the scaled unsigned-offset form.
pub(super) fn scaled(
    imm: i64,
    bytes: u8,
) -> bool {
    imm >= 0 && imm % i64::from(bytes) == 0 && imm / i64::from(bytes) < 4096
}

fn memory_bytes(mem: &Memory) -> u8 {
    match mem {
        Memory::Int { bytes, .. } => *bytes,
        Memory::Fp { bytes, .. } => *bytes,
    }
}

fn memory_register(mem: &Memory) -> String {
    match mem {
        Memory::Int { width, reg, .. } => gpr(*reg, *width, false),
        Memory::Fp { bytes, reg } => sized(*reg, *bytes),
    }
}

fn memory_mnemonic(
    mem: &Memory,
    load: bool,
    unscaled: bool,
) -> String {
    let stem = match (load, unscaled) {
        (true, false) => "ldr",
        (false, false) => "str",
        (true, true) => "ldur",
        (false, true) => "stur",
    };
    match mem {
        Memory::Int { bytes, sign, .. } => {
            let signed = if *sign && load { "s" } else { "" };
            let size = match bytes {
                1 => "b",
                2 => "h",
                4 if *sign => "w",
                _ => "",
            };
            format!("{stem}{signed}{size}")
        }
        Memory::Fp { .. } => stem.to_owned(),
    }
}

fn address(
    addr: &Addr,
    bytes: u8,
) -> String {
    let base = |register: &Gpr| gpr(*register, Width::X, true);
    match addr {
        Addr::Offset { base: b, imm: 0 } => format!("[{}]", base(b)),
        Addr::Offset { base: b, imm } => format!("[{}, #{imm}]", base(b)),
        Addr::Pre { base: b, imm } => format!("[{}, #{imm}]!", base(b)),
        Addr::Post { base: b, imm } => format!("[{}], #{imm}", base(b)),
        Addr::Register { base: b, index, extend, shifted } => {
            let width = if matches!(extend, Extend::Uxtx | Extend::Sxtx) { Width::X } else { Width::W };
            let amount = if *shifted { format!(" #{}", bytes.trailing_zeros()) } else { String::new() };
            // An unshifted `lsl` is not written.
            let extension = match (extend, shifted) {
                (Extend::Uxtx, false) => String::new(),
                (Extend::Uxtx, true) => format!(", lsl{amount}"),
                _ => format!(", {}{amount}", extend_name(*extend)),
            };
            format!("[{}, {}{extension}]", base(b), gpr(*index, width, false))
        }
        Addr::Slot { slot, offset } => format!("[slot{slot}, #{offset}]"),
        Addr::PageOffset { base: b, target: to, got } => {
            format!("[{}, {}]", base(b), target(to, if *got { "@GOTPAGEOFF" } else { "@PAGEOFF" }))
        }
    }
}

impl fmt::Display for Inst {
    fn fmt(
        &self,
        out: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            Inst::AddSubImm { op, width, rd, rn, imm12, shift12 } => {
                let shift = if *shift12 { ", lsl #12" } else { "" };
                write!(
                    out,
                    "{} {}, {}, #{imm12}{shift}",
                    add_sub_name(*op),
                    gpr(*rd, *width, !op.set_flags),
                    gpr(*rn, *width, true)
                )
            }
            Inst::AddSubShifted { op, width, rd, rn, rm, shift, amount } => write!(
                out,
                "{} {}, {}, {}, {} #{amount}",
                add_sub_name(*op),
                gpr(*rd, *width, false),
                gpr(*rn, *width, false),
                gpr(*rm, *width, false),
                shift_name(*shift)
            ),
            Inst::AddSubExtended { op, width, rd, rn, rm, extend, amount } => {
                let wide = if matches!(extend, Extend::Uxtx | Extend::Sxtx) { Width::X } else { Width::W };
                write!(
                    out,
                    "{} {}, {}, {}, {} #{amount}",
                    add_sub_name(*op),
                    gpr(*rd, *width, !op.set_flags),
                    gpr(*rn, *width, true),
                    gpr(*rm, wide, false),
                    extend_name(*extend)
                )
            }
            Inst::AddPageOffset { rd, rn, target: to } => write!(
                out,
                "add {}, {}, {}",
                gpr(*rd, Width::X, true),
                gpr(*rn, Width::X, true),
                target(to, "@PAGEOFF")
            ),
            Inst::LogicImm { op, width, rd, rn, imm } => {
                let value = if *width == Width::W { u64::from(*imm as u32) } else { *imm };
                write!(
                    out,
                    "{} {}, {}, #{value:#x}",
                    logic_name(*op, false),
                    gpr(*rd, *width, *op != Logic::Ands),
                    gpr(*rn, *width, false)
                )
            }
            Inst::LogicShifted { op, invert, width, rd, rn, rm, shift, amount } => write!(
                out,
                "{} {}, {}, {}, {} #{amount}",
                logic_name(*op, *invert),
                gpr(*rd, *width, false),
                gpr(*rn, *width, false),
                gpr(*rm, *width, false),
                shift_name(*shift)
            ),
            Inst::MoveWide { op, width, rd, imm16, lsl } => {
                let name = match op {
                    Wide::Not => "movn",
                    Wide::Zero => "movz",
                    Wide::Keep => "movk",
                };
                write!(out, "{name} {}, #{imm16}, lsl #{lsl}", gpr(*rd, *width, false))
            }
            Inst::BitfieldMove { op, width, rd, rn, immr, imms } => {
                let name = match op {
                    Bitfield::Sbfm => "sbfm",
                    Bitfield::Bfm => "bfm",
                    Bitfield::Ubfm => "ubfm",
                };
                write!(out, "{name} {}, {}, #{immr}, #{imms}", gpr(*rd, *width, false), gpr(*rn, *width, false))
            }
            Inst::Extract { width, rd, rn, rm, lsb } => write!(
                out,
                "extr {}, {}, {}, #{lsb}",
                gpr(*rd, *width, false),
                gpr(*rn, *width, false),
                gpr(*rm, *width, false)
            ),
            Inst::Divide { op, width, rd, rn, rm } => {
                let name = ["udiv", "sdiv", "lsl", "lsr", "asr", "ror"][*op as usize];
                write!(
                    out,
                    "{name} {}, {}, {}",
                    gpr(*rd, *width, false),
                    gpr(*rn, *width, false),
                    gpr(*rm, *width, false)
                )
            }
            Inst::OneSource { op, width, rd, rn } => {
                let name = ["rbit", "rev16", "rev", "clz", "cls"][*op as usize];
                write!(out, "{name} {}, {}", gpr(*rd, *width, false), gpr(*rn, *width, false))
            }
            Inst::ThreeSource { op, width, rd, rn, rm, ra } => {
                let name = ["madd", "msub", "smaddl", "smsubl", "smulh", "umaddl", "umsubl", "umulh"][*op as usize];
                let (destination, source) = match op {
                    Mul3::Madd | Mul3::Msub => (*width, *width),
                    Mul3::Smaddl | Mul3::Smsubl | Mul3::Umaddl | Mul3::Umsubl => (Width::X, Width::W),
                    Mul3::Smulh | Mul3::Umulh => (Width::X, Width::X),
                };
                write!(
                    out,
                    "{name} {}, {}, {}",
                    gpr(*rd, destination, false),
                    gpr(*rn, source, false),
                    gpr(*rm, source, false)
                )?;
                if !matches!(op, Mul3::Smulh | Mul3::Umulh) {
                    write!(out, ", {}", gpr(*ra, destination, false))?;
                }
                Ok(())
            }
            Inst::CondSelect { op, width, rd, rn, rm, cond } => {
                let name = ["csel", "csinc", "csinv", "csneg"][*op as usize];
                write!(
                    out,
                    "{name} {}, {}, {}, {cond}",
                    gpr(*rd, *width, false),
                    gpr(*rn, *width, false),
                    gpr(*rm, *width, false)
                )
            }
            Inst::AddCarry { op, width, rd, rn, rm } => {
                let name = match (op.subtract, op.set_flags) {
                    (false, false) => "adc",
                    (false, true) => "adcs",
                    (true, false) => "sbc",
                    (true, true) => "sbcs",
                };
                write!(
                    out,
                    "{name} {}, {}, {}",
                    gpr(*rd, *width, false),
                    gpr(*rn, *width, false),
                    gpr(*rm, *width, false)
                )
            }
            Inst::CondCompare { negate, width, rn, rm_or_imm, nzcv, cond } => {
                let name = if *negate { "ccmn" } else { "ccmp" };
                let second = match rm_or_imm {
                    CcOperand::Reg(rm) => gpr(*rm, *width, false),
                    CcOperand::Imm5(imm) => format!("#{imm}"),
                };
                write!(out, "{name} {}, {second}, #{nzcv}, {cond}", gpr(*rn, *width, false))
            }
            Inst::Branch { link, target: to } => write!(out, "{} {}", if *link { "bl" } else { "b" }, target(to, "")),
            Inst::BranchCond { cond, target: to } => write!(out, "b.{cond} {}", target(to, "")),
            Inst::CompareBranch { nonzero, width, rt, target: to } => {
                write!(out, "{} {}, {}", if *nonzero { "cbnz" } else { "cbz" }, gpr(*rt, *width, false), target(to, ""))
            }
            Inst::TestBranch { nonzero, rt, bit, target: to } => {
                let width = if *bit >= 32 { Width::X } else { Width::W };
                write!(
                    out,
                    "{} {}, #{bit}, {}",
                    if *nonzero { "tbnz" } else { "tbz" },
                    gpr(*rt, width, false),
                    target(to, "")
                )
            }
            Inst::BranchReg { link, rn } => {
                write!(out, "{} {}", if *link { "blr" } else { "br" }, gpr(*rn, Width::X, false))
            }
            Inst::Mark(mark) => write!(out, "# {mark:?}"),
            Inst::Label(name) => write!(out, "{name}:"),
            Inst::Cfi(cfi) => {
                use llrm_object::assembler::Cfi;
                let name = |register: &u16| super::unwind::register_label(*register).replace('x', "w");
                match cfi {
                    Cfi::DefCfa { register, offset } => {
                        let name = if *register == super::unwind::SP { "wsp".to_owned() } else { name(register) };
                        write!(out, ".cfi_def_cfa {name}, {offset}")
                    }
                    Cfi::DefCfaRegister { register } => write!(out, ".cfi_def_cfa_register {}", name(register)),
                    Cfi::DefCfaOffset { offset } => write!(out, ".cfi_def_cfa_offset {offset}"),
                    Cfi::Offset { register, offset } => write!(out, ".cfi_offset {}, {offset}", name(register)),
                    Cfi::Restore { register } => write!(out, ".cfi_restore {}", name(register)),
                }
            }
            Inst::Ret { rn } => write!(out, "ret {}", gpr(*rn, Width::X, false)),
            Inst::Load { mem, addr, .. } => memory_text(out, mem, addr, true),
            Inst::Store { mem, addr, .. } => memory_text(out, mem, addr, false),
            Inst::LoadPair { first, second, addr } => pair_text(out, first, second, addr, true),
            Inst::StorePair { first, second, addr } => pair_text(out, first, second, addr, false),
            Inst::Adr { page, rd, target: to, got } => {
                write!(
                    out,
                    "{} {}, {}",
                    if *page { "adrp" } else { "adr" },
                    gpr(*rd, Width::X, false),
                    target(
                        to,
                        match (page, got) {
                            (true, true) => "@GOTPAGE",
                            (true, false) => "@PAGE",
                            _ => "",
                        }
                    )
                )
            }
            Inst::FpUnary { op, size, rd, rn } => {
                let name = match op {
                    FpUnary::Mov => "fmov",
                    FpUnary::Abs => "fabs",
                    FpUnary::Neg => "fneg",
                    FpUnary::Sqrt => "fsqrt",
                    FpUnary::Rint(Rounding::Nearest) => "frintn",
                    FpUnary::Rint(Rounding::Up) => "frintp",
                    FpUnary::Rint(Rounding::Down) => "frintm",
                    FpUnary::Rint(Rounding::Zero) => "frintz",
                    FpUnary::Rint(Rounding::Away) => "frinta",
                    FpUnary::Rint(Rounding::Exact) => "frintx",
                    FpUnary::Rint(Rounding::Current) => "frinti",
                };
                write!(out, "{name} {}, {}", fpr(*rd, *size), fpr(*rn, *size))
            }
            Inst::VectorMov { rd, rn } => write!(out, "mov v{}.16b, v{}.16b", rd.0, rn.0),
            Inst::VectorBinary { op, lanes, rd, rn, rm } => {
                let suffix = lanes.suffix();
                write!(out, "{} v{}.{suffix}, v{}.{suffix}, v{}.{suffix}", op.mnemonic(), rd.0, rn.0, rm.0)
            }
            Inst::VectorShift { op, lanes, rd, rn, amount } => {
                let name = match op {
                    VectorShift::Shl => "shl",
                    VectorShift::Ushr => "ushr",
                    VectorShift::Sshr => "sshr",
                    VectorShift::Usra => "usra",
                    VectorShift::Ssra => "ssra",
                };
                let suffix = lanes.suffix();
                write!(out, "{name} v{}.{suffix}, v{}.{suffix}, #{amount}", rd.0, rn.0)
            }
            Inst::VectorLongShift { op, lane, high, rd, rn, amount } => {
                write!(
                    out,
                    "{}{} v{}.{}, v{}.{}, #{amount}",
                    op.mnemonic(),
                    if *high { "2" } else { "" },
                    rd.0,
                    lane.wide_suffix(),
                    rn.0,
                    lane.narrow_suffix(*high)
                )
            }
            Inst::VectorLong { op, lane, high, rd, rn, rm } => {
                // `uaddw` has a wide first operand; `umull` a narrow one.
                let first = if op.adds_wide() { lane.wide_suffix() } else { lane.narrow_suffix(*high) };
                write!(
                    out,
                    "{}{} v{}.{}, v{}.{first}, v{}.{}",
                    op.mnemonic(),
                    if *high { "2" } else { "" },
                    rd.0,
                    lane.wide_suffix(),
                    rn.0,
                    rm.0,
                    lane.narrow_suffix(*high)
                )
            }
            Inst::VectorNot { quad, rd, rn } => {
                let suffix = if *quad { "16b" } else { "8b" };
                write!(out, "mvn v{}.{suffix}, v{}.{suffix}", rd.0, rn.0)
            }
            Inst::VectorCompare { op, lanes, quad, rd, rn, rm } => {
                let suffix = lanes.suffix_of(*quad);
                write!(out, "{} v{}.{suffix}, v{}.{suffix}, v{}.{suffix}", op.mnemonic(), rd.0, rn.0, rm.0)
            }
            Inst::VectorCompareZero { op, lanes, quad, rd, rn } => {
                let suffix = lanes.suffix_of(*quad);
                let zero = if op.is_float() { "0.0" } else { "0" };
                write!(out, "{} v{}.{suffix}, v{}.{suffix}, #{zero}", op.mnemonic(), rd.0, rn.0)
            }
            Inst::VectorBitSelect { op, quad, rd, rn, rm } => {
                let suffix = if *quad { "16b" } else { "8b" };
                write!(out, "{} v{}.{suffix}, v{}.{suffix}, v{}.{suffix}", op.mnemonic(), rd.0, rn.0, rm.0)
            }
            Inst::VectorBsp { quad, rd, mask, rn, rm } => {
                let suffix = if *quad { "16b" } else { "8b" };
                write!(out, "bsp v{}.{suffix}, v{}.{suffix}, v{}.{suffix}, v{}.{suffix}", rd.0, mask.0, rn.0, rm.0)
            }
            Inst::VectorFpBinary { op, lanes, rd, rn, rm } => {
                let suffix = lanes.suffix();
                write!(out, "{} v{}.{suffix}, v{}.{suffix}, v{}.{suffix}", op.mnemonic(), rd.0, rn.0, rm.0)
            }
            Inst::VectorMulAcc { op, lanes, rd, rn, rm } => {
                let suffix = lanes.suffix();
                write!(out, "{} v{}.{suffix}, v{}.{suffix}, v{}.{suffix}", op.mnemonic(), rd.0, rn.0, rm.0)
            }
            Inst::VectorFma { op, lanes, rd, rn, rm } => {
                let suffix = lanes.suffix();
                write!(out, "{} v{}.{suffix}, v{}.{suffix}, v{}.{suffix}", op.mnemonic(), rd.0, rn.0, rm.0)
            }
            Inst::VectorInsGpr { lanes, rd, rn, index } => {
                let lane = lane_letter(*lanes);
                let width = if *lanes == Arrangement::D2 { Width::X } else { Width::W };
                write!(out, "ins v{}.{lane}[{index}], {}", rd.0, gpr(*rn, width, false))
            }
            Inst::VectorFmaLane { op, lanes, rd, rn, rm, index } => {
                let (suffix, lane) = (lanes.suffix(), lane_letter(*lanes));
                write!(out, "{} v{}.{suffix}, v{}.{suffix}, v{}.{lane}[{index}]", op.mnemonic(), rd.0, rn.0, rm.0)
            }
            Inst::ScalarFmaLane { op, lanes, rd, rn, rm, index } => {
                let (scalar, lane) = if *lanes == Arrangement::D2 { ('d', 'd') } else { ('s', 's') };
                write!(out, "{} {scalar}{}, {scalar}{}, v{}.{lane}[{index}]", op.mnemonic(), rd.0, rn.0, rm.0)
            }
            Inst::VectorPermute { kind, lanes, rd, rn, rm } => {
                let name = kind.mnemonic();
                let s = lanes.suffix();
                write!(out, "{name} v{}.{s}, v{}.{s}, v{}.{s}", rd.0, rn.0, rm.0)
            }
            Inst::VectorNarrow { high, by, wide, rd, rn } => {
                let two = if *high { "2" } else { "" };
                let (name, amount) = match by {
                    Narrowing::Shift(amount) => ("shrn", format!(", #{amount}")),
                    Narrowing::Truncate => ("xtn", String::new()),
                    Narrowing::Float => ("fcvtn", String::new()),
                };
                write!(out, "{name}{two} v{}.{}, v{}.{}{amount}", rd.0, wide.narrowed(*high), rn.0, wide.suffix())
            }
            Inst::VectorFpWiden { high, wide, rd, rn } => {
                let two = if *high { "2" } else { "" };
                write!(out, "fcvtl{two} v{}.{}, v{}.{}", rd.0, wide.suffix(), rn.0, wide.narrowed(*high))
            }
            Inst::VectorFmulLane { lanes, rd, rn, rm, index } => {
                let (suffix, lane) = (lanes.suffix(), lane_letter(*lanes));
                write!(out, "fmul v{}.{suffix}, v{}.{suffix}, v{}.{lane}[{index}]", rd.0, rn.0, rm.0)
            }
            Inst::ScalarFmulLane { lanes, rd, rn, rm, index } => {
                let (scalar, lane) = if *lanes == Arrangement::D2 { ('d', 'd') } else { ('s', 's') };
                write!(out, "fmul {scalar}{}, {scalar}{}, v{}.{lane}[{index}]", rd.0, rn.0, rm.0)
            }
            Inst::VectorMulLane { rd, rn, rm, index } => {
                write!(out, "mul v{}.4s, v{}.4s, v{}.s[{index}]", rd.0, rn.0, rm.0)
            }
            Inst::VectorStoreLane { lanes, rt, index, base, step } => {
                let at = gpr(*base, Width::X, true);
                write!(out, "st1 {{ v{}.{} }}[{index}], [{at}]", rt.0, lane_letter(*lanes))?;
                match step {
                    Some(Gpr(31)) => {
                        let bytes = match lane_letter(*lanes) {
                            "b" => 1,
                            "h" => 2,
                            "s" => 4,
                            _ => 8,
                        };
                        write!(out, ", #{bytes}")
                    }
                    Some(step) => write!(out, ", {}", gpr(*step, Width::X, false)),
                    None => Ok(()),
                }
            }
            Inst::VectorLoadReplicate { lanes, rt, base } => {
                write!(out, "ld1r {{ v{}.{} }}, [{}]", rt.0, lanes.suffix(), gpr(*base, Width::X, true))
            }
            Inst::VectorUmov { lanes, rd, rn, index } => {
                let lane = lane_letter(*lanes);
                let width = if *lanes == Arrangement::D2 { Width::X } else { Width::W };
                write!(out, "umov {}, v{}.{lane}[{index}]", gpr(*rd, width, false), rn.0)
            }
            Inst::VectorSmov { lanes, wide, rd, rn, index } => {
                let width = if *wide { Width::X } else { Width::W };
                write!(out, "smov {}, v{}.{}[{index}]", gpr(*rd, width, false), rn.0, lane_letter(*lanes))
            }
            Inst::VectorInsLane { lanes, rd, rn, index, src } => {
                let lane = lane_letter(*lanes);
                write!(out, "ins v{}.{lane}[{index}], v{}.{lane}[{src}]", rd.0, rn.0)
            }
            Inst::VectorDupScalar { lanes, rd, rn, index } => {
                let lane = lane_letter(*lanes);
                write!(out, "mov {lane}{}, v{}.{lane}[{index}]", rd.0, rn.0)
            }
            Inst::VectorReduce { op, lanes, rd, rn } => {
                write!(out, "{} {}{}, v{}.{}", op.mnemonic(), lane_letter(*lanes), rd.0, rn.0, lanes.suffix())
            }
            Inst::VectorDupLane { lanes, rd, rn, index } => {
                let lane = lane_letter(*lanes);
                write!(out, "dup v{}.{}, v{}.{lane}[{index}]", rd.0, lanes.suffix(), rn.0)
            }
            Inst::VectorIntUnary { op, lanes, rd, rn } => {
                let suffix = lanes.suffix();
                write!(out, "{} v{}.{suffix}, v{}.{suffix}", op.mnemonic(), rd.0, rn.0)
            }
            Inst::VectorLoadLane { lanes, rt, index, base } => {
                write!(out, "ld1 {{ v{}.{} }}[{index}], [{}]", rt.0, lane_letter(*lanes), gpr(*base, Width::X, true))
            }
            Inst::VectorLoadStructure { count, lanes, rt, base }
            | Inst::VectorStoreStructure { count, lanes, rt, base } => {
                let name = if matches!(self, Inst::VectorLoadStructure { .. }) { "ld" } else { "st" };
                let list: Vec<String> =
                    (0..u32::from(*count)).map(|at| format!("v{}.{}", rt.in_run(at).0, lanes.suffix())).collect();
                write!(out, "{name}{count} {{ {} }}, [{}]", list.join(", "), gpr(*base, Width::X, true))
            }
            Inst::VectorFpUnary { op, lanes, rd, rn } => {
                let suffix = lanes.suffix();
                write!(out, "{} v{}.{suffix}, v{}.{suffix}", op.mnemonic(), rd.0, rn.0)
            }
            Inst::FpBinary { op, size, rd, rn, rm } => {
                let name =
                    ["fmul", "fdiv", "fadd", "fsub", "fmax", "fmin", "fmaxnm", "fminnm", "fnmul", "fabd"][*op as usize];
                write!(out, "{name} {}, {}, {}", fpr(*rd, *size), fpr(*rn, *size), fpr(*rm, *size))
            }
            Inst::FpFused { op, size, rd, rn, rm, ra } => {
                let name = ["fmadd", "fmsub", "fnmadd", "fnmsub"][*op as usize];
                write!(out, "{name} {}, {}, {}, {}", fpr(*rd, *size), fpr(*rn, *size), fpr(*rm, *size), fpr(*ra, *size))
            }
            Inst::FpCompare { signalling, size, rn, rm } => {
                let name = if *signalling { "fcmpe" } else { "fcmp" };
                match rm {
                    Some(rm) => write!(out, "{name} {}, {}", fpr(*rn, *size), fpr(*rm, *size)),
                    None => write!(out, "{name} {}, #0.0", fpr(*rn, *size)),
                }
            }
            Inst::FpCondCompare { size, rn, rm, nzcv, cond } => {
                write!(out, "fccmp {}, {}, #{nzcv}, {cond}", fpr(*rn, *size), fpr(*rm, *size))
            }
            Inst::FpSelect { size, rd, rn, rm, cond } => {
                write!(out, "fcsel {}, {}, {}, {cond}", fpr(*rd, *size), fpr(*rn, *size), fpr(*rm, *size))
            }
            Inst::VectorFill { rd, fill } => match fill {
                Fill::Zero => write!(out, "movi.2d v{}, #0", rd.0),
                Fill::Byte(byte) => write!(out, "movi.16b v{}, #{byte}", rd.0),
                Fill::Byte8(byte) => write!(out, "movi.8b v{}, #{byte}", rd.0),
                Fill::Float(lanes, imm8) => {
                    write!(out, "fmov.{} v{}, #{}", lanes.suffix(), rd.0, fp_immediate_value(*imm8))
                }
                Fill::Dup(arrangement, source) => {
                    let width = if matches!(arrangement, Arrangement::D2) { Width::X } else { Width::W };
                    write!(out, "dup.{} v{}, {}", arrangement.suffix(), rd.0, gpr(*source, width, false))
                }
                Fill::Imm { invert, shape, imm8 } => {
                    let (name, arrangement, shift) = match shape {
                        ImmShape::H8(shift) => ("lsl", "8h", shift),
                        ImmShape::S4(shift) => ("lsl", "4s", shift),
                        ImmShape::S2(shift) => ("lsl", "2s", shift),
                        ImmShape::H4(shift) => ("lsl", "4h", shift),
                        ImmShape::S4Msl(shift) => ("msl", "4s", shift),
                    };
                    let mnemonic = if *invert { "mvni" } else { "movi" };
                    if *shift == 0 {
                        write!(out, "{mnemonic}.{arrangement} v{}, #{imm8}", rd.0)
                    } else {
                        write!(out, "{mnemonic}.{arrangement} v{}, #{imm8}, {name} #{shift}", rd.0)
                    }
                }
                Fill::Mask(imm8) => {
                    let mask =
                        (0..8).fold(0u64, |all, bit| all | if imm8 >> bit & 1 != 0 { 0xff << (8 * bit) } else { 0 });
                    write!(out, "movi.2d v{}, #{mask:#x}", rd.0)
                }
                Fill::MaskD(imm8) => {
                    let mask =
                        (0..8).fold(0u64, |all, bit| all | if imm8 >> bit & 1 != 0 { 0xff << (8 * bit) } else { 0 });
                    write!(out, "movi d{}, #{mask:#x}", rd.0)
                }
            },
            Inst::FpMoveImm { size, rd, imm8 } => {
                write!(out, "fmov {}, #{}", fpr(*rd, *size), fp_immediate_value(*imm8))
            }
            Inst::FpLaneToFp { signed, size, rd, rn } => {
                write!(out, "{} {}, {}", if *signed { "scvtf" } else { "ucvtf" }, fpr(*rd, *size), fpr(*rn, *size))
            }
            Inst::FpToLane { signed, size, rd, rn } => {
                write!(out, "{} {}, {}", if *signed { "fcvtzs" } else { "fcvtzu" }, fpr(*rd, *size), fpr(*rn, *size))
            }
            Inst::FpToFp { to, from, rd, rn } => write!(out, "fcvt {}, {}", fpr(*rd, *to), fpr(*rn, *from)),
            Inst::FpInt { op, width, size, gpr: g, fpr: f } => {
                let name = match op {
                    FpConvert::ToFp { signed: true } => "scvtf",
                    FpConvert::ToFp { signed: false } => "ucvtf",
                    FpConvert::ToIntZero { signed: true } => "fcvtzs",
                    FpConvert::ToIntZero { signed: false } => "fcvtzu",
                    FpConvert::Bits { .. } => "fmov",
                };
                let to_fp = matches!(op, FpConvert::ToFp { .. } | FpConvert::Bits { to_fp: true });
                if to_fp {
                    write!(out, "{name} {}, {}", fpr(*f, *size), gpr(*g, *width, false))
                } else {
                    write!(out, "{name} {}, {}", gpr(*g, *width, false), fpr(*f, *size))
                }
            }
            Inst::FpFixed { op, width, size, gpr: g, fpr: f, fbits } => {
                let name = match op {
                    FpConvert::ToFp { signed: true } => "scvtf",
                    FpConvert::ToFp { signed: false } => "ucvtf",
                    FpConvert::ToIntZero { signed: true } => "fcvtzs",
                    _ => "fcvtzu",
                };
                if matches!(op, FpConvert::ToFp { .. }) {
                    write!(out, "{name} {}, {}, #{fbits}", fpr(*f, *size), gpr(*g, *width, false))
                } else {
                    write!(out, "{name} {}, {}, #{fbits}", gpr(*g, *width, false), fpr(*f, *size))
                }
            }
            Inst::Svc { imm16 } => write!(out, "svc #{imm16}"),
            Inst::Atomic { op, size, acquire, release, rs, rt, rn } => {
                let width = if *size == 3 { Width::X } else { Width::W };
                let suffix = ["b", "h", "", ""][usize::from(*size).min(3)];
                let order = format!("{}{}", if *acquire { "a" } else { "" }, if *release { "l" } else { "" });
                let base = gpr(*rn, Width::X, true);
                match op {
                    Atomic::Ldar => write!(out, "ldar{suffix} {}, [{base}]", gpr(*rt, width, false)),
                    Atomic::Ldapr => write!(out, "ldapr{suffix} {}, [{base}]", gpr(*rt, width, false)),
                    Atomic::Stlr => write!(out, "stlr{suffix} {}, [{base}]", gpr(*rt, width, false)),
                    Atomic::Cas => {
                        write!(
                            out,
                            "cas{order}{suffix} {}, {}, [{base}]",
                            gpr(*rs, width, false),
                            gpr(*rt, width, false)
                        )
                    }
                    other => {
                        let name = match other {
                            Atomic::Swp => "swp",
                            Atomic::Ldadd => "ldadd",
                            Atomic::Ldclr => "ldclr",
                            Atomic::Ldeor => "ldeor",
                            Atomic::Ldset => "ldset",
                            Atomic::Ldsmax => "ldsmax",
                            Atomic::Ldsmin => "ldsmin",
                            _ if *other == Atomic::Ldumax => "ldumax",
                            _ => "ldumin",
                        };
                        write!(
                            out,
                            "{name}{order}{suffix} {}, {}, [{base}]",
                            gpr(*rs, width, false),
                            gpr(*rt, width, false)
                        )
                    }
                }
            }
            Inst::Dmb { barrier } => write!(
                out,
                "dmb {}",
                match barrier {
                    Barrier::Ish => "ish",
                    Barrier::IshLd => "ishld",
                    Barrier::IshSt => "ishst",
                }
            ),
            Inst::Brk { imm16 } => write!(out, "brk #{imm16}"),
            Inst::Word { word } => write!(out, ".inst {word:#010x}"),
            Inst::Nop => out.write_str("nop"),
            Inst::Prefetch { op, base } => write!(out, "prfm #{op}, [{}]", gpr(*base, Width::X, true)),
        }
    }
}

fn add_sub_name(op: AddSub) -> &'static str {
    match (op.subtract, op.set_flags) {
        (false, false) => "add",
        (false, true) => "adds",
        (true, false) => "sub",
        (true, true) => "subs",
    }
}

fn logic_name(
    op: Logic,
    invert: bool,
) -> &'static str {
    match (op, invert) {
        (Logic::And, false) => "and",
        (Logic::And, true) => "bic",
        (Logic::Orr, false) => "orr",
        (Logic::Orr, true) => "orn",
        (Logic::Eor, false) => "eor",
        (Logic::Eor, true) => "eon",
        (Logic::Ands, false) => "ands",
        (Logic::Ands, true) => "bics",
    }
}

/// The value an 8-bit floating-point immediate code stands for, spelled as the
/// assembler reads it.
fn fp_immediate_value(imm8: u8) -> String {
    let sign = if imm8 & 0x80 != 0 { -1.0 } else { 1.0 };
    let exponent = i32::from(((imm8 >> 4) & 0x7) ^ 0x4) - 3;
    let mantissa = 1.0 + f64::from(imm8 & 0xF) / 16.0;
    format!("{:?}", sign * mantissa * f64::powi(2.0, exponent))
}

fn memory_text(
    out: &mut fmt::Formatter<'_>,
    mem: &Memory,
    addr: &Addr,
    load: bool,
) -> fmt::Result {
    let bytes = memory_bytes(mem);
    let unscaled = matches!(addr, Addr::Offset { imm, .. } if !scaled(*imm, bytes));
    write!(out, "{} {}, {}", memory_mnemonic(mem, load, unscaled), memory_register(mem), address(addr, bytes))
}

fn pair_text(
    out: &mut fmt::Formatter<'_>,
    first: &Memory,
    second: &Memory,
    addr: &Addr,
    load: bool,
) -> fmt::Result {
    write!(
        out,
        "{} {}, {}, {}",
        if load { "ldp" } else { "stp" },
        memory_register(first),
        memory_register(second),
        address(addr, memory_bytes(first))
    )
}
