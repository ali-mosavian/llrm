//! Scalar floating-point and vector-register forms. A name is the mnemonic,
//! the size letters (`S`, `D`, `H`; `W`, `X` for the general register of a
//! conversion) and the form (`r` registers, `i` an immediate).

use llrm_support::hash::HashMap;

use super::*;
use crate::mc::inst::Cond;
use crate::mc::inst::{
    Arrangement, Fill, FpBinary, FpConvert, FpFused, FpSize, FpUnary, ImmShape, MulAcc, NarrowLane, Narrowing, Permute,
    Rounding, SMOV_FORMS, VectorFma, VectorFpOp, VectorFpUnary, VectorIntUnary, VectorLongOp, VectorOp, VectorReduce,
    VectorShift,
};
use crate::vector_forms::VectorForm;

const UNARY: [(FpUnary, &str); 11] = [
    (FpUnary::Mov, "FMOV"),
    (FpUnary::Abs, "FABS"),
    (FpUnary::Neg, "FNEG"),
    (FpUnary::Sqrt, "FSQRT"),
    (FpUnary::Rint(Rounding::Nearest), "FRINTN"),
    (FpUnary::Rint(Rounding::Up), "FRINTP"),
    (FpUnary::Rint(Rounding::Down), "FRINTM"),
    (FpUnary::Rint(Rounding::Zero), "FRINTZ"),
    (FpUnary::Rint(Rounding::Away), "FRINTA"),
    (FpUnary::Rint(Rounding::Exact), "FRINTX"),
    (FpUnary::Rint(Rounding::Current), "FRINTI"),
];
const BINARY: [(FpBinary, &str); 10] = [
    (FpBinary::Mul, "FMUL"),
    (FpBinary::Div, "FDIV"),
    (FpBinary::Add, "FADD"),
    (FpBinary::Sub, "FSUB"),
    (FpBinary::Max, "FMAX"),
    (FpBinary::Min, "FMIN"),
    (FpBinary::MaxNm, "FMAXNM"),
    (FpBinary::MinNm, "FMINNM"),
    (FpBinary::Nmul, "FNMUL"),
    (FpBinary::Abd, "FABD"),
];
const FUSED: [(FpFused, &str); 4] =
    [(FpFused::Madd, "FMADD"), (FpFused::Msub, "FMSUB"), (FpFused::Nmadd, "FNMADD"), (FpFused::Nmsub, "FNMSUB")];
/// The conversions between a general and a float register (`FMOV` is by
/// direction, the letter order tells it).
const CONVERT: [(FpConvert, &str); 4] = [
    (FpConvert::ToFp { signed: true }, "SCVTF"),
    (FpConvert::ToFp { signed: false }, "UCVTF"),
    (FpConvert::ToIntZero { signed: true }, "FCVTZS"),
    (FpConvert::ToIntZero { signed: false }, "FCVTZU"),
];

fn bits(size: FpSize) -> u32 {
    match size {
        FpSize::S => 32,
        FpSize::D => 64,
        FpSize::H => 16,
    }
}

fn size_letter(size: FpSize) -> char {
    match size {
        FpSize::S => 'S',
        FpSize::D => 'D',
        FpSize::H => 'H',
    }
}

fn size_named(letter: char) -> FpSize {
    match letter {
        'S' => FpSize::S,
        'D' => FpSize::D,
        _ => FpSize::H,
    }
}

fn f(
    register: Vreg,
    size: FpSize,
) -> Loc {
    vreg_loc(register, bits(size))
}

fn named<T: Copy + PartialEq>(
    table: &[(T, &'static str)],
    one: T,
) -> &'static str {
    table.iter().find(|(each, _)| *each == one).expect("a listed mnemonic").1
}

/// The entry of `table` whose mnemonic is the longest prefix of `name`
/// (`FMAXNM` over `FMAX`), and what follows it.
fn prefix<'a, T: Copy>(
    table: &[(T, &'static str)],
    name: &'a str,
) -> Option<(T, &'a str)> {
    table
        .iter()
        .filter(|(_, mnemonic)| name.starts_with(mnemonic))
        .max_by_key(|(_, mnemonic)| mnemonic.len())
        .map(|(one, mnemonic)| (*one, &name[mnemonic.len()..]))
}

/// `rest` as its size letters and form: `Dr` is ("D", "r").
fn letters(rest: &str) -> (&str, &str) {
    rest.split_at(rest.find(|c: char| c.is_ascii_lowercase()).unwrap_or(rest.len()))
}

fn to_fp(op: FpConvert) -> bool {
    matches!(op, FpConvert::ToFp { .. } | FpConvert::Bits { to_fp: true })
}

/// The lanes in the name of a by-element form (`FMLAv2i32_indexed`).
fn by_element(lanes: Arrangement) -> &'static str {
    match lanes {
        Arrangement::D2 => "2i64",
        Arrangement::S2 => "2i32",
        _ => "4i32",
    }
}

pub(super) fn to(inst: &Inst) -> Option<Semantics> {
    Some(match inst {
        Inst::FpUnary { op, size, rd, rn } => semantics(
            if *op == FpUnary::Mov { Operation::Move } else { Operation::Unary },
            format!("{}{}r", named(&UNARY, *op), size_letter(*size)),
            vec![f(*rd, *size)],
            vec![f(*rn, *size)],
            None,
        ),
        Inst::VectorMov { rd, rn } => {
            semantics(Operation::Move, "ORRv16b", vec![vreg_loc(*rd, 128)], vec![vreg_loc(*rn, 128)], None)
        }
        Inst::VectorBinary { op, lanes, rd, rn, rm } => semantics(
            Operation::Binary,
            vector_op_name(*op, *lanes),
            vec![vreg_loc(*rd, 128)],
            vec![vreg_loc(*rn, 128), vreg_loc(*rm, 128)],
            None,
        ),
        Inst::VectorShift { op, lanes, rd, rn, amount } => semantics(
            Operation::Binary,
            format!(
                "{}v{}_shift",
                match op {
                    VectorShift::Shl => "SHL",
                    VectorShift::Ushr => "USHR",
                    VectorShift::Sshr => "SSHR",
                    VectorShift::Usra => "USRA",
                    VectorShift::Ssra => "SSRA",
                },
                lane_name(*lanes)
            ),
            vec![vreg_loc(*rd, 128)],
            if op.accumulates() {
                vec![vreg_loc(*rd, 128), vreg_loc(*rn, 128), imm(i64::from(*amount))]
            } else {
                vec![vreg_loc(*rn, 128), imm(i64::from(*amount))]
            },
            None,
        ),
        Inst::VectorLongShift { op, lane, high, rd, rn, amount } => semantics(
            Operation::Binary,
            long_name(*op, *lane, *high),
            vec![vreg_loc(*rd, 128)],
            vec![vreg_loc(*rn, if *high { 128 } else { 64 }), imm(i64::from(*amount))],
            None,
        ),
        Inst::VectorFpWiden { high, wide, rd, rn } => semantics(
            Operation::Unary,
            format!("FCVTL{}", narrow_name(*wide, *high)),
            vec![vreg_loc(*rd, 128)],
            vec![vreg_loc(*rn, if *high { 128 } else { 64 })],
            None,
        ),
        Inst::VectorLong { op, lane, high, rd, rn, rm } => {
            let narrow = if *high { 128 } else { 64 };
            let mut sources = vec![vreg_loc(*rn, if op.adds_wide() { 128 } else { narrow }), vreg_loc(*rm, narrow)];
            if op.accumulates() {
                sources.insert(0, vreg_loc(*rd, 128));
            }
            semantics(
                if op.accumulates() { Operation::FloatMultiplyAdd } else { Operation::Binary },
                long_name(*op, *lane, *high),
                vec![vreg_loc(*rd, 128)],
                sources,
                None,
            )
        }
        Inst::VectorNot { quad, rd, rn } => {
            let bits = if *quad { 128 } else { 64 };
            semantics(
                Operation::Unary,
                if *quad { "NOTv16i8" } else { "NOTv8i8" },
                vec![vreg_loc(*rd, bits)],
                vec![vreg_loc(*rn, bits)],
                None,
            )
        }
        Inst::VectorCompare { op, lanes, quad, rd, rn, rm } => {
            let bits = if *quad { 128 } else { 64 };
            semantics(
                Operation::Binary,
                vector_form_name(VectorForm::Compare { op: *op, lanes: *lanes, quad: *quad }),
                vec![vreg_loc(*rd, bits)],
                vec![vreg_loc(*rn, bits), vreg_loc(*rm, bits)],
                None,
            )
        }
        Inst::VectorCompareZero { op, lanes, quad, rd, rn } => {
            let bits = if *quad { 128 } else { 64 };
            semantics(
                Operation::Unary,
                vector_form_name(VectorForm::CompareZero { op: *op, lanes: *lanes, quad: *quad }),
                vec![vreg_loc(*rd, bits)],
                vec![vreg_loc(*rn, bits)],
                None,
            )
        }
        Inst::VectorBitSelect { op, quad, rd, rn, rm } => {
            let bits = if *quad { 128 } else { 64 };
            semantics(
                Operation::FloatMultiplyAdd,
                vector_form_name(VectorForm::BitSelect { op: *op, quad: *quad }),
                vec![vreg_loc(*rd, bits)],
                vec![vreg_loc(*rd, bits), vreg_loc(*rn, bits), vreg_loc(*rm, bits)],
                None,
            )
        }
        Inst::VectorBsp { quad, rd, mask, rn, rm } => {
            let bits = if *quad { 128 } else { 64 };
            semantics(
                Operation::FloatMultiplyAdd,
                vector_form_name(VectorForm::Bsp { quad: *quad }),
                vec![vreg_loc(*rd, bits)],
                vec![vreg_loc(*mask, bits), vreg_loc(*rn, bits), vreg_loc(*rm, bits)],
                None,
            )
        }
        Inst::VectorMulAcc { op, lanes, rd, rn, rm } => semantics(
            Operation::MultiplyAdd,
            format!("{}v{}", op.mnemonic().to_uppercase(), lane_name(*lanes)),
            vec![vreg_loc(*rd, 128)],
            vec![vreg_loc(*rd, 128), vreg_loc(*rn, 128), vreg_loc(*rm, 128)],
            None,
        ),
        Inst::VectorFma { op, lanes, rd, rn, rm } => semantics(
            Operation::FloatMultiplyAdd,
            vector_fp_name(op.mnemonic(), *lanes),
            vec![vreg_loc(*rd, 128)],
            vec![vreg_loc(*rd, 128), vreg_loc(*rn, 128), vreg_loc(*rm, 128)],
            None,
        ),
        Inst::VectorInsGpr { lanes, rd, rn, index } => {
            let width = if *lanes == Arrangement::D2 { Width::X } else { Width::W };
            semantics(
                Operation::Move,
                format!("INSv{}gpr", ins_lane(*lanes)),
                vec![vreg_loc(*rd, 128)],
                vec![vreg_loc(*rd, 128), imm(i64::from(*index)), gpr_loc(*rn, width)],
                None,
            )
        }
        Inst::VectorFmaLane { op, lanes, rd, rn, rm, index } => semantics(
            Operation::FloatMultiplyAdd,
            format!("{}v{}_indexed", op.mnemonic().to_uppercase(), by_element(*lanes)),
            vec![vreg_loc(*rd, 128)],
            vec![vreg_loc(*rd, 128), vreg_loc(*rn, 128), vreg_loc(*rm, 128), imm(i64::from(*index))],
            None,
        ),
        Inst::ScalarFmaLane { op, lanes, rd, rn, rm, index } => {
            let bits = lanes.lane_bits();
            semantics(
                Operation::FloatMultiplyAdd,
                format!(
                    "{}v1{}_indexed",
                    op.mnemonic().to_uppercase(),
                    if *lanes == Arrangement::D2 { "i64" } else { "i32" }
                ),
                vec![vreg_loc(*rd, bits)],
                vec![vreg_loc(*rd, bits), vreg_loc(*rn, bits), vreg_loc(*rm, 128), imm(i64::from(*index))],
                None,
            )
        }
        Inst::VectorPermute { kind, lanes, rd, rn, rm } => semantics(
            Operation::Binary,
            permute_name(*kind, *lanes),
            vec![vreg_loc(*rd, 128)],
            vec![vreg_loc(*rn, 128), vreg_loc(*rm, 128)],
            None,
        ),
        Inst::VectorNarrow { high, by, wide, rd, rn } => {
            let mut sources =
                if *high { vec![vreg_loc(*rd, 128), vreg_loc(*rn, 128)] } else { vec![vreg_loc(*rn, 128)] };
            let narrow = narrow_name(*wide, *high);
            let name = match by {
                Narrowing::Shift(amount) => {
                    sources.push(imm(i64::from(*amount)));
                    format!("SHRN{narrow}_shift")
                }
                Narrowing::Truncate => format!("XTN{narrow}"),
                Narrowing::Float => format!("FCVTN{narrow}"),
            };
            semantics(
                if sources.len() > 1 { Operation::Binary } else { Operation::Unary },
                name,
                vec![vreg_loc(*rd, if *high { 128 } else { 64 })],
                sources,
                None,
            )
        }
        Inst::VectorFmulLane { lanes, rd, rn, rm, index } => semantics(
            Operation::Binary,
            format!("FMULv{}_indexed", by_element(*lanes)),
            vec![vreg_loc(*rd, 128)],
            vec![vreg_loc(*rn, 128), vreg_loc(*rm, 128), imm(i64::from(*index))],
            None,
        ),
        Inst::ScalarFmulLane { lanes, rd, rn, rm, index } => {
            let bits = lanes.lane_bits();
            semantics(
                Operation::Binary,
                format!("FMULv1{}_indexed", if *lanes == Arrangement::D2 { "i64" } else { "i32" }),
                vec![vreg_loc(*rd, bits)],
                vec![vreg_loc(*rn, bits), vreg_loc(*rm, 128), imm(i64::from(*index))],
                None,
            )
        }
        Inst::VectorMulLane { rd, rn, rm, index } => semantics(
            Operation::Binary,
            "MULv4i32_indexed".to_string(),
            vec![vreg_loc(*rd, 128)],
            vec![vreg_loc(*rn, 128), vreg_loc(*rm, 128), imm(i64::from(*index))],
            None,
        ),
        Inst::VectorSmov { lanes, wide, rd, rn, index } => {
            let name = SMOV_FORMS.iter().find(|form| form.1 == *lanes && form.2 == *wide).expect("an SMOV row").0;
            let width = if *wide { Width::X } else { Width::W };
            semantics(
                Operation::Move,
                name.to_string(),
                vec![gpr_loc(*rd, width)],
                vec![vreg_loc(*rn, 128), imm(i64::from(*index))],
                None,
            )
        }
        Inst::VectorUmov { lanes, rd, rn, index } => {
            let width = if *lanes == Arrangement::D2 { Width::X } else { Width::W };
            semantics(
                Operation::Move,
                format!("UMOVv{}", ins_lane(*lanes)),
                vec![gpr_loc(*rd, width)],
                vec![vreg_loc(*rn, 128), imm(i64::from(*index))],
                None,
            )
        }
        Inst::VectorInsLane { lanes, rd, rn, index, src } => semantics(
            Operation::Move,
            format!("INSv{}lane", ins_lane(*lanes)),
            vec![vreg_loc(*rd, 128)],
            vec![vreg_loc(*rd, 128), imm(i64::from(*index)), vreg_loc(*rn, 128), imm(i64::from(*src))],
            None,
        ),
        Inst::VectorDupScalar { lanes, rd, rn, index } => semantics(
            Operation::Move,
            format!("DUP{}", ins_lane(*lanes)),
            vec![vreg_loc(*rd, 64)],
            vec![vreg_loc(*rn, 128), imm(i64::from(*index))],
            None,
        ),
        Inst::VectorReduce { op, lanes, rd, rn } => semantics(
            Operation::Unary,
            reduce_name(*op, *lanes),
            vec![vreg_loc(*rd, lanes.lane_bits())],
            vec![vreg_loc(*rn, 128)],
            None,
        ),
        Inst::VectorDupLane { lanes, rd, rn, index } => semantics(
            Operation::Move,
            format!("DUPv{}lane", lane_name(*lanes)),
            vec![vreg_loc(*rd, 128)],
            vec![vreg_loc(*rn, 128), imm(i64::from(*index))],
            None,
        ),
        Inst::VectorFpBinary { op, lanes, rd, rn, rm } => semantics(
            Operation::Binary,
            vector_fp_name(op.mnemonic(), *lanes),
            vec![vreg_loc(*rd, 128)],
            vec![vreg_loc(*rn, 128), vreg_loc(*rm, 128)],
            None,
        ),
        Inst::VectorIntUnary { op, lanes, rd, rn } => semantics(
            Operation::Unary,
            vector_int_unary_name(*op, *lanes),
            vec![vreg_loc(*rd, 128)],
            vec![vreg_loc(*rn, 128)],
            None,
        ),
        Inst::VectorFpUnary { op, lanes, rd, rn } => semantics(
            Operation::Unary,
            vector_fp_name(op.mnemonic(), *lanes),
            vec![vreg_loc(*rd, 128)],
            vec![vreg_loc(*rn, 128)],
            None,
        ),
        Inst::FpBinary { op, size, rd, rn, rm } => semantics(
            Operation::Binary,
            format!("{}{}rr", named(&BINARY, *op), size_letter(*size)),
            vec![f(*rd, *size)],
            vec![f(*rn, *size), f(*rm, *size)],
            None,
        ),
        Inst::FpFused { op, size, rd, rn, rm, ra } => semantics(
            Operation::FloatMultiplyAdd,
            format!("{}{}rrr", named(&FUSED, *op), size_letter(*size)),
            vec![f(*rd, *size)],
            vec![f(*rn, *size), f(*rm, *size), f(*ra, *size)],
            None,
        ),
        Inst::FpCompare { signalling, size, rn, rm } => {
            let mut sources = vec![f(*rn, *size)];
            sources.extend(rm.map(|rm| f(rm, *size)));
            semantics(
                Operation::Compare,
                format!(
                    "{}{}{}",
                    if *signalling { "FCMPE" } else { "FCMP" },
                    size_letter(*size),
                    if rm.is_some() { "rr" } else { "rz" }
                ),
                vec![],
                sources,
                None,
            )
        }
        Inst::FpCondCompare { size, rn, rm, nzcv, cond } => semantics(
            Operation::ConditionalCompare,
            format!("FCCMP{}rr", size_letter(*size)),
            vec![],
            vec![f(*rn, *size), f(*rm, *size), imm(i64::from(*nzcv)), imm(position(&super::integer::CONDS, *cond))],
            None,
        ),
        Inst::FpSelect { size, rd, rn, rm, cond } => semantics(
            Operation::Select,
            format!("FCSEL{}rrr", size_letter(*size)),
            vec![f(*rd, *size)],
            vec![f(*rn, *size), f(*rm, *size), imm(position(&super::integer::CONDS, *cond))],
            None,
        ),
        Inst::FpMoveImm { size, rd, imm8 } => semantics(
            Operation::Move,
            format!("FMOV{}i", size_letter(*size)),
            vec![f(*rd, *size)],
            vec![imm(i64::from(*imm8))],
            None,
        ),
        Inst::FpLaneToFp { signed, size, rd, rn } => semantics(
            Operation::Unary,
            format!("{}CVTFv1i{}", if *signed { 'S' } else { 'U' }, if *size == FpSize::D { 64 } else { 32 }),
            vec![f(*rd, *size)],
            vec![f(*rn, *size)],
            None,
        ),
        Inst::FpToLane { signed, size, rd, rn } => semantics(
            Operation::Unary,
            format!("FCVTZ{}v1i{}", if *signed { 'S' } else { 'U' }, if *size == FpSize::D { 64 } else { 32 }),
            vec![f(*rd, *size)],
            vec![f(*rn, *size)],
            None,
        ),
        Inst::FpToFp { to, from, rd, rn } => semantics(
            Operation::Unary,
            format!("FCVT{}{}r", size_letter(*to), size_letter(*from)),
            vec![f(*rd, *to)],
            vec![f(*rn, *from)],
            None,
        ),
        Inst::FpInt { op, width, size, gpr, fpr } => {
            let (mnemonic, letters) = convert_name(*op, *width, *size);
            let (g, fp) = (gpr_loc(*gpr, *width), f(*fpr, *size));
            let (dest, source) = if to_fp(*op) { (fp, g) } else { (g, fp) };
            semantics(Operation::Unary, format!("{mnemonic}{letters}r"), vec![dest], vec![source], None)
        }
        Inst::FpFixed { op, width, size, gpr, fpr, fbits } => {
            let (mnemonic, letters) = convert_name(*op, *width, *size);
            let (g, fp) = (gpr_loc(*gpr, *width), f(*fpr, *size));
            let (dest, source) = if to_fp(*op) { (fp, g) } else { (g, fp) };
            semantics(
                Operation::Unary,
                format!("{mnemonic}{letters}ri"),
                vec![dest],
                vec![source, imm(i64::from(*fbits))],
                None,
            )
        }
        Inst::VectorFill { rd, fill } => {
            let (name, sources) = match fill {
                // `MOVIv2d_ns` of 0: a literal the width of the register, as
                // the coalescer asks of an instruction it makes again.
                Fill::Zero => ("MOVIv2d_ns".to_string(), vec![Loc::Imm(Imm { value: 0, width: 16, address: None })]),
                Fill::Byte(byte) => ("MOVIv16b".to_string(), vec![imm(i64::from(*byte))]),
                Fill::Byte8(byte) => ("MOVIv8b_ns".to_string(), vec![imm(i64::from(*byte))]),
                Fill::Dup(arrangement, register) => {
                    let width = if matches!(arrangement, Arrangement::D2) { Width::X } else { Width::W };
                    (dup_name(*arrangement).to_string(), vec![gpr_loc(*register, width)])
                }
                Fill::Imm { invert, shape, imm8 } => {
                    let (lanes, shift) = match shape {
                        ImmShape::H8(shift) => ("8i16", shift),
                        ImmShape::S4(shift) => ("4i32", shift),
                        ImmShape::S2(shift) => ("2i32", shift),
                        ImmShape::H4(shift) => ("4i16", shift),
                        ImmShape::S4Msl(shift) => ("4s_msl", shift),
                    };
                    let stem = if *invert { "MVNI" } else { "MOVI" };
                    (format!("{stem}v{lanes}"), vec![imm(i64::from(*imm8)), imm(i64::from(*shift))])
                }
                Fill::Mask(imm8) => (
                    "MOVIv2d_ns".to_string(),
                    vec![Loc::Imm(Imm { value: i64::from(*imm8), width: 16, address: None })],
                ),
                Fill::MaskD(imm8) => ("MOVID".to_string(), vec![imm(i64::from(*imm8))]),
                Fill::Float(lanes, imm8) => (lanes.float_fill().to_string(), vec![imm(i64::from(*imm8))]),
            };
            let width = if fill.is_quad() { 128 } else { 64 };
            semantics(Operation::Move, name, vec![vreg_loc(*rd, width)], sources, None)
        }
        _ => return None,
    })
}

/// The mnemonic of a conversion and its size letters in the order its name
/// states them: the destination's first for `FMOV`, else the general
/// register's width then the float size.
fn convert_name(
    op: FpConvert,
    width: Width,
    size: FpSize,
) -> (&'static str, String) {
    let (w, s) = (width_letter(width), size_letter(size));
    match op {
        FpConvert::Bits { to_fp: true } => ("FMOV", format!("{s}{w}")),
        FpConvert::Bits { to_fp: false } => ("FMOV", format!("{w}{s}")),
        other => (named(&CONVERT, other), format!("{w}{s}")),
    }
}

/// The form of `dup v.<arrangement>, w`: the pin's name for it (the
/// sixteen-byte one is the producer's older spelling).
fn dup_name(arrangement: Arrangement) -> &'static str {
    match arrangement {
        Arrangement::B16 => "DUPv16b",
        Arrangement::H8 => "DUPv8i16gpr",
        Arrangement::S4 => "DUPv4i32gpr",
        Arrangement::D2 => "DUPv2i64gpr",
        Arrangement::B8 => "DUPv8i8gpr",
        Arrangement::H4 => "DUPv4i16gpr",
        Arrangement::S2 => "DUPv2i32gpr",
    }
}

/// `v16i8`, `v8i16`, `v4i32`, `v2i64`: the lanes as the pin's opcode names
/// spell them.
fn lane_name(lanes: Arrangement) -> &'static str {
    match lanes {
        Arrangement::B16 => "16i8",
        Arrangement::H8 => "8i16",
        Arrangement::S4 => "4i32",
        Arrangement::D2 => "2i64",
        Arrangement::B8 => "8i8",
        Arrangement::H4 => "4i16",
        Arrangement::S2 => "2i32",
    }
}

/// `USHLLv8i8_shift`, `UADDWv16i8_v8i16`, `SMULLv4i16_v4i32`: the narrow
/// operand's arrangement, and the result's for all but the shift.
fn long_name(
    op: VectorLongOp,
    lane: NarrowLane,
    high: bool,
) -> String {
    let narrow = match (lane, high) {
        (NarrowLane::B, false) => "8i8",
        (NarrowLane::B, true) => "16i8",
        (NarrowLane::H, false) => "4i16",
        (NarrowLane::H, true) => "8i16",
        (NarrowLane::S, false) => "2i32",
        (NarrowLane::S, true) => "4i32",
    };
    let stem = op.mnemonic().to_uppercase();
    if op.is_shift() {
        return format!("{stem}v{narrow}_shift");
    }
    let wide = match lane {
        NarrowLane::B => "8i16",
        NarrowLane::H => "4i32",
        NarrowLane::S => "2i64",
    };
    format!("{stem}v{narrow}_v{wide}")
}

const LONG_OPS: [VectorLongOp; 10] = [
    VectorLongOp::Ushll,
    VectorLongOp::Sshll,
    VectorLongOp::Uaddl,
    VectorLongOp::Saddl,
    VectorLongOp::Uaddw,
    VectorLongOp::Saddw,
    VectorLongOp::Umull,
    VectorLongOp::Smull,
    VectorLongOp::Umlal,
    VectorLongOp::Smlal,
];

/// The pin's name of a compare or bit-select form that has one.
fn vector_form_name(form: VectorForm) -> String {
    crate::vector_forms::name_of(form).expect("an emitted form has a name")
}

/// `FADDv4f32`, `FNEGv2f64`.
fn vector_fp_name(
    mnemonic: &str,
    lanes: Arrangement,
) -> String {
    let lanes = match lanes {
        Arrangement::D2 => "2f64",
        Arrangement::S2 => "2f32",
        _ => "4f32",
    };
    format!("{}v{lanes}", mnemonic.to_uppercase())
}

/// `UZP1v8i16`: the pin's name of a permute.
fn permute_name(
    kind: Permute,
    lanes: Arrangement,
) -> String {
    let lanes = match lanes {
        Arrangement::B16 => "v16i8",
        Arrangement::H8 => "v8i16",
        Arrangement::S4 => "v4i32",
        Arrangement::D2 => "v2i64",
        Arrangement::B8 => "v8i8",
        Arrangement::H4 => "v4i16",
        Arrangement::S2 => "v2i32",
    };
    format!("{}{lanes}", kind.stem())
}

/// `v8i8`, `v16i8`, `v4i16`, ...: the narrow arrangement of an `xtn` or
/// the source of a `sshll`, as the pin names it.
fn narrow_name(
    wide: Arrangement,
    high: bool,
) -> &'static str {
    match (wide, high) {
        (Arrangement::H8, false) => "v8i8",
        (Arrangement::H8, true) => "v16i8",
        (Arrangement::S4, false) => "v4i16",
        (Arrangement::S4, true) => "v8i16",
        (Arrangement::D2, false) => "v2i32",
        (Arrangement::D2, true) => "v4i32",
        (Arrangement::B16 | Arrangement::B8, _) => unreachable!("no lane is narrower than a byte"),
        (other, high) => narrow_name(other.full(), high),
    }
}

/// `i8`, `i16`, `i32`, `i64`: the lane of an `INSvi32lane`.
fn ins_lane(lanes: Arrangement) -> &'static str {
    match lanes {
        Arrangement::B16 => "i8",
        Arrangement::H8 => "i16",
        Arrangement::S4 | Arrangement::S2 => "i32",
        Arrangement::D2 => "i64",
        Arrangement::B8 => "i8",
        Arrangement::H4 => "i16",
    }
}

/// `ADDVv4i32v`, `SMAXVv16i8v`, `ADDPv2i64p`.
fn reduce_name(
    op: VectorReduce,
    lanes: Arrangement,
) -> String {
    match op {
        VectorReduce::Addp => format!("ADDPv{}p", lane_name(lanes)),
        _ => format!("{}Vv{}v", op.mnemonic()[..op.mnemonic().len() - 1].to_uppercase(), lane_name(lanes)),
    }
}

const VECTOR_REDUCES: [VectorReduce; 6] = [
    VectorReduce::Addv,
    VectorReduce::Smaxv,
    VectorReduce::Sminv,
    VectorReduce::Umaxv,
    VectorReduce::Uminv,
    VectorReduce::Addp,
];

const VECTOR_FP_OPS: [VectorFpOp; 4] = [VectorFpOp::Add, VectorFpOp::Sub, VectorFpOp::Mul, VectorFpOp::Div];
const VECTOR_FP_UNARY: [VectorFpUnary; 7] = [
    VectorFpUnary::Neg,
    VectorFpUnary::Abs,
    VectorFpUnary::Scvtf,
    VectorFpUnary::Ucvtf,
    VectorFpUnary::Fcvtzs,
    VectorFpUnary::Fcvtzu,
    VectorFpUnary::Sqrt,
];

/// `ADDv8i16`, `ANDv16i8`, `USHLv4i32`.
fn vector_op_name(
    op: VectorOp,
    lanes: Arrangement,
) -> String {
    let stem = op.mnemonic().to_uppercase();
    format!("{stem}v{}", lane_name(lanes))
}

fn vector_int_unary_name(
    op: VectorIntUnary,
    lanes: Arrangement,
) -> String {
    format!("{}v{}", op.mnemonic().to_uppercase(), lane_name(lanes))
}

const VECTOR_INT_UNARY: [VectorIntUnary; 5] =
    [VectorIntUnary::Neg, VectorIntUnary::Abs, VectorIntUnary::Cnt, VectorIntUnary::Clz, VectorIntUnary::Rbit];

const VECTOR_OPS: [VectorOp; 19] = [
    VectorOp::Add,
    VectorOp::Sub,
    VectorOp::Mul,
    VectorOp::And,
    VectorOp::Bic,
    VectorOp::Orr,
    VectorOp::Orn,
    VectorOp::Eor,
    VectorOp::Ushl,
    VectorOp::Sshl,
    VectorOp::Smax,
    VectorOp::Smin,
    VectorOp::Umax,
    VectorOp::Umin,
    VectorOp::Sqadd,
    VectorOp::Uqadd,
    VectorOp::Sqsub,
    VectorOp::Uqsub,
    VectorOp::Addp,
];
const ARRANGEMENTS: [Arrangement; 4] = [Arrangement::B16, Arrangement::H8, Arrangement::S4, Arrangement::D2];
/// The arrangements of the integer operations (three-same, shifts), which
/// also have the 64-bit forms.
const OP_ARRANGEMENTS: [Arrangement; 7] = [
    Arrangement::B16,
    Arrangement::H8,
    Arrangement::S4,
    Arrangement::D2,
    Arrangement::B8,
    Arrangement::H4,
    Arrangement::S2,
];

/// A named form of the vector operations whose names are spelled from a
/// mnemonic and an arrangement, with what it takes to make the instruction.
#[derive(Clone, Copy)]
enum Form {
    MulAcc(MulAcc, Arrangement),
    Fma(VectorFma, Arrangement),
    FmaLane(VectorFma, Arrangement),
    ScalarFmaLane(VectorFma, Arrangement),
    Narrow(Narrowing, Arrangement, bool),
    FpWiden(Arrangement, bool),
    Shrn(Arrangement, bool),
    Permute(Permute, Arrangement),
    FmulLane(Arrangement),
    ScalarFmulLane(Arrangement),
    Reduce(VectorReduce, Arrangement),
    InsGpr(Arrangement),
    Umov(Arrangement),
    InsLane(Arrangement),
    DupScalar(Arrangement),
    DupLane(Arrangement),
    FpBinary(VectorFpOp, Arrangement),
    FpUnary(VectorFpUnary, Arrangement),
    Binary(VectorOp, Arrangement),
    IntUnary(VectorIntUnary, Arrangement),
    Long(VectorLongOp, NarrowLane, bool),
    Shift(VectorShift, Arrangement),
}

/// Every name of [`Form`], spelled once. A name two forms spell goes to the
/// one listed first, as the chain of comparisons it replaces answered.
fn forms() -> &'static HashMap<String, Form> {
    static FORMS: std::sync::OnceLock<HashMap<String, Form>> = std::sync::OnceLock::new();
    FORMS.get_or_init(|| {
        let mut table = HashMap::default();
        let mut add = |name: String, form: Form| {
            table.entry(name).or_insert(form);
        };
        for lanes in OP_ARRANGEMENTS.into_iter().filter(|lanes| *lanes != Arrangement::D2) {
            for op in [MulAcc::Add, MulAcc::Sub] {
                add(format!("{}v{}", op.mnemonic().to_uppercase(), lane_name(lanes)), Form::MulAcc(op, lanes));
            }
        }
        for lanes in [Arrangement::S4, Arrangement::D2, Arrangement::S2] {
            for op in [VectorFma::Add, VectorFma::Sub] {
                add(vector_fp_name(op.mnemonic(), lanes), Form::Fma(op, lanes));
            }
        }
        for lanes in [Arrangement::S4, Arrangement::S2, Arrangement::D2] {
            for op in [VectorFma::Add, VectorFma::Sub] {
                let lane = by_element(lanes);
                add(format!("{}v{lane}_indexed", op.mnemonic().to_uppercase()), Form::FmaLane(op, lanes));
            }
        }
        for lanes in [Arrangement::S4, Arrangement::D2] {
            for op in [VectorFma::Add, VectorFma::Sub] {
                let lane = if lanes == Arrangement::D2 { "i64" } else { "i32" };
                add(format!("{}v1{lane}_indexed", op.mnemonic().to_uppercase()), Form::ScalarFmaLane(op, lanes));
            }
        }
        for (wide, high) in [
            (Arrangement::H8, false),
            (Arrangement::H8, true),
            (Arrangement::S4, false),
            (Arrangement::S4, true),
            (Arrangement::D2, false),
            (Arrangement::D2, true),
        ] {
            let narrow = narrow_name(wide, high);
            add(format!("XTN{narrow}"), Form::Narrow(Narrowing::Truncate, wide, high));
            add(format!("SHRN{narrow}_shift"), Form::Shrn(wide, high));
            if wide == Arrangement::D2 {
                add(format!("FCVTN{narrow}"), Form::Narrow(Narrowing::Float, wide, high));
                add(format!("FCVTL{narrow}"), Form::FpWiden(wide, high));
            }
        }
        for kind in Permute::ALL {
            for lanes in OP_ARRANGEMENTS {
                add(permute_name(kind, lanes), Form::Permute(kind, lanes));
            }
        }
        for lanes in [Arrangement::S4, Arrangement::S2, Arrangement::D2] {
            add(format!("FMULv{}_indexed", by_element(lanes)), Form::FmulLane(lanes));
        }
        for lanes in [Arrangement::S4, Arrangement::D2] {
            let lane = if lanes == Arrangement::D2 { "i64" } else { "i32" };
            add(format!("FMULv1{lane}_indexed"), Form::ScalarFmulLane(lanes));
        }
        for op in VECTOR_REDUCES {
            for lanes in OP_ARRANGEMENTS {
                add(reduce_name(op, lanes), Form::Reduce(op, lanes));
            }
        }
        for lanes in ARRANGEMENTS {
            add(format!("INSv{}gpr", ins_lane(lanes)), Form::InsGpr(lanes));
            add(format!("UMOVv{}", ins_lane(lanes)), Form::Umov(lanes));
            add(format!("INSv{}lane", ins_lane(lanes)), Form::InsLane(lanes));
            add(format!("DUP{}", ins_lane(lanes)), Form::DupScalar(lanes));
        }
        // Named by the whole arrangement, so the 64-bit forms are apart.
        for lanes in OP_ARRANGEMENTS {
            add(format!("DUPv{}lane", lane_name(lanes)), Form::DupLane(lanes));
        }
        for lanes in [Arrangement::S4, Arrangement::D2, Arrangement::S2] {
            for op in VECTOR_FP_OPS {
                add(vector_fp_name(op.mnemonic(), lanes), Form::FpBinary(op, lanes));
            }
            for op in VECTOR_FP_UNARY {
                add(vector_fp_name(op.mnemonic(), lanes), Form::FpUnary(op, lanes));
            }
        }
        for op in VECTOR_OPS {
            for lanes in OP_ARRANGEMENTS.into_iter().filter(|lanes| op.has_lanes(*lanes)) {
                add(vector_op_name(op, lanes), Form::Binary(op, lanes));
            }
        }
        for op in VECTOR_INT_UNARY {
            for lanes in OP_ARRANGEMENTS.into_iter().filter(|lanes| op.has_lanes(*lanes)) {
                add(vector_int_unary_name(op, lanes), Form::IntUnary(op, lanes));
            }
        }
        for op in LONG_OPS {
            for lane in [NarrowLane::B, NarrowLane::H, NarrowLane::S] {
                for high in [false, true] {
                    add(long_name(op, lane, high), Form::Long(op, lane, high));
                }
            }
        }
        for (stem, op) in [
            ("SHL", VectorShift::Shl),
            ("USHR", VectorShift::Ushr),
            ("SSHR", VectorShift::Sshr),
            ("USRA", VectorShift::Usra),
            ("SSRA", VectorShift::Ssra),
        ] {
            for lanes in OP_ARRANGEMENTS {
                add(format!("{stem}v{}_shift", lane_name(lanes)), Form::Shift(op, lanes));
            }
        }
        table
    })
}

impl Form {
    /// The instruction the form names, from the operation's `dest` and
    /// sources `s`.
    fn build(
        self,
        dest: Option<&Loc>,
        s: &[Loc],
    ) -> Option<Inst> {
        Some(match self {
            Form::MulAcc(op, lanes) => {
                Inst::VectorMulAcc { op, lanes, rd: vreg_of(dest?), rn: vreg_of(&s[1]), rm: vreg_of(&s[2]) }
            }
            Form::Fma(op, lanes) => {
                Inst::VectorFma { op, lanes, rd: vreg_of(dest?), rn: vreg_of(&s[1]), rm: vreg_of(&s[2]) }
            }
            Form::FmaLane(op, lanes) => Inst::VectorFmaLane {
                op,
                lanes,
                rd: vreg_of(dest?),
                rn: vreg_of(&s[1]),
                rm: vreg_of(&s[2]),
                index: value_of(&s[3]) as u8,
            },
            Form::ScalarFmaLane(op, lanes) => Inst::ScalarFmaLane {
                op,
                lanes,
                rd: vreg_of(dest?),
                rn: vreg_of(&s[1]),
                rm: vreg_of(&s[2]),
                index: value_of(&s[3]) as u8,
            },
            Form::Narrow(by, wide, high) => {
                Inst::VectorNarrow { high, by, wide, rd: vreg_of(dest?), rn: vreg_of(s.last()?) }
            }
            Form::FpWiden(wide, high) => Inst::VectorFpWiden { high, wide, rd: vreg_of(dest?), rn: vreg_of(&s[0]) },
            Form::Shrn(wide, high) => {
                let at = usize::from(high);
                Inst::VectorNarrow {
                    high,
                    by: Narrowing::Shift(value_of(&s[at + 1]) as u8),
                    wide,
                    rd: vreg_of(dest?),
                    rn: vreg_of(&s[at]),
                }
            }
            Form::Permute(kind, lanes) => {
                Inst::VectorPermute { kind, lanes, rd: vreg_of(dest?), rn: vreg_of(&s[0]), rm: vreg_of(&s[1]) }
            }
            Form::FmulLane(lanes) => Inst::VectorFmulLane {
                lanes,
                rd: vreg_of(dest?),
                rn: vreg_of(&s[0]),
                rm: vreg_of(&s[1]),
                index: value_of(&s[2]) as u8,
            },
            Form::ScalarFmulLane(lanes) => Inst::ScalarFmulLane {
                lanes,
                rd: vreg_of(dest?),
                rn: vreg_of(&s[0]),
                rm: vreg_of(&s[1]),
                index: value_of(&s[2]) as u8,
            },
            Form::Reduce(op, lanes) => Inst::VectorReduce { op, lanes, rd: vreg_of(dest?), rn: vreg_of(&s[0]) },
            Form::InsGpr(lanes) => {
                Inst::VectorInsGpr { lanes, rd: vreg_of(dest?), rn: gpr_of(&s[2]), index: value_of(&s[1]) as u8 }
            }
            Form::Umov(lanes) => {
                Inst::VectorUmov { lanes, rd: gpr_of(dest?), rn: vreg_of(&s[0]), index: value_of(&s[1]) as u8 }
            }
            Form::InsLane(lanes) => Inst::VectorInsLane {
                lanes,
                rd: vreg_of(dest?),
                rn: vreg_of(&s[2]),
                index: value_of(&s[1]) as u8,
                src: value_of(&s[3]) as u8,
            },
            Form::DupScalar(lanes) => {
                Inst::VectorDupScalar { lanes, rd: vreg_of(dest?), rn: vreg_of(&s[0]), index: value_of(&s[1]) as u8 }
            }
            Form::DupLane(lanes) => {
                Inst::VectorDupLane { lanes, rd: vreg_of(dest?), rn: vreg_of(&s[0]), index: value_of(&s[1]) as u8 }
            }
            Form::FpBinary(op, lanes) => {
                Inst::VectorFpBinary { op, lanes, rd: vreg_of(dest?), rn: vreg_of(&s[0]), rm: vreg_of(&s[1]) }
            }
            Form::FpUnary(op, lanes) => Inst::VectorFpUnary { op, lanes, rd: vreg_of(dest?), rn: vreg_of(&s[0]) },
            Form::Binary(op, lanes) => {
                Inst::VectorBinary { op, lanes, rd: vreg_of(dest?), rn: vreg_of(&s[0]), rm: vreg_of(&s[1]) }
            }
            Form::IntUnary(op, lanes) => Inst::VectorIntUnary { op, lanes, rd: vreg_of(dest?), rn: vreg_of(&s[0]) },
            Form::Long(op, lane, high) if op.is_shift() => Inst::VectorLongShift {
                op,
                lane,
                high,
                rd: vreg_of(dest?),
                rn: vreg_of(&s[0]),
                amount: value_of(&s[1]) as u8,
            },
            Form::Long(op, lane, high) => {
                // The accumulating forms list the tied `rd` first.
                let at = usize::from(op.accumulates());
                Inst::VectorLong { op, lane, high, rd: vreg_of(dest?), rn: vreg_of(&s[at]), rm: vreg_of(&s[at + 1]) }
            }
            Form::Shift(op, lanes) => {
                let at = usize::from(op.accumulates());
                Inst::VectorShift {
                    op,
                    lanes,
                    rd: vreg_of(dest?),
                    rn: vreg_of(&s[at]),
                    amount: value_of(&s[at + 1]) as u8,
                }
            }
        })
    }
}

pub(super) fn back(what: &Semantics) -> Option<Inst> {
    super::FLOAT_PROBES.with(|c| c.set(c.get() + 1));
    let name = what.name.as_deref()?;
    let (dest, s) = (what.dests.first(), &what.sources);
    if name == "NOTv16i8" || name == "NOTv8i8" {
        return Some(Inst::VectorNot { quad: name == "NOTv16i8", rd: vreg_of(dest?), rn: vreg_of(&s[0]) });
    }
    if let Some(form) = crate::vector_forms::parse(name) {
        let rd = vreg_of(dest?);
        return Some(match form {
            VectorForm::Compare { op, lanes, quad } => {
                Inst::VectorCompare { op, lanes, quad, rd, rn: vreg_of(&s[0]), rm: vreg_of(&s[1]) }
            }
            VectorForm::CompareZero { op, lanes, quad } => {
                Inst::VectorCompareZero { op, lanes, quad, rd, rn: vreg_of(&s[0]) }
            }
            VectorForm::BitSelect { op, quad } => {
                Inst::VectorBitSelect { op, quad, rd, rn: vreg_of(&s[1]), rm: vreg_of(&s[2]) }
            }
            VectorForm::Bsp { quad } => {
                Inst::VectorBsp { quad, rd, mask: vreg_of(&s[0]), rn: vreg_of(&s[1]), rm: vreg_of(&s[2]) }
            }
        });
    }
    if let Some(form) = forms().get(name) {
        return form.build(dest, s);
    }
    if name == "MULv4i32_indexed" {
        return Some(Inst::VectorMulLane {
            rd: vreg_of(dest?),
            rn: vreg_of(&s[0]),
            rm: vreg_of(&s[1]),
            index: value_of(&s[2]) as u8,
        });
    }
    if let Some(&(_, lanes, wide)) = SMOV_FORMS.iter().find(|form| form.0 == name) {
        return Some(Inst::VectorSmov {
            lanes,
            wide,
            rd: gpr_of(dest?),
            rn: vreg_of(&s[0]),
            index: value_of(&s[1]) as u8,
        });
    }
    if let Some(lanes) = Arrangement::of_float_fill(name) {
        return Some(Inst::VectorFill { rd: vreg_of(dest?), fill: Fill::Float(lanes, value_of(&s[0]) as u8) });
    }
    match name {
        "ORRv16b" => return Some(Inst::VectorMov { rd: vreg_of(dest?), rn: vreg_of(&s[0]) }),
        "MOVIv8b_ns" => return Some(Inst::VectorFill { rd: vreg_of(dest?), fill: Fill::Byte8(value_of(&s[0]) as u8) }),
        "MOVIv16b" => return Some(Inst::VectorFill { rd: vreg_of(dest?), fill: Fill::Byte(value_of(&s[0]) as u8) }),
        "MOVIv2d_ns" => {
            let fill = if value_of(&s[0]) == 0 { Fill::Zero } else { Fill::Mask(value_of(&s[0]) as u8) };
            return Some(Inst::VectorFill { rd: vreg_of(dest?), fill });
        }
        "MOVID" => return Some(Inst::VectorFill { rd: vreg_of(dest?), fill: Fill::MaskD(value_of(&s[0]) as u8) }),
        "SCVTFv1i32" | "UCVTFv1i32" | "SCVTFv1i64" | "UCVTFv1i64" => {
            let size = if name.ends_with("64") { FpSize::D } else { FpSize::S };
            return Some(Inst::FpLaneToFp {
                signed: name.starts_with('S'),
                size,
                rd: vreg_of(dest?),
                rn: vreg_of(&s[0]),
            });
        }
        "FCVTZSv1i32" | "FCVTZUv1i32" | "FCVTZSv1i64" | "FCVTZUv1i64" => {
            let size = if name.ends_with("64") { FpSize::D } else { FpSize::S };
            return Some(Inst::FpToLane {
                signed: name.starts_with("FCVTZS"),
                size,
                rd: vreg_of(dest?),
                rn: vreg_of(&s[0]),
            });
        }
        _ => {}
    }
    if let Some(arrangement) = [
        Arrangement::B16,
        Arrangement::H8,
        Arrangement::S4,
        Arrangement::D2,
        Arrangement::B8,
        Arrangement::H4,
        Arrangement::S2,
    ]
    .into_iter()
    .find(|one| name == dup_name(*one))
    {
        return Some(Inst::VectorFill { rd: vreg_of(dest?), fill: Fill::Dup(arrangement, gpr_of(&s[0])) });
    }
    for (stem, invert) in [("MOVI", false), ("MVNI", true)] {
        let Some(lanes) = name.strip_prefix(stem).and_then(|rest| rest.strip_prefix('v')) else { continue };
        let (imm8, shift) = (value_of(s.first()?) as u8, s.get(1).map_or(0, value_of) as u8);
        let shape = match lanes {
            "8i16" => ImmShape::H8(shift),
            "4i32" => ImmShape::S4(shift),
            "2i32" => ImmShape::S2(shift),
            "4i16" => ImmShape::H4(shift),
            "4s_msl" => ImmShape::S4Msl(shift),
            _ => continue,
        };
        return Some(Inst::VectorFill { rd: vreg_of(dest?), fill: Fill::Imm { invert, shape, imm8 } });
    }
    let at = |i: usize| vreg_of(&s[i]);
    let first = |text: &str| size_named(text.chars().next().unwrap_or('H'));
    if let Some((op, rest)) = prefix(&UNARY, name) {
        let (size, form) = letters(rest);
        return match (op, size.len(), form) {
            (FpUnary::Mov, 1, "i") => {
                Some(Inst::FpMoveImm { size: first(size), rd: vreg_of(dest?), imm8: value_of(&s[0]) as u8 })
            }
            (_, 1, "r") => Some(Inst::FpUnary { op, size: first(size), rd: vreg_of(dest?), rn: at(0) }),
            (FpUnary::Mov, 2, form) => {
                let op = FpConvert::Bits { to_fp: matches!(size.as_bytes()[0], b'S' | b'D' | b'H') };
                let (width, size) = if to_fp(op) {
                    (width_named(size.as_bytes()[1] as char), first(size))
                } else {
                    (width_named(size.as_bytes()[0] as char), size_named(size.as_bytes()[1] as char))
                };
                let (gpr, fpr) = if to_fp(op) { (gpr_of(&s[0]), vreg_of(dest?)) } else { (gpr_of(dest?), at(0)) };
                (form == "r").then_some(Inst::FpInt { op, width, size, gpr, fpr })
            }
            _ => None,
        };
    }
    if let Some((op, rest)) = prefix(&BINARY, name) {
        let (size, _) = letters(rest);
        return Some(Inst::FpBinary { op, size: first(size), rd: vreg_of(dest?), rn: at(0), rm: at(1) });
    }
    if let Some((op, rest)) = prefix(&FUSED, name) {
        let (size, _) = letters(rest);
        return Some(Inst::FpFused { op, size: first(size), rd: vreg_of(dest?), rn: at(0), rm: at(1), ra: at(2) });
    }
    if let Some((signalling, rest)) = prefix(&[(false, "FCMP"), (true, "FCMPE")], name) {
        let (size, form) = letters(rest);
        return Some(Inst::FpCompare { signalling, size: first(size), rn: at(0), rm: (form == "rr").then(|| at(1)) });
    }
    if let Some(rest) = name.strip_prefix("FCCMP") {
        let (size, _) = letters(rest);
        return Some(Inst::FpCondCompare {
            size: first(size),
            rn: at(0),
            rm: at(1),
            nzcv: value_of(&s[2]) as u8,
            cond: member::<Cond>(&super::integer::CONDS, &s[3]),
        });
    }
    if let Some(rest) = name.strip_prefix("FCSEL") {
        let (size, _) = letters(rest);
        return Some(Inst::FpSelect {
            size: first(size),
            rd: vreg_of(dest?),
            rn: at(0),
            rm: at(1),
            cond: member::<Cond>(&super::integer::CONDS, &s[2]),
        });
    }
    if let Some((op, rest)) = prefix(&CONVERT, name) {
        let (pair, form) = letters(rest);
        let width = width_named(pair.as_bytes()[0] as char);
        let size = size_named(pair.as_bytes()[1] as char);
        let (gpr, fpr) = if to_fp(op) { (gpr_of(&s[0]), vreg_of(dest?)) } else { (gpr_of(dest?), at(0)) };
        return Some(if form == "ri" {
            Inst::FpFixed { op, width, size, gpr, fpr, fbits: value_of(&s[1]) as u8 }
        } else {
            Inst::FpInt { op, width, size, gpr, fpr }
        });
    }
    if let Some(rest) = name.strip_prefix("FCVT") {
        let (pair, _) = letters(rest);
        let (to, from) = (size_named(pair.as_bytes()[0] as char), size_named(pair.as_bytes()[1] as char));
        return Some(Inst::FpToFp { to, from, rd: vreg_of(dest?), rn: at(0) });
    }
    None
}
